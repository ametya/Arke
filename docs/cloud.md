# Cloud accounts and link sharing

Arke+ can create share links for **Dropbox** and **Google Drive** files through their official
APIs when you connect an account in **Settings › Cloud accounts**. **Copy cloud link** uses the
API when the file is under a selected local root and the account is connected; otherwise it falls
back to the provider's own Windows shell command, as before.

Scope is deliberately narrow: only OAuth connection, status, and share-link creation for local
paths. Arke does not browse, upload, download, delete, sync, or manage permissions through the
APIs, and **OneDrive** is not connected through an API at all (it keeps using Windows Cloud Files
state and the shell command). Arke ships no provider credentials: you register your own Dropbox
app or Google OAuth client and paste its key/ID (and secret) into Settings.

## Setup

The loopback redirect URI Arke uses is:

```
http://127.0.0.1:<port>/callback
```

A random free port is chosen for each connection, and the listener closes when the callback
arrives, you click **Cancel**, or five minutes pass. Google **Desktop app** OAuth clients accept
loopback redirects without registering a URI. Dropbox apps match redirect URIs in their App
Console: register the loopback redirect URI your console accepts (some consoles allow a fixed
loopback URL or a port range; see the console's instructions).

### Dropbox

1. Create an app in the Dropbox App Console (scoped access) for your own use.
2. Enable the `sharing.read` and `sharing.write` permissions (Arke requests
   `sharing.read sharing.write` and `token_access_type=offline` for refresh tokens).
3. Register a loopback redirect URI for the app.
4. In **Settings › Cloud accounts › Dropbox**, enter the app key and app secret (the secret is
   optional for PKCE-only apps; enter it if your app has one), choose the local Dropbox folder(s)
   that belong to the account, and click **Connect**.

### Google Drive

1. In Google Cloud Console, create a project, enable the **Google Drive API**, and configure the
   OAuth consent screen (add yourself as a test user while the app is in testing).
2. Create an OAuth client ID of type **Desktop app** (or another client type that allows a
   loopback redirect) and register the loopback redirect URI.
3. Arke requests the scope `https://www.googleapis.com/auth/drive` with
   `access_type=offline` and `prompt=consent` so it receives a refresh token.
4. In **Settings › Cloud accounts › Google Drive**, enter the client ID and client secret, choose
   the local Google Drive folder(s) that belong to the account, and click **Connect**.

The secret and OAuth tokens are stored in the system secret store (Windows Credential Manager or
Linux Secret Service), never in `settings.json` or logs. If the platform store cannot keep a
secret (for example, Linux without a keyring), saving fails visibly and the account is not shown
as connected. Client IDs/app keys are plain settings so they can be included in settings backups.

## Local folder selection and fallback

One account is connected per provider, and provider APIs identify files relative to that account.
To avoid linking a same-named file in the wrong account, select the detected local folder(s) that
belong to the connected account:

- If exactly one folder is detected for a provider, it is selected by default when the Cloud
  accounts page is opened.
- With several detected folders (for example personal and business Dropbox folders, or several
  Google Drive mounts), tick only the folders that match the connected account.

API links are used only for paths under a selected root that is still detected. Unselected roots,
paths outside selected roots, the legacy `Google Drive` backup folder, ambiguous Google Drive
name matches, disconnected accounts, expired/rejected tokens, and API or network errors fall back
to the provider's own Windows **Copy link** shell command. On Linux, where that shell extension
does not exist, the fallback reports the existing "no link" notice. **Copy cloud link** appears in
the menu only for files Arke recognizes as Dropbox or Google Drive paths, as before.

## Tokens and reconnect

Before an API call, Arke refreshes the access token when it expires within 60 seconds. A transient
network or 5xx failure keeps the stored tokens so a later attempt can retry. An explicit rejection
from the token endpoint (`invalid_grant`, 400 or 401) clears the tokens and shows **Reconnect**;
use **Connect** again. If a provider API returns 401, Arke refreshes once and retries once. You can
leave **Settings › Cloud accounts** or close Settings while the browser is open; the flow keeps
waiting in the background, and returning to the page shows the current status. **Cancel** closes
the listener, and **Disconnect** forgets the stored tokens.

## Limitations

- Link sharing only: no listing, upload, download, delete, sync, or permission management.
- OneDrive is not connected through an API.
- Only Dropbox and Google Drive are supported.
- The Dropbox and Google Drive APIs require network access and your own provider app/client.
- Google Drive traversal requires a unique name match at each path component; ambiguous or
  unresolved paths fall back to the shell command.
- Tokens and app secrets are per-user, per-machine secrets in the platform secret store; they are
  not exported in settings backups.
