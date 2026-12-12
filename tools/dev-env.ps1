# Checks, installs and tests the Windows development environment pinned by this workspace.
# -Check is read-only. -Install downloads only the official Rust and Visual Studio installers;
# Visual Studio's C++ workload requires an elevated PowerShell session.
[CmdletBinding()]
param(
    [switch] $Install,
    [switch] $Test
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$toolchainFile = Join-Path $repo 'rust-toolchain.toml'
$toolchainText = Get-Content -LiteralPath $toolchainFile -Raw
$toolchainMatch = [regex]::Match($toolchainText, 'channel\s*=\s*"([^"]+)"')
if (-not $toolchainMatch.Success) {
    throw "No pinned Rust toolchain channel in $toolchainFile"
}
$toolchain = $toolchainMatch.Groups[1].Value

function Get-VsWhere {
    $candidate = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) `
        'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
    $command = Get-Command vswhere.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    return $null
}

function Get-BuildTools {
    $vswhere = Get-VsWhere
    if (-not $vswhere) { return $null }
    $path = (& $vswhere -latest -products '*' `
        -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 `
        -property installationPath | Select-Object -First 1)
    if ($LASTEXITCODE -ne 0 -or -not $path) { return $null }
    return $path.Trim()
}

function Get-ClPath([string] $installationPath) {
    if (-not $installationPath) { return $null }
    $msvc = Join-Path $installationPath 'VC\Tools\MSVC'
    if (-not (Test-Path -LiteralPath $msvc -PathType Container)) { return $null }
    $versions = Get-ChildItem -LiteralPath $msvc -Directory | Sort-Object Name -Descending
    foreach ($version in $versions) {
        $candidate = Join-Path $version.FullName 'bin\Hostx64\x64\cl.exe'
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
    }
    return $null
}

function Test-WindowsSdk {
    $programFilesX86 = [Environment]::GetFolderPath('ProgramFilesX86')
    $root = Join-Path $programFilesX86 'Windows Kits\10'
    $includeRoot = Join-Path $root 'Include'
    $libRoot = Join-Path $root 'Lib'
    if (-not (Test-Path -LiteralPath $includeRoot -PathType Container) -or
        -not (Test-Path -LiteralPath $libRoot -PathType Container)) { return $false }
    foreach ($version in (Get-ChildItem -LiteralPath $includeRoot -Directory | Sort-Object Name -Descending)) {
        $header = Join-Path $version.FullName 'um\Windows.h'
        $library = Join-Path (Join-Path $libRoot $version.Name) 'um\x64\kernel32.lib'
        if ((Test-Path -LiteralPath $header -PathType Leaf) -and
            (Test-Path -LiteralPath $library -PathType Leaf)) { return $true }
    }
    return $false
}

function Test-Admin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = [Security.Principal.WindowsPrincipal]::new($identity)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Get-EnvironmentStatus {
    $checks = [System.Collections.Generic.List[object]]::new()
    $windowsVersion = [Environment]::OSVersion.Version
    $checks.Add([pscustomobject]@{
        Name = 'Windows 10 or later'
        Ready = ($windowsVersion.Major -ge 10 -and $windowsVersion.Build -ge 10240)
    })
    $rustup = Get-Command rustup.exe -ErrorAction SilentlyContinue
    $checks.Add([pscustomobject]@{ Name = 'rustup'; Ready = [bool]$rustup })

    $pinned = $false
    $components = @()
    $targets = @()
    if ($rustup) {
        $toolchains = & $rustup.Source toolchain list 2>$null
        $pinned = [bool]($toolchains | Where-Object { $_ -match "^$([regex]::Escape($toolchain))(?:-|\s)" })
        if ($pinned) {
            $components = & $rustup.Source component list --installed --toolchain $toolchain 2>$null
            $targets = & $rustup.Source target list --installed --toolchain $toolchain 2>$null
        }
    }
    $checks.Add([pscustomobject]@{ Name = "Rust $toolchain"; Ready = $pinned })
    $requiredComponents = @('rustfmt', 'clippy', 'rust-src', 'rust-analyzer')
    $missingComponents = @()
    foreach ($component in $requiredComponents) {
        $installed = $components | Where-Object {
            $_ -eq $component -or $_ -match "^$([regex]::Escape($component))-"
        }
        if (-not $installed) {
            $missingComponents += $component
        }
    }
    $checks.Add([pscustomobject]@{ Name = 'Rust components'; Ready = ($pinned -and $missingComponents.Count -eq 0) })
    $hasTarget = [bool]($targets | Where-Object { $_ -match '^x86_64-pc-windows-msvc$' })
    $checks.Add([pscustomobject]@{ Name = 'x64 MSVC Rust target'; Ready = $hasTarget })

    $buildTools = Get-BuildTools
    $cl = Get-ClPath $buildTools
    $checks.Add([pscustomobject]@{ Name = 'MSVC x64 C++ compiler'; Ready = [bool]$cl })
    $sdk = Test-WindowsSdk
    $checks.Add([pscustomobject]@{ Name = 'Windows SDK headers and x64 libraries'; Ready = $sdk })

    $nextest = $false
    $cargo = Get-Command cargo.exe -ErrorAction SilentlyContinue
    if ($cargo) {
        & $cargo.Source nextest --version *> $null
        $nextest = ($LASTEXITCODE -eq 0)
    }
    $checks.Add([pscustomobject]@{ Name = 'cargo-nextest'; Ready = $nextest })

    [pscustomobject]@{
        Checks = $checks
        Ready = [bool](@($checks | Where-Object { -not $_.Ready }).Count -eq 0)
        BuildTools = $buildTools
        Cl = $cl
        MissingComponents = $missingComponents
    }
}

function Invoke-OfficialInstaller(
    [string] $Uri,
    [string] $FileName,
    [string[]] $Arguments,
    [string] $SignerPattern,
    [string] $Sha256Uri
) {
    $download = Join-Path ([IO.Path]::GetTempPath()) $FileName
    try {
        Invoke-WebRequest -UseBasicParsing -Uri $Uri -OutFile $download
        if ($SignerPattern) {
            $signature = Get-AuthenticodeSignature -LiteralPath $download
            if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch $SignerPattern) {
                throw "The downloaded installer did not have a valid signature from $SignerPattern"
            }
        }
        elseif ($Sha256Uri) {
            $hashText = (Invoke-WebRequest -UseBasicParsing -Uri $Sha256Uri).Content.Trim()
            $expectedHash = [regex]::Match($hashText, '^[0-9a-fA-F]{64}').Value.ToLowerInvariant()
            if (-not $expectedHash) { throw "No SHA-256 checksum was returned by $Sha256Uri" }
            $actualHash = (Get-FileHash -LiteralPath $download -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($actualHash -ne $expectedHash) { throw "SHA-256 mismatch for $FileName" }
        }
        else {
            throw 'An installer must be validated by its publisher signature or an official SHA-256 checksum.'
        }
        & $download @Arguments
        if ($LASTEXITCODE -ne 0) { throw "$FileName exited with code $LASTEXITCODE" }
    }
    finally {
        Remove-Item -LiteralPath $download -Force -ErrorAction SilentlyContinue
    }
}

function Install-MissingTools($status) {
    $needsBuildTools = (-not $status.BuildTools -or -not $status.Cl -or -not (Test-WindowsSdk))
    if ($needsBuildTools -and -not (Test-Admin)) {
        throw 'Installing Visual Studio Build Tools needs an elevated PowerShell session. Re-run: .\tools\dev-env.ps1 -Install'
    }

    if (-not (Get-Command rustup.exe -ErrorAction SilentlyContinue)) {
        Invoke-OfficialInstaller `
            'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe' `
            'rustup-init-arke.exe' `
            @('-y', '--default-toolchain', 'none', '--profile', 'default') `
            $null `
            'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe.sha256'
        $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
        $env:Path = "$cargoBin;$env:Path"
    }

    $rustup = Get-Command rustup.exe -ErrorAction SilentlyContinue
    if (-not $rustup) { throw 'rustup was installed but is not available in this session; open a new PowerShell and rerun -Install.' }
    & $rustup.Source toolchain install $toolchain --profile default `
        --component rustfmt --component clippy --component rust-src --component rust-analyzer `
        --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw "Installing Rust $toolchain failed with code $LASTEXITCODE" }

    if ($needsBuildTools) {
        $installPath = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) `
            'Microsoft Visual Studio\2022\BuildTools'
        Invoke-OfficialInstaller `
            'https://aka.ms/vs/17/release/vs_BuildTools.exe' `
            'vs_BuildTools-arke.exe' `
            @('--quiet', '--wait', '--norestart', '--installPath', $installPath,
              '--add', 'Microsoft.VisualStudio.Workload.VCTools', '--includeRecommended') `
            'Microsoft Corporation' `
            $null
    }

    $cargo = Get-Command cargo.exe -ErrorAction SilentlyContinue
    if (-not $cargo) { throw 'cargo is not available after installing rustup; open a new PowerShell and rerun -Install.' }
    & $cargo.Source install cargo-nextest --locked
    if ($LASTEXITCODE -ne 0) { throw "Installing cargo-nextest failed with code $LASTEXITCODE" }
}

function Invoke-WorkspaceTests($status) {
    $devCommand = Join-Path $status.BuildTools 'Common7\Tools\VsDevCmd.bat'
    if (-not (Test-Path -LiteralPath $devCommand -PathType Leaf)) {
        throw "Visual Studio developer environment script not found: $devCommand"
    }
    $batchPath = Join-Path ([IO.Path]::GetTempPath()) ("arke-tests-{0}.cmd" -f [guid]::NewGuid().ToString('N'))
    $batch = @"
@echo off
call "$devCommand" -arch=x64 -host_arch=x64
if errorlevel 1 exit /b %errorlevel%
cd /d "$repo"
cargo nextest run --locked --workspace --profile ci
exit /b %errorlevel%
"@
    Set-Content -LiteralPath $batchPath -Value $batch -Encoding ASCII
    try {
        $commandLine = '"' + $batchPath + '"'
        & $env:ComSpec /d /s /c $commandLine
        if ($LASTEXITCODE -ne 0) { throw "Workspace tests failed with code $LASTEXITCODE" }
    }
    finally {
        Remove-Item -LiteralPath $batchPath -Force -ErrorAction SilentlyContinue
    }
}

$status = Get-EnvironmentStatus
$status.Checks | Format-Table Name, @{ Name = 'Status'; Expression = { if ($_.Ready) { 'ready' } else { 'missing' } } } -AutoSize

if (-not $status.Ready -and $Install) {
    $needsBuildTools = (-not $status.BuildTools -or -not $status.Cl -or -not (Test-WindowsSdk))
    if ($needsBuildTools -and -not (Test-Admin)) {
        $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $PSCommandPath + '"'), '-Install')
        if ($Test) { $arguments += '-Test' }
        Write-Host 'Starting setup with Administrator approval...'
        $powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
        if (-not (Test-Path -LiteralPath $powershell -PathType Leaf)) {
            $powershell = (Get-Process -Id $PID).Path
        }
        try {
            $elevated = Start-Process -FilePath $powershell `
                -ArgumentList $arguments -Verb RunAs -WindowStyle Hidden -Wait -PassThru
        }
        catch {
            Write-Error 'Windows denied UAC elevation. Run this command from an Administrator PowerShell session.'
            exit 1
        }
        exit $elevated.ExitCode
    }
    Install-MissingTools $status
    $status = Get-EnvironmentStatus
    $status.Checks | Format-Table Name, @{ Name = 'Status'; Expression = { if ($_.Ready) { 'ready' } else { 'missing' } } } -AutoSize
}

if (-not $status.Ready) {
    if ($Install) { throw 'Environment setup finished with missing requirements.' }
    Write-Host 'Run .\tools\dev-env.ps1 -Install from an elevated PowerShell to install the missing requirements.'
    exit 1
}

if ($Test) { Invoke-WorkspaceTests $status }
