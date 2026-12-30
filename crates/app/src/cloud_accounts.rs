//! Cloud account links: OAuth 2.0 PKCE for Dropbox and Google Drive, tokens in the platform
//! secret store, and share-link creation. OneDrive stays on Windows' shell extension.

#![expect(
    dead_code,
    reason = "cloud link APIs are wired into Settings and Copy cloud link next"
)]

use std::time::{SystemTime, UNIX_EPOCH};

use arke_remote::creds::SecretStore;
use arke_remote::dav::{Body, Request, Transport};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::cloud_places::CloudProvider;

mod share;

/// Where a provider account is in the connection lifecycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CloudStatus {
    /// No account connected.
    NotConnected,
    /// The browser is open and the loopback listener waits for the callback.
    Waiting,
    /// Tokens are stored and usable.
    Connected,
    /// The provider rejected the saved tokens; the user has to connect again.
    Reconnect,
    /// The last attempt failed with this message (no secrets in it).
    Error(String),
}

/// The provider app credentials the user configured: client ID in Settings, secret in the
/// platform secret store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CloudAppConfig {
    /// Dropbox app key or Google OAuth client ID.
    pub client_id: String,
    /// App secret / client secret when the provider app has one.
    pub client_secret: Option<String>,
}

/// What the named secret store keeps for a connected account.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Tokens {
    /// Bearer token for API calls.
    pub access_token: String,
    /// Token used to get a new access token.
    pub refresh_token: Option<String>,
    /// When `access_token` expires, in Unix seconds; unknown when absent.
    pub expires_at: Option<u64>,
}

/// Why a cloud operation failed.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CloudError {
    /// The provider has no API support or the user has not entered its client ID.
    #[error("cloud provider is not configured")]
    NotConfigured,
    /// No tokens are stored for the provider.
    #[error("cloud account is not connected")]
    NotConnected,
    /// The provider rejected the tokens; connect again.
    #[error("cloud account must be reconnected")]
    Reconnect,
    /// The user cancelled or denied authorization.
    #[error("cloud authorization was cancelled")]
    Cancelled,
    /// The local path cannot be mapped to the connected account.
    #[error("cannot map path: {0}")]
    Mapping(String),
    /// The network failed or timed out; retry later.
    #[error("network error: {0}")]
    Network(String),
    /// The provider answered with an error.
    #[error("provider error: {0}")]
    Provider(String),
    /// The platform secret store did not persist or return a value.
    #[error("secret store error: {0}")]
    Storage(String),
}

/// Whether API links are implemented for `provider`.
pub(crate) fn provider_supported(provider: CloudProvider) -> bool {
    matches!(
        provider,
        CloudProvider::Dropbox | CloudProvider::GoogleDrive
    )
}

/// Named secret holding the token bundle for `provider`.
pub(crate) fn token_key(provider: CloudProvider) -> &'static str {
    match provider {
        CloudProvider::Dropbox => "cloud:dropbox:tokens",
        CloudProvider::GoogleDrive => "cloud:google:tokens",
        CloudProvider::OneDrive => "cloud:onedrive:tokens",
    }
}

/// Named secret holding the app/client secret for `provider`.
pub(crate) fn secret_key(provider: CloudProvider) -> &'static str {
    match provider {
        CloudProvider::Dropbox => "cloud:dropbox:app_secret",
        CloudProvider::GoogleDrive => "cloud:google:app_secret",
        CloudProvider::OneDrive => "cloud:onedrive:app_secret",
    }
}

/// The stored tokens for `provider`, when they parse.
pub(crate) fn load_tokens(secrets: &dyn SecretStore, provider: CloudProvider) -> Option<Tokens> {
    let json = secrets.load_named(token_key(provider))?;
    serde_json::from_str(&json).ok()
}

/// Saves `tokens` and verifies the store reads the same JSON back.
pub(crate) fn save_tokens(
    secrets: &dyn SecretStore,
    provider: CloudProvider,
    tokens: &Tokens,
) -> Result<(), CloudError> {
    let json = serde_json::to_string(tokens)
        .map_err(|err| CloudError::Storage(format!("cannot serialize tokens: {err}")))?;
    save_named_verified(secrets, token_key(provider), &json)
}

/// Saves `value` under `name` and verifies the platform store reads it back.
pub(crate) fn save_named_verified(
    secrets: &dyn SecretStore,
    name: &str,
    value: &str,
) -> Result<(), CloudError> {
    secrets.save_named(name, value);
    if secrets.load_named(name).as_deref() == Some(value) {
        Ok(())
    } else {
        Err(CloudError::Storage(format!(
            "the secret store did not keep {name}"
        )))
    }
}

/// Removes the stored tokens for `provider`.
pub(crate) fn forget_tokens(secrets: &dyn SecretStore, provider: CloudProvider) {
    secrets.forget_named(token_key(provider));
}

/// Characters left as they are in query and form values (RFC 3986 unreserved).
const QUERY: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

fn encode(value: &str) -> String {
    utf8_percent_encode(value, QUERY).to_string()
}

fn decode(value: &str) -> String {
    let spaced = value.replace('+', " ");
    percent_decode_str(&spaced).decode_utf8_lossy().into_owned()
}

/// Generates a PKCE verifier (32 random bytes, base64url without padding) and its S256 challenge.
pub(crate) fn pkce_pair() -> Result<(String, String), CloudError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|err| CloudError::Network(err.to_string()))?;
    let verifier = URL_SAFE_NO_PAD.encode(bytes);
    let challenge = pkce_challenge(&verifier);
    Ok((verifier, challenge))
}

/// `base64url(SHA-256(verifier))` without padding (RFC 7636 S256).
pub(crate) fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// The provider's authorization URL for the browser.
pub(crate) fn auth_url(
    provider: CloudProvider,
    app: &CloudAppConfig,
    redirect_uri: &str,
    state: &str,
    challenge: &str,
) -> Result<String, CloudError> {
    if !provider_supported(provider) {
        return Err(CloudError::NotConfigured);
    }
    let client_id = app.client_id.trim();
    if client_id.is_empty() {
        return Err(CloudError::NotConfigured);
    }
    let (base, params): (&str, Vec<(&str, &str)>) = match provider {
        CloudProvider::Dropbox => (
            "https://www.dropbox.com/oauth2/authorize",
            vec![
                ("client_id", client_id),
                ("response_type", "code"),
                ("code_challenge", challenge),
                ("code_challenge_method", "S256"),
                ("state", state),
                ("token_access_type", "offline"),
                ("redirect_uri", redirect_uri),
                ("scope", "sharing.read sharing.write"),
            ],
        ),
        CloudProvider::GoogleDrive => (
            "https://accounts.google.com/o/oauth2/v2/auth",
            vec![
                ("client_id", client_id),
                ("redirect_uri", redirect_uri),
                ("response_type", "code"),
                ("scope", "https://www.googleapis.com/auth/drive"),
                ("code_challenge", challenge),
                ("code_challenge_method", "S256"),
                ("state", state),
                ("access_type", "offline"),
                ("prompt", "consent"),
            ],
        ),
        CloudProvider::OneDrive => return Err(CloudError::NotConfigured),
    };
    let query = params
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&");
    Ok(format!("{base}?{query}"))
}

/// The code of a successful loopback callback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Callback {
    /// Authorization code to exchange for tokens.
    pub code: String,
}

/// Parses the loopback callback query, validating `state` and provider errors.
pub(crate) fn parse_callback(query: &str, expected_state: &str) -> Result<Callback, CloudError> {
    let query = query.strip_prefix('?').unwrap_or(query);
    let mut code = None;
    let mut state = None;
    let mut error = None;
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = decode(value);
        match key {
            "code" => code = Some(value),
            "state" => state = Some(value),
            "error" => error = Some(value),
            _ => {}
        }
    }
    if state.as_deref() != Some(expected_state) {
        return Err(CloudError::Provider("OAuth state mismatch".into()));
    }
    if let Some(error) = error {
        return Err(if error == "access_denied" {
            CloudError::Cancelled
        } else {
            CloudError::Provider(format!("authorization error: {error}"))
        });
    }
    let code = code
        .filter(|code| !code.is_empty())
        .ok_or_else(|| CloudError::Provider("missing authorization code".into()))?;
    Ok(Callback { code })
}

fn token_endpoint(provider: CloudProvider) -> Result<&'static str, CloudError> {
    match provider {
        CloudProvider::Dropbox => Ok("https://api.dropboxapi.com/oauth2/token"),
        CloudProvider::GoogleDrive => Ok("https://oauth2.googleapis.com/token"),
        CloudProvider::OneDrive => Err(CloudError::NotConfigured),
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn send(
    transport: &dyn Transport,
    method: &'static str,
    url: &str,
    headers: Vec<(&'static str, String)>,
    payload: Vec<u8>,
) -> Result<(u16, Vec<u8>), CloudError> {
    let mut out = Vec::new();
    let body = if payload.is_empty() {
        Body::Empty
    } else {
        Body::Bytes(&payload)
    };
    let status = transport
        .send(
            Request {
                method,
                url: url.to_owned(),
                headers,
                body,
            },
            &mut out,
            &mut |_| true,
        )
        .map_err(|err| CloudError::Network(err.to_string()))?;
    Ok((status, out))
}

fn post_form(
    transport: &dyn Transport,
    url: &str,
    form: &[(&str, &str)],
) -> Result<(u16, Vec<u8>), CloudError> {
    let body = form
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&");
    send(
        transport,
        "POST",
        url,
        vec![(
            "Content-Type",
            "application/x-www-form-urlencoded".to_owned(),
        )],
        body.into_bytes(),
    )
}

/// A short error message from a provider's JSON response, never the raw body.
fn error_text(body: &[u8]) -> String {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) else {
        return String::new();
    };
    let text = value
        .get("error_description")
        .and_then(serde_json::Value::as_str)
        .or_else(|| {
            value
                .get("error")
                .and_then(|error| error.get("message"))
                .and_then(serde_json::Value::as_str)
        })
        .or_else(|| value.get("error").and_then(serde_json::Value::as_str))
        .or_else(|| value.get("message").and_then(serde_json::Value::as_str));
    text.map_or_else(String::new, |text| text.chars().take(200).collect())
}

fn error_code(body: &[u8]) -> Option<String> {
    let value = serde_json::from_slice::<serde_json::Value>(body).ok()?;
    let error = value.get("error")?;
    error
        .as_str()
        .or_else(|| error.get("message").and_then(serde_json::Value::as_str))
        .map(str::to_owned)
}

fn provider_error(status: u16, body: &[u8]) -> CloudError {
    if status >= 500 {
        return CloudError::Network(format!("HTTP {status}"));
    }
    let detail = error_text(body);
    let message = if detail.is_empty() {
        format!("HTTP {status}")
    } else {
        format!("HTTP {status}: {detail}")
    };
    CloudError::Provider(message)
}

fn parse_tokens(body: &[u8], previous_refresh: Option<String>) -> Result<Tokens, CloudError> {
    let value: serde_json::Value = serde_json::from_slice(body)
        .map_err(|err| CloudError::Provider(format!("token response is not JSON: {err}")))?;
    let access_token = value
        .get("access_token")
        .and_then(serde_json::Value::as_str)
        .filter(|token| !token.is_empty())
        .ok_or_else(|| CloudError::Provider("token response has no access_token".into()))?
        .to_owned();
    let refresh_token = value
        .get("refresh_token")
        .and_then(serde_json::Value::as_str)
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .or(previous_refresh);
    let expires_in = match value.get("expires_in") {
        Some(serde_json::Value::Number(number)) => number.as_u64(),
        Some(serde_json::Value::String(text)) => text.parse().ok(),
        _ => None,
    };
    let expires_at = expires_in.map(|seconds| now_unix().saturating_add(seconds));
    Ok(Tokens {
        access_token,
        refresh_token,
        expires_at,
    })
}

/// Exchanges an authorization code for tokens (not yet saved).
pub(crate) fn exchange_code(
    transport: &dyn Transport,
    provider: CloudProvider,
    app: &CloudAppConfig,
    redirect_uri: &str,
    code: &str,
    verifier: &str,
) -> Result<Tokens, CloudError> {
    let url = token_endpoint(provider)?;
    let client_id = app.client_id.trim();
    if client_id.is_empty() {
        return Err(CloudError::NotConfigured);
    }
    let secret = app
        .client_secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty());
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", code),
        ("code_verifier", verifier),
        ("client_id", client_id),
        ("redirect_uri", redirect_uri),
    ];
    if let Some(secret) = secret {
        form.push(("client_secret", secret));
    }
    let (status, body) = post_form(transport, url, &form)?;
    if !(200..300).contains(&status) {
        return Err(provider_error(status, &body));
    }
    parse_tokens(&body, None)
}

/// Whether `tokens` should be refreshed before an API call at `now`.
pub(crate) fn needs_refresh(tokens: &Tokens, now: u64) -> bool {
    tokens
        .expires_at
        .is_some_and(|expires_at| expires_at <= now.saturating_add(60))
}

/// Refreshes `tokens` through the token endpoint. Transient failures are `Network` (tokens stay
/// valid for a later retry); explicit rejections are `Reconnect`.
pub(crate) fn refresh_tokens(
    transport: &dyn Transport,
    provider: CloudProvider,
    app: &CloudAppConfig,
    tokens: &Tokens,
) -> Result<Tokens, CloudError> {
    let url = token_endpoint(provider)?;
    let client_id = app.client_id.trim();
    if client_id.is_empty() {
        return Err(CloudError::NotConfigured);
    }
    let refresh_token = tokens
        .refresh_token
        .as_deref()
        .filter(|token| !token.is_empty())
        .ok_or(CloudError::Reconnect)?;
    let secret = app
        .client_secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty());
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", client_id),
    ];
    if let Some(secret) = secret {
        form.push(("client_secret", secret));
    }
    let (status, body) = post_form(transport, url, &form)?;
    if !(200..300).contains(&status) {
        let rejected = status == 400
            || status == 401
            || error_code(&body).is_some_and(|code| code == "invalid_grant");
        if rejected {
            return Err(CloudError::Reconnect);
        }
        return Err(provider_error(status, &body));
    }
    parse_tokens(&body, tokens.refresh_token.clone())
}

/// Loads the stored tokens, refreshing and saving them when they are within 60 seconds of
/// expiry. An explicit rejection forgets the tokens and returns `Reconnect`.
pub(crate) fn ensure_fresh(
    transport: &dyn Transport,
    secrets: &dyn SecretStore,
    provider: CloudProvider,
    app: &CloudAppConfig,
) -> Result<Tokens, CloudError> {
    let tokens = load_tokens(secrets, provider).ok_or(CloudError::NotConnected)?;
    if !needs_refresh(&tokens, now_unix()) {
        return Ok(tokens);
    }
    match refresh_tokens(transport, provider, app, &tokens) {
        Ok(updated) => {
            save_tokens(secrets, provider, &updated)?;
            Ok(updated)
        }
        Err(CloudError::Reconnect) => {
            forget_tokens(secrets, provider);
            Err(CloudError::Reconnect)
        }
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, VecDeque};
    use std::sync::atomic::{AtomicBool, Ordering};

    use arke_core::remote::RemoteUrl;
    use arke_remote::RemoteError;
    use arke_remote::dav::Progress;
    use parking_lot::Mutex;

    use super::*;

    #[derive(Clone, Debug)]
    struct Recorded {
        method: String,
        url: String,
        headers: Vec<(String, String)>,
        body: String,
    }

    enum Reply {
        Status(u16, &'static str),
        Error,
    }

    struct FakeTransport {
        requests: Mutex<Vec<Recorded>>,
        replies: Mutex<VecDeque<Reply>>,
    }

    impl FakeTransport {
        fn new(replies: Vec<Reply>) -> Self {
            Self {
                requests: Mutex::new(Vec::new()),
                replies: Mutex::new(replies.into()),
            }
        }

        fn take_requests(&self) -> Vec<Recorded> {
            std::mem::take(&mut *self.requests.lock())
        }
    }

    impl Transport for FakeTransport {
        fn send(
            &self,
            request: Request<'_>,
            out: &mut dyn std::io::Write,
            _progress: Progress<'_>,
        ) -> arke_remote::RemoteResult<u16> {
            let body = match request.body {
                Body::Bytes(bytes) => String::from_utf8_lossy(bytes).into_owned(),
                Body::Empty | Body::Stream { .. } => String::new(),
            };
            self.requests.lock().push(Recorded {
                method: request.method.to_owned(),
                url: request.url,
                headers: request
                    .headers
                    .into_iter()
                    .map(|(name, value)| (name.to_owned(), value))
                    .collect(),
                body,
            });
            let reply = self
                .replies
                .lock()
                .pop_front()
                .expect("a fake reply for every request");
            match reply {
                Reply::Status(status, body) => {
                    out.write_all(body.as_bytes()).unwrap();
                    Ok(status)
                }
                Reply::Error => Err(RemoteError::Timeout),
            }
        }
    }

    #[derive(Default)]
    struct FakeStore {
        items: Mutex<HashMap<String, String>>,
        fail_writes: AtomicBool,
    }

    impl FakeStore {
        fn put(&self, name: &str, value: &str) {
            self.items.lock().insert(name.to_owned(), value.to_owned());
        }
    }

    impl SecretStore for FakeStore {
        fn load(&self, _: &RemoteUrl) -> Option<String> {
            None
        }
        fn save(&self, _: &RemoteUrl, _: &str) {}
        fn forget(&self, _: &RemoteUrl) {}
        fn load_named(&self, name: &str) -> Option<String> {
            self.items.lock().get(name).cloned()
        }
        fn save_named(&self, name: &str, secret: &str) {
            if !self.fail_writes.load(Ordering::SeqCst) {
                self.put(name, secret);
            }
        }
        fn forget_named(&self, name: &str) {
            self.items.lock().remove(name);
        }
    }

    fn decode_pairs(query: &str) -> HashMap<String, String> {
        query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| {
                let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                (decode(key), decode(value))
            })
            .collect()
    }

    fn query_params(url: &str) -> HashMap<String, String> {
        decode_pairs(url.split_once('?').expect("query string").1)
    }

    fn app_with_secret() -> CloudAppConfig {
        CloudAppConfig {
            client_id: "cid".into(),
            client_secret: Some("csecret".into()),
        }
    }

    #[test]
    fn pkce_matches_rfc7636_vector() {
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let (verifier, challenge) = pkce_pair().unwrap();
        assert_eq!(verifier.len(), 43);
        assert!(
            verifier
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        );
        assert_eq!(challenge, pkce_challenge(&verifier));
        let (other, _) = pkce_pair().unwrap();
        assert_ne!(verifier, other);
    }

    #[test]
    fn providers_and_secret_names() {
        assert!(provider_supported(CloudProvider::Dropbox));
        assert!(provider_supported(CloudProvider::GoogleDrive));
        assert!(!provider_supported(CloudProvider::OneDrive));
        assert_eq!(token_key(CloudProvider::Dropbox), "cloud:dropbox:tokens");
        assert_eq!(token_key(CloudProvider::GoogleDrive), "cloud:google:tokens");
        assert_eq!(
            secret_key(CloudProvider::Dropbox),
            "cloud:dropbox:app_secret"
        );
        assert_eq!(
            secret_key(CloudProvider::GoogleDrive),
            "cloud:google:app_secret"
        );
    }

    #[test]
    fn auth_urls_carry_pkce_state_scope_and_redirect() {
        let app = CloudAppConfig {
            client_id: "cid".into(),
            client_secret: None,
        };
        let redirect = "http://127.0.0.1:4321/callback";
        let dropbox = auth_url(CloudProvider::Dropbox, &app, redirect, "st", "ch").unwrap();
        assert!(dropbox.starts_with("https://www.dropbox.com/oauth2/authorize?"));
        let params = query_params(&dropbox);
        assert_eq!(params["client_id"], "cid");
        assert_eq!(params["response_type"], "code");
        assert_eq!(params["code_challenge"], "ch");
        assert_eq!(params["code_challenge_method"], "S256");
        assert_eq!(params["state"], "st");
        assert_eq!(params["token_access_type"], "offline");
        assert_eq!(params["redirect_uri"], redirect);
        assert_eq!(params["scope"], "sharing.read sharing.write");

        let google = auth_url(CloudProvider::GoogleDrive, &app, redirect, "st", "ch").unwrap();
        assert!(google.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
        let params = query_params(&google);
        assert_eq!(params["client_id"], "cid");
        assert_eq!(params["redirect_uri"], redirect);
        assert_eq!(params["response_type"], "code");
        assert_eq!(params["scope"], "https://www.googleapis.com/auth/drive");
        assert_eq!(params["code_challenge"], "ch");
        assert_eq!(params["code_challenge_method"], "S256");
        assert_eq!(params["state"], "st");
        assert_eq!(params["access_type"], "offline");
        assert_eq!(params["prompt"], "consent");

        assert!(matches!(
            auth_url(CloudProvider::OneDrive, &app, redirect, "st", "ch"),
            Err(CloudError::NotConfigured)
        ));
        let empty = CloudAppConfig {
            client_id: "  ".into(),
            client_secret: None,
        };
        assert!(matches!(
            auth_url(CloudProvider::Dropbox, &empty, redirect, "st", "ch"),
            Err(CloudError::NotConfigured)
        ));
    }

    #[test]
    fn callback_requires_matching_state() {
        let callback = parse_callback("code=abc&state=xyz", "xyz").unwrap();
        assert_eq!(callback.code, "abc");
        let callback = parse_callback("?code=a%2Fb&state=xyz", "xyz").unwrap();
        assert_eq!(callback.code, "a/b");

        assert!(parse_callback("code=abc&state=other", "xyz").is_err());
        assert!(matches!(
            parse_callback("error=access_denied&state=xyz", "xyz"),
            Err(CloudError::Cancelled)
        ));
        assert!(parse_callback("state=xyz", "xyz").is_err());
    }

    #[test]
    fn exchange_saves_tokens_with_readback() {
        let fake = FakeTransport::new(vec![Reply::Status(
            200,
            r#"{"access_token":"access-1","refresh_token":"refresh-1","expires_in":3600}"#,
        )]);
        let app = app_with_secret();
        let before = now_unix();
        let tokens = exchange_code(
            &fake,
            CloudProvider::Dropbox,
            &app,
            "http://127.0.0.1:4321/callback",
            "code-1",
            "verifier-1",
        )
        .unwrap();
        assert_eq!(tokens.access_token, "access-1");
        assert_eq!(tokens.refresh_token.as_deref(), Some("refresh-1"));
        let expires = tokens.expires_at.unwrap();
        assert!(expires >= before + 3600);
        assert!(expires <= now_unix() + 3600);

        let requests = fake.take_requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, "POST");
        assert_eq!(requests[0].url, "https://api.dropboxapi.com/oauth2/token");
        let form = decode_pairs(&requests[0].body);
        assert_eq!(form["grant_type"], "authorization_code");
        assert_eq!(form["code"], "code-1");
        assert_eq!(form["code_verifier"], "verifier-1");
        assert_eq!(form["client_id"], "cid");
        assert_eq!(form["client_secret"], "csecret");
        assert_eq!(form["redirect_uri"], "http://127.0.0.1:4321/callback");

        let store = FakeStore::default();
        save_tokens(&store, CloudProvider::Dropbox, &tokens).unwrap();
        let saved = store.load_named(token_key(CloudProvider::Dropbox)).unwrap();
        assert_eq!(serde_json::from_str::<Tokens>(&saved).unwrap(), tokens);
        assert_eq!(
            load_tokens(&store, CloudProvider::Dropbox),
            Some(tokens.clone())
        );

        let failing = FakeStore::default();
        failing.fail_writes.store(true, Ordering::SeqCst);
        assert!(matches!(
            save_tokens(&failing, CloudProvider::Dropbox, &tokens),
            Err(CloudError::Storage(_))
        ));

        forget_tokens(&store, CloudProvider::Dropbox);
        assert!(load_tokens(&store, CloudProvider::Dropbox).is_none());

        let google = FakeTransport::new(vec![Reply::Status(
            200,
            r#"{"access_token":"g-access","expires_in":3600}"#,
        )]);
        let google_app = CloudAppConfig {
            client_id: "gid".into(),
            client_secret: None,
        };
        let tokens = exchange_code(
            &google,
            CloudProvider::GoogleDrive,
            &google_app,
            "http://127.0.0.1:1/callback",
            "code",
            "verifier",
        )
        .unwrap();
        assert_eq!(tokens.access_token, "g-access");
        assert!(tokens.refresh_token.is_none());
        assert_eq!(
            google.take_requests()[0].url,
            "https://oauth2.googleapis.com/token"
        );
    }

    #[test]
    fn refresh_keeps_tokens_on_network_and_rejects_invalid_grant() {
        let app = app_with_secret();
        let near = Tokens {
            access_token: "old".into(),
            refresh_token: Some("refresh-1".into()),
            expires_at: Some(now_unix() + 30),
        };
        let store = FakeStore::default();
        save_tokens(&store, CloudProvider::Dropbox, &near).unwrap();

        // A network failure keeps the tokens for a later retry.
        let fake = FakeTransport::new(vec![Reply::Error]);
        let err = ensure_fresh(&fake, &store, CloudProvider::Dropbox, &app).unwrap_err();
        assert!(matches!(err, CloudError::Network(_)));
        assert_eq!(
            load_tokens(&store, CloudProvider::Dropbox),
            Some(near.clone())
        );
        let requests = fake.take_requests();
        assert_eq!(requests[0].method, "POST");
        assert_eq!(requests[0].url, "https://api.dropboxapi.com/oauth2/token");
        let form = decode_pairs(&requests[0].body);
        assert_eq!(form["grant_type"], "refresh_token");
        assert_eq!(form["refresh_token"], "refresh-1");
        assert_eq!(form["client_id"], "cid");
        assert_eq!(form["client_secret"], "csecret");

        // 5xx is transient too.
        let fake = FakeTransport::new(vec![Reply::Status(503, "unavailable")]);
        assert!(matches!(
            refresh_tokens(&fake, CloudProvider::Dropbox, &app, &near),
            Err(CloudError::Network(_))
        ));

        // invalid_grant is an explicit rejection: tokens are forgotten, Reconnect returned.
        let fake = FakeTransport::new(vec![Reply::Status(
            400,
            r#"{"error":"invalid_grant","error_description":"refresh token is invalid"}"#,
        )]);
        let err = ensure_fresh(&fake, &store, CloudProvider::Dropbox, &app).unwrap_err();
        assert!(matches!(err, CloudError::Reconnect));
        assert!(load_tokens(&store, CloudProvider::Dropbox).is_none());

        // A 401 from the token endpoint is an explicit rejection as well.
        let fake = FakeTransport::new(vec![Reply::Status(401, r#"{"error":"invalid_client"}"#)]);
        assert!(matches!(
            refresh_tokens(&fake, CloudProvider::Dropbox, &app, &near),
            Err(CloudError::Reconnect)
        ));

        // Far from expiry: no request is made.
        let far = Tokens {
            access_token: "old".into(),
            refresh_token: Some("refresh-1".into()),
            expires_at: Some(now_unix() + 3600),
        };
        let store = FakeStore::default();
        save_tokens(&store, CloudProvider::Dropbox, &far).unwrap();
        let fake = FakeTransport::new(vec![]);
        let same = ensure_fresh(&fake, &store, CloudProvider::Dropbox, &app).unwrap();
        assert_eq!(same, far);
        assert!(fake.take_requests().is_empty());
        assert!(!needs_refresh(&far, now_unix()));

        // Near expiry: refresh, keep the old refresh token, save the new access token.
        let store = FakeStore::default();
        save_tokens(&store, CloudProvider::Dropbox, &near).unwrap();
        let fake = FakeTransport::new(vec![Reply::Status(
            200,
            r#"{"access_token":"new-access","expires_in":7200}"#,
        )]);
        let fresh = ensure_fresh(&fake, &store, CloudProvider::Dropbox, &app).unwrap();
        assert_eq!(fresh.access_token, "new-access");
        assert_eq!(fresh.refresh_token.as_deref(), Some("refresh-1"));
        assert!(fresh.expires_at.unwrap() > now_unix() + 60);
        assert_eq!(load_tokens(&store, CloudProvider::Dropbox), Some(fresh));
    }
}
