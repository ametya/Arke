# Windows code signing for Arke+

The release workflow supports Authenticode signing for every `.exe` in `dist/`, including the
portable app and Inno Setup installers. The signing step runs before build provenance, SHA-256
checksums and minisign signatures are generated, so those records all refer to the final signed
files.

To enable it on the fork, add these repository Actions secrets:

| Secret | Value |
| --- | --- |
| `WINDOWS_SIGNING_PFX_BASE64` | The trusted publisher certificate and private key in a password-protected PFX, encoded as one Base64 string. |
| `WINDOWS_SIGNING_PFX_PASSWORD` | The PFX password. |

Create the Base64 value locally with PowerShell and paste it directly into the secret editor; do not
commit it or put it in an issue:

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes('publisher.pfx')) | Set-Clipboard
```

The workflow imports the certificate into the ephemeral GitHub Actions runner, signs with SHA-256
and an RFC 3161 timestamp, verifies every signature, then removes the temporary PFX and imported
certificate. If both secrets are absent, signing is skipped. If only one is configured or signing
fails, the release job fails instead of publishing a partially signed release.

The fork currently has no trusted code-signing certificate configured, so its releases remain
unsigned until the repository owner provisions one. A self-signed certificate does not establish
public publisher trust. Even a valid trusted signature may still receive SmartScreen warnings until
the publisher or particular file has built reputation; signing does not guarantee an immediate
warning-free launch. See Microsoft's [SmartScreen reputation guidance](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)
and [SignTool signing instructions](https://learn.microsoft.com/en-us/windows/win32/seccrypto/using-signtool-to-sign-a-file).

This is independent of minisign. Minisign verifies Arke+'s downloaded update assets; Authenticode
identifies the Windows publisher and contributes to Windows reputation.
