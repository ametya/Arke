$ErrorActionPreference = 'Stop'

$pfxBase64 = $env:WINDOWS_SIGNING_PFX_BASE64
$pfxPassword = $env:WINDOWS_SIGNING_PFX_PASSWORD
if ([string]::IsNullOrWhiteSpace($pfxBase64) -and [string]::IsNullOrWhiteSpace($pfxPassword)) {
    Write-Host 'Authenticode signing skipped: signing certificate secrets are not configured.'
    exit 0
}
if ([string]::IsNullOrWhiteSpace($pfxBase64) -or [string]::IsNullOrWhiteSpace($pfxPassword)) {
    throw 'Set both WINDOWS_SIGNING_PFX_BASE64 and WINDOWS_SIGNING_PFX_PASSWORD.'
}

$signtool = Get-Command signtool.exe -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source
if (-not $signtool) {
    $kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $signtool = Get-ChildItem -Path $kits -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
        Sort-Object FullName -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $signtool) { throw 'Windows SDK signtool.exe was not found on this runner.' }

$pfxPath = Join-Path $env:RUNNER_TEMP 'arke-code-signing.pfx'
$securePassword = ConvertTo-SecureString $pfxPassword -AsPlainText -Force
$store = 'Cert:\CurrentUser\My'
$thumbprint = $null
$certificateWasPresent = $false
try {
    $bytes = [Convert]::FromBase64String(($pfxBase64 -replace '\s', ''))
    [IO.File]::WriteAllBytes($pfxPath, $bytes)
    [Array]::Clear($bytes, 0, $bytes.Length)

    $probe = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new(
        $pfxPath,
        $pfxPassword,
        [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet
    )
    $thumbprint = $probe.Thumbprint
    $probe.Dispose()
    $certificateWasPresent = [bool](Get-ChildItem $store | Where-Object Thumbprint -eq $thumbprint)

    Import-PfxCertificate -FilePath $pfxPath -CertStoreLocation $store -Password $securePassword | Out-Null
    $certificate = Get-ChildItem $store | Where-Object Thumbprint -eq $thumbprint | Select-Object -First 1
    if (-not $certificate -or -not $certificate.HasPrivateKey) {
        throw 'The imported signing certificate has no private key.'
    }

    $executables = @(Get-ChildItem dist -Filter '*.exe' -File -Recurse)
    if ($executables.Count -eq 0) { throw 'No Windows executables were found under dist/.' }
    foreach ($executable in $executables) {
        Write-Host "Signing $($executable.FullName)"
        & $signtool sign /sha1 $thumbprint /s My /fd SHA256 /tr 'http://timestamp.digicert.com' /td SHA256 $executable.FullName
        if ($LASTEXITCODE -ne 0) { throw "signtool sign failed for $($executable.Name) (exit $LASTEXITCODE)." }
        & $signtool verify /pa /all /v $executable.FullName
        if ($LASTEXITCODE -ne 0) { throw "Authenticode verification failed for $($executable.Name) (exit $LASTEXITCODE)." }
    }
    Write-Host "Authenticode-signed and verified $($executables.Count) executable(s) with certificate $thumbprint."
}
finally {
    Remove-Item -LiteralPath $pfxPath -Force -ErrorAction SilentlyContinue
    if ($thumbprint -and -not $certificateWasPresent) {
        Get-ChildItem $store | Where-Object Thumbprint -eq $thumbprint | Remove-Item -ErrorAction SilentlyContinue
    }
    $securePassword.Dispose()
    $pfxPassword = $null
    $pfxBase64 = $null
}
