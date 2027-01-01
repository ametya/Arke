//! Dropbox and Google Drive share-link creation for local paths under selected roots.

use std::path::{Path, PathBuf};

use arke_core::path::{key, key_within};
use arke_remote::dav::Transport;
use serde_json::Value;

use super::{CloudError, Tokens, encode, error_text, provider_supported, send};
use crate::cloud_places::{CloudProvider, provider_roots, root_for_path};
use crate::settings::Settings;

const DROPBOX_CREATE_LINK: &str =
    "https://api.dropboxapi.com/2/sharing/create_shared_link_with_settings";
const DROPBOX_LIST_LINKS: &str = "https://api.dropboxapi.com/2/sharing/list_shared_links";
const GOOGLE_FILES: &str = "https://www.googleapis.com/drive/v3/files";
const GOOGLE_DRIVES: &str = "https://www.googleapis.com/drive/v3/drives";
const GOOGLE_FOLDER_MIME: &str = "application/vnd.google-apps.folder";

/// Share links for `paths`, all under `provider`'s selected roots that are also detected.
pub(super) fn links_for_paths(
    transport: &dyn Transport,
    tokens: &Tokens,
    settings: &Settings,
    provider: CloudProvider,
    paths: &[PathBuf],
) -> Result<Vec<String>, CloudError> {
    let detected = provider_roots(provider);
    links_for_paths_in(transport, tokens, settings, provider, paths, &detected)
}

/// The provider's selected roots from Settings, limited to roots detected on this PC.
pub(super) fn selected_roots(provider: CloudProvider, settings: &Settings) -> Vec<PathBuf> {
    let detected = provider_roots(provider);
    selected_roots_in(provider, settings, &detected)
}

/// [`links_for_paths`] with the detected roots given, so tests can use their own roots.
fn links_for_paths_in(
    transport: &dyn Transport,
    tokens: &Tokens,
    settings: &Settings,
    provider: CloudProvider,
    paths: &[PathBuf],
    detected: &[PathBuf],
) -> Result<Vec<String>, CloudError> {
    if !provider_supported(provider) {
        return Err(CloudError::NotConfigured);
    }
    let selected = selected_roots_in(provider, settings, detected);
    let mut links = Vec::with_capacity(paths.len());
    for path in paths {
        let root = root_for_path(&selected, path).ok_or_else(|| {
            CloudError::Mapping(format!(
                "{} is not under a selected {} root",
                path.display(),
                provider.label()
            ))
        })?;
        let link = match provider {
            CloudProvider::Dropbox => dropbox_link(transport, tokens, &root, path)?,
            CloudProvider::GoogleDrive => google_link(transport, tokens, &root, path)?,
            CloudProvider::OneDrive => return Err(CloudError::NotConfigured),
        };
        links.push(link);
    }
    Ok(links)
}

/// [`selected_roots`] with the detected roots given, so tests can use their own roots.
fn selected_roots_in(
    provider: CloudProvider,
    settings: &Settings,
    detected: &[PathBuf],
) -> Vec<PathBuf> {
    let wanted = match provider {
        CloudProvider::Dropbox => &settings.cloud_dropbox_roots,
        CloudProvider::GoogleDrive => &settings.cloud_google_roots,
        CloudProvider::OneDrive => return Vec::new(),
    };
    let detected_keys: Vec<String> = detected.iter().map(|root| key(root)).collect();
    wanted
        .iter()
        .filter(|root| detected_keys.contains(&key(root)))
        .cloned()
        .collect()
}

/// The components of `path` below `root`, or none when `path` is the root itself or outside it.
fn relative_parts(root: &Path, path: &Path) -> Option<Vec<String>> {
    let path_key = key(path);
    let root_key = key(root);
    if path_key == root_key || !key_within(&path_key, &root_key) {
        return None;
    }
    let root_components = root.components().count();
    let parts: Vec<String> = path
        .components()
        .skip(root_components)
        .map(|component| component.as_os_str().to_str().map(str::to_owned))
        .collect::<Option<_>>()?;
    if parts.is_empty() { None } else { Some(parts) }
}

/// The Dropbox API path for a local file under `root`: `/`-separated, starting with `/`.
pub(super) fn dropbox_api_path(root: &Path, path: &Path) -> Option<String> {
    let parts = relative_parts(root, path)?;
    Some(format!("/{}", parts.join("/")))
}

/// Escapes `name` as a single-quoted Google Drive query literal.
pub(super) fn google_query_literal(name: &str) -> String {
    name.replace('\\', "\\\\").replace('\'', "\\'")
}

fn bearer(tokens: &Tokens) -> String {
    format!("Bearer {}", tokens.access_token)
}

fn api_get(
    transport: &dyn Transport,
    tokens: &Tokens,
    url: &str,
) -> Result<(u16, Vec<u8>), CloudError> {
    send(
        transport,
        "GET",
        url,
        vec![("Authorization", bearer(tokens))],
        Vec::new(),
    )
}

fn api_post(
    transport: &dyn Transport,
    tokens: &Tokens,
    url: &str,
    json: &str,
) -> Result<(u16, Vec<u8>), CloudError> {
    send(
        transport,
        "POST",
        url,
        vec![
            ("Authorization", bearer(tokens)),
            ("Content-Type", "application/json".to_owned()),
        ],
        json.as_bytes().to_vec(),
    )
}

fn api_error(status: u16, body: &[u8]) -> CloudError {
    let detail = error_text(body);
    let message = if detail.is_empty() {
        format!("HTTP {status}")
    } else {
        format!("HTTP {status}: {detail}")
    };
    CloudError::Provider(message)
}

fn parse_json(body: &[u8]) -> Result<Value, CloudError> {
    serde_json::from_slice(body)
        .map_err(|err| CloudError::Provider(format!("invalid JSON from provider: {err}")))
}

fn json_string_field(body: &[u8], field: &str) -> Result<String, CloudError> {
    parse_json(body)?
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| CloudError::Provider(format!("provider response has no {field}")))
}

fn dropbox_link(
    transport: &dyn Transport,
    tokens: &Tokens,
    root: &Path,
    path: &Path,
) -> Result<String, CloudError> {
    let api_path = dropbox_api_path(root, path).ok_or_else(|| {
        CloudError::Mapping(format!(
            "{} is not inside {}",
            path.display(),
            root.display()
        ))
    })?;
    let body = serde_json::json!({"path": api_path}).to_string();
    let (status, response) = api_post(transport, tokens, DROPBOX_CREATE_LINK, &body)?;
    if (200..300).contains(&status) {
        return json_string_field(&response, "url");
    }
    if status == 409 || String::from_utf8_lossy(&response).contains("shared_link_already_exists") {
        let body = serde_json::json!({"path": api_path, "direct_only": true}).to_string();
        let (status, response) = api_post(transport, tokens, DROPBOX_LIST_LINKS, &body)?;
        if !(200..300).contains(&status) {
            return Err(api_error(status, &response));
        }
        return parse_json(&response)?
            .get("links")
            .and_then(Value::as_array)
            .and_then(|links| links.first())
            .and_then(|link| link.get("url"))
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| CloudError::Provider("Dropbox returned no shared link".into()));
    }
    Err(api_error(status, &response))
}

fn is_google_my_drive_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("My Drive")
        || name
            .get(..10)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("My Drive ("))
}

fn google_link(
    transport: &dyn Transport,
    tokens: &Tokens,
    root: &Path,
    path: &Path,
) -> Result<String, CloudError> {
    let parts = relative_parts(root, path).ok_or_else(|| {
        CloudError::Mapping(format!(
            "{} is not inside {}",
            path.display(),
            root.display()
        ))
    })?;
    let root_name = root
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or_default();
    let (mut parent, items): (String, &[String]) = if is_google_my_drive_name(root_name) {
        ("root".to_owned(), &parts)
    } else if root_name.eq_ignore_ascii_case("Shared drives") {
        let (drive_name, items) = parts.split_first().ok_or_else(|| {
            CloudError::Mapping("Shared drives root itself cannot be shared".into())
        })?;
        let drive_id = resolve_shared_drive(transport, tokens, drive_name)?;
        (drive_id, items)
    } else {
        return Err(CloudError::Mapping(format!(
            "Google Drive root {} is not My Drive or Shared drives",
            root.display()
        )));
    };
    if items.is_empty() {
        return Err(CloudError::Mapping(
            "shared drive root itself cannot be shared".into(),
        ));
    }
    let last = items.len() - 1;
    for (index, name) in items.iter().enumerate() {
        parent = find_drive_item(transport, tokens, name, &parent, index < last)?;
    }
    let file_id = parent;
    create_anyone_permission(transport, tokens, &file_id)?;
    let url = format!(
        "{GOOGLE_FILES}/{}?fields=webViewLink&supportsAllDrives=true",
        encode(&file_id)
    );
    let (status, body) = api_get(transport, tokens, &url)?;
    if !(200..300).contains(&status) {
        return Err(api_error(status, &body));
    }
    json_string_field(&body, "webViewLink")
}

fn resolve_shared_drive(
    transport: &dyn Transport,
    tokens: &Tokens,
    name: &str,
) -> Result<String, CloudError> {
    let q = format!("name='{}'", google_query_literal(name));
    let url = format!("{GOOGLE_DRIVES}?q={}", encode(&q));
    let (status, body) = api_get(transport, tokens, &url)?;
    if !(200..300).contains(&status) {
        return Err(api_error(status, &body));
    }
    let value = parse_json(&body)?;
    let drives = value
        .get("drives")
        .and_then(Value::as_array)
        .ok_or_else(|| CloudError::Provider("Google Drive response has no drives".into()))?;
    if drives.len() != 1 {
        return Err(CloudError::Mapping(format!(
            "shared drive {name:?} matched {} drives",
            drives.len()
        )));
    }
    drives[0]
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| CloudError::Provider("Google Drive response has no drive id".into()))
}

fn find_drive_item(
    transport: &dyn Transport,
    tokens: &Tokens,
    name: &str,
    parent: &str,
    folder_only: bool,
) -> Result<String, CloudError> {
    let mut q = format!(
        "name = '{}' and '{}' in parents and trashed = false",
        google_query_literal(name),
        google_query_literal(parent)
    );
    if folder_only {
        q.push_str(" and mimeType = '");
        q.push_str(GOOGLE_FOLDER_MIME);
        q.push('\'');
    }
    let url = format!(
        "{GOOGLE_FILES}?q={}&fields=files(id,name,mimeType)&supportsAllDrives=true&includeItemsFromAllDrives=true",
        encode(&q)
    );
    let (status, body) = api_get(transport, tokens, &url)?;
    if !(200..300).contains(&status) {
        return Err(api_error(status, &body));
    }
    let value = parse_json(&body)?;
    let files = value
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| CloudError::Provider("Google Drive response has no files".into()))?;
    if files.len() != 1 {
        return Err(CloudError::Mapping(format!(
            "Google Drive name {name:?} matched {} items",
            files.len()
        )));
    }
    files[0]
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| CloudError::Provider("Google Drive item has no id".into()))
}

fn create_anyone_permission(
    transport: &dyn Transport,
    tokens: &Tokens,
    file_id: &str,
) -> Result<(), CloudError> {
    let url = format!(
        "{GOOGLE_FILES}/{}/permissions?supportsAllDrives=true",
        encode(file_id)
    );
    let body = serde_json::json!({"role": "reader", "type": "anyone"}).to_string();
    let (status, response) = api_post(transport, tokens, &url, &body)?;
    if (200..300).contains(&status) || permission_exists(status, &response) {
        Ok(())
    } else {
        Err(api_error(status, &response))
    }
}

fn permission_exists(status: u16, body: &[u8]) -> bool {
    if status == 409 {
        return true;
    }
    let text = String::from_utf8_lossy(body).to_ascii_lowercase();
    text.contains("alreadyexists") || text.contains("already exists")
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, VecDeque};

    use arke_remote::RemoteError;
    use arke_remote::dav::{Body, Progress, Request};
    use parking_lot::Mutex;

    use super::*;
    use crate::cloud_accounts::decode;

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

    fn tokens() -> Tokens {
        Tokens {
            access_token: "access-token".into(),
            refresh_token: Some("refresh".into()),
            expires_at: None,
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

    fn header<'a>(request: &'a Recorded, name: &str) -> Option<&'a str> {
        request
            .headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn dropbox_settings(root: &Path) -> Settings {
        Settings {
            cloud_dropbox_roots: vec![root.to_path_buf()],
            ..Settings::default()
        }
    }

    fn google_settings(root: &Path) -> Settings {
        Settings {
            cloud_google_roots: vec![root.to_path_buf()],
            ..Settings::default()
        }
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn dropbox_api_path_handles_spaces_and_unicode() {
        let root = Path::new(r"C:\Users\me\Dropbox");
        assert_eq!(
            dropbox_api_path(root, Path::new(r"C:\Users\me\Dropbox\Photos\a.jpg")).as_deref(),
            Some("/Photos/a.jpg")
        );
        assert_eq!(
            dropbox_api_path(root, Path::new(r"C:\Users\me\Dropbox\Données\日本 語.txt"))
                .as_deref(),
            Some("/Données/日本 語.txt")
        );
        assert_eq!(dropbox_api_path(root, root), None);
        assert_eq!(
            dropbox_api_path(root, Path::new(r"C:\Users\me\Dropbox2\a.txt")),
            None
        );
    }

    #[test]
    fn google_query_literal_escapes_quotes_and_backslashes() {
        assert_eq!(google_query_literal("a'b\\c"), "a\\'b\\\\c");
        assert_eq!(google_query_literal("plain"), "plain");
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn dropbox_maps_selected_root_and_creates_link() {
        let root = PathBuf::from(r"C:\Users\me\Dropbox");
        let path = root.join(r"Photos\a.jpg");
        let settings = dropbox_settings(&root);
        let detected = vec![root.clone()];
        let fake = FakeTransport::new(vec![Reply::Status(
            200,
            r#"{"url":"https://www.dropbox.com/s/abc/a.jpg?dl=0"}"#,
        )]);
        let links = links_for_paths_in(
            &fake,
            &tokens(),
            &settings,
            CloudProvider::Dropbox,
            std::slice::from_ref(&path),
            &detected,
        )
        .unwrap();
        assert_eq!(links, ["https://www.dropbox.com/s/abc/a.jpg?dl=0"]);
        let requests = fake.take_requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, "POST");
        assert_eq!(requests[0].url, DROPBOX_CREATE_LINK);
        assert_eq!(
            header(&requests[0], "Authorization"),
            Some("Bearer access-token")
        );
        assert_eq!(
            header(&requests[0], "Content-Type"),
            Some("application/json")
        );
        let body: Value = serde_json::from_str(&requests[0].body).unwrap();
        assert_eq!(body["path"], "/Photos/a.jpg");

        // Root itself, an outside path, an unselected root and a root no longer detected map to
        // nothing and send no request.
        let fake = FakeTransport::new(vec![]);
        let mapping = [
            (settings, root.clone()),
            (
                Settings::default(),
                PathBuf::from(r"C:\Users\me\Dropbox2\a.jpg"),
            ),
            (Settings::default(), root.join(r"Photos\a.jpg")),
        ];
        for (settings, path) in mapping {
            assert!(matches!(
                links_for_paths_in(
                    &fake,
                    &tokens(),
                    &settings,
                    CloudProvider::Dropbox,
                    std::slice::from_ref(&path),
                    &detected,
                ),
                Err(CloudError::Mapping(_))
            ));
        }
        let other = PathBuf::from(r"C:\Users\me\Dropbox2");
        let not_detected = Settings {
            cloud_dropbox_roots: vec![other],
            ..Settings::default()
        };
        assert!(matches!(
            links_for_paths_in(
                &fake,
                &tokens(),
                &not_detected,
                CloudProvider::Dropbox,
                std::slice::from_ref(&path),
                &detected,
            ),
            Err(CloudError::Mapping(_))
        ));
        assert!(fake.take_requests().is_empty());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn dropbox_returns_existing_shared_link() {
        let root = PathBuf::from(r"C:\Users\me\Dropbox");
        let path = root.join(r"Photos\a.jpg");
        let fake = FakeTransport::new(vec![
            Reply::Status(
                409,
                r#"{"error_summary":"shared_link_already_exists/..","error":{".tag":"shared_link_already_exists"}}"#,
            ),
            Reply::Status(200, r#"{"links":[{"url":"https://existing.example/a"}]}"#),
        ]);
        let links = links_for_paths_in(
            &fake,
            &tokens(),
            &dropbox_settings(&root),
            CloudProvider::Dropbox,
            std::slice::from_ref(&path),
            std::slice::from_ref(&root),
        )
        .unwrap();
        assert_eq!(links, ["https://existing.example/a"]);
        let requests = fake.take_requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[1].url, DROPBOX_LIST_LINKS);
        let body: Value = serde_json::from_str(&requests[1].body).unwrap();
        assert_eq!(body["path"], "/Photos/a.jpg");
        assert_eq!(body["direct_only"], true);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn google_maps_my_drive_path_with_escaped_query() {
        let root = PathBuf::from(r"C:\Users\me\My Drive");
        let path = root.join(r"Docs\O'Brien\it's.txt");
        let fake = FakeTransport::new(vec![
            Reply::Status(
                200,
                r#"{"files":[{"id":"id-docs","name":"Docs","mimeType":"application/vnd.google-apps.folder"}]}"#,
            ),
            Reply::Status(
                200,
                r#"{"files":[{"id":"id-obrien","name":"O'Brien","mimeType":"application/vnd.google-apps.folder"}]}"#,
            ),
            Reply::Status(
                200,
                r#"{"files":[{"id":"file-id","name":"it's.txt","mimeType":"text/plain"}]}"#,
            ),
            Reply::Status(200, "{}"),
            Reply::Status(
                200,
                r#"{"webViewLink":"https://drive.google.com/file/d/file-id/view"}"#,
            ),
        ]);
        let links = links_for_paths_in(
            &fake,
            &tokens(),
            &google_settings(&root),
            CloudProvider::GoogleDrive,
            std::slice::from_ref(&path),
            std::slice::from_ref(&root),
        )
        .unwrap();
        assert_eq!(links, ["https://drive.google.com/file/d/file-id/view"]);

        let requests = fake.take_requests();
        assert_eq!(requests.len(), 5);
        for request in &requests {
            assert_eq!(
                header(request, "Authorization"),
                Some("Bearer access-token")
            );
        }

        let first = query_params(&requests[0].url);
        assert_eq!(
            first["q"],
            "name = 'Docs' and 'root' in parents and trashed = false and mimeType = 'application/vnd.google-apps.folder'"
        );
        assert_eq!(first["fields"], "files(id,name,mimeType)");
        assert_eq!(first["supportsAllDrives"], "true");
        assert_eq!(first["includeItemsFromAllDrives"], "true");

        let second = query_params(&requests[1].url);
        assert_eq!(
            second["q"],
            "name = 'O\\'Brien' and 'id-docs' in parents and trashed = false and mimeType = 'application/vnd.google-apps.folder'"
        );

        let third = query_params(&requests[2].url);
        assert_eq!(
            third["q"],
            "name = 'it\\'s.txt' and 'id-obrien' in parents and trashed = false"
        );

        assert_eq!(requests[3].method, "POST");
        assert_eq!(
            requests[3].url,
            "https://www.googleapis.com/drive/v3/files/file-id/permissions?supportsAllDrives=true"
        );
        let body: Value = serde_json::from_str(&requests[3].body).unwrap();
        assert_eq!(
            body,
            serde_json::json!({"role": "reader", "type": "anyone"})
        );

        assert_eq!(requests[4].method, "GET");
        assert_eq!(
            requests[4].url,
            "https://www.googleapis.com/drive/v3/files/file-id?fields=webViewLink&supportsAllDrives=true"
        );
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn google_maps_shared_drive_path() {
        let root = PathBuf::from(r"G:\Shared drives");
        let path = root.join(r"Team\Docs\a.txt");
        let fake = FakeTransport::new(vec![
            Reply::Status(200, r#"{"drives":[{"id":"drive-id","name":"Team"}]}"#),
            Reply::Status(200, r#"{"files":[{"id":"id-docs","name":"Docs"}]}"#),
            Reply::Status(200, r#"{"files":[{"id":"file-id","name":"a.txt"}]}"#),
            Reply::Status(200, "{}"),
            Reply::Status(
                200,
                r#"{"webViewLink":"https://drive.google.com/file/d/file-id/view"}"#,
            ),
        ]);
        let links = links_for_paths_in(
            &fake,
            &tokens(),
            &google_settings(&root),
            CloudProvider::GoogleDrive,
            std::slice::from_ref(&path),
            std::slice::from_ref(&root),
        )
        .unwrap();
        assert_eq!(links, ["https://drive.google.com/file/d/file-id/view"]);

        let requests = fake.take_requests();
        assert_eq!(requests.len(), 5);
        assert!(
            requests[0]
                .url
                .starts_with("https://www.googleapis.com/drive/v3/drives?")
        );
        assert_eq!(query_params(&requests[0].url)["q"], "name='Team'");
        assert_eq!(
            query_params(&requests[1].url)["q"],
            "name = 'Docs' and 'drive-id' in parents and trashed = false and mimeType = 'application/vnd.google-apps.folder'"
        );
        assert_eq!(
            query_params(&requests[2].url)["q"],
            "name = 'a.txt' and 'id-docs' in parents and trashed = false"
        );
        for request in &requests[1..3] {
            let params = query_params(&request.url);
            assert_eq!(params["supportsAllDrives"], "true");
            assert_eq!(params["includeItemsFromAllDrives"], "true");
        }
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn google_ambiguity_and_legacy_roots_fail_mapping() {
        let root = PathBuf::from(r"C:\Users\me\My Drive");
        let path = root.join(r"Docs\a.txt");
        let settings = google_settings(&root);
        let detected = vec![root.clone()];

        for body in [r#"{"files":[]}"#, r#"{"files":[{"id":"a"},{"id":"b"}]}"#] {
            let fake = FakeTransport::new(vec![Reply::Status(200, body)]);
            assert!(matches!(
                links_for_paths_in(
                    &fake,
                    &tokens(),
                    &settings,
                    CloudProvider::GoogleDrive,
                    std::slice::from_ref(&path),
                    &detected,
                ),
                Err(CloudError::Mapping(_))
            ));
        }

        // Legacy Google Drive backup folder: no request at all.
        let legacy = PathBuf::from(r"C:\Users\me\Google Drive");
        let legacy_path = legacy.join(r"Docs\a.txt");
        let fake = FakeTransport::new(vec![]);
        assert!(matches!(
            links_for_paths_in(
                &fake,
                &tokens(),
                &google_settings(&legacy),
                CloudProvider::GoogleDrive,
                std::slice::from_ref(&legacy_path),
                std::slice::from_ref(&legacy),
            ),
            Err(CloudError::Mapping(_))
        ));

        // Unselected root and root itself.
        let fake = FakeTransport::new(vec![]);
        assert!(matches!(
            links_for_paths_in(
                &fake,
                &tokens(),
                &Settings::default(),
                CloudProvider::GoogleDrive,
                std::slice::from_ref(&path),
                &detected,
            ),
            Err(CloudError::Mapping(_))
        ));
        assert!(matches!(
            links_for_paths_in(
                &fake,
                &tokens(),
                &settings,
                CloudProvider::GoogleDrive,
                std::slice::from_ref(&root),
                &detected,
            ),
            Err(CloudError::Mapping(_))
        ));

        // Ambiguous shared drive name and a shared drive root itself.
        let shared_root = PathBuf::from(r"G:\Shared drives");
        let shared_path = shared_root.join(r"Team\Docs\a.txt");
        let fake = FakeTransport::new(vec![Reply::Status(
            200,
            r#"{"drives":[{"id":"one","name":"Team"},{"id":"two","name":"Team"}]}"#,
        )]);
        assert!(matches!(
            links_for_paths_in(
                &fake,
                &tokens(),
                &google_settings(&shared_root),
                CloudProvider::GoogleDrive,
                std::slice::from_ref(&shared_path),
                std::slice::from_ref(&shared_root),
            ),
            Err(CloudError::Mapping(_))
        ));
        let fake = FakeTransport::new(vec![]);
        assert!(matches!(
            links_for_paths_in(
                &fake,
                &tokens(),
                &google_settings(&shared_root),
                CloudProvider::GoogleDrive,
                std::slice::from_ref(&shared_root),
                std::slice::from_ref(&shared_root),
            ),
            Err(CloudError::Mapping(_))
        ));

        assert!(matches!(
            links_for_paths_in(
                &fake,
                &tokens(),
                &Settings::default(),
                CloudProvider::OneDrive,
                &[],
                &[],
            ),
            Err(CloudError::NotConfigured)
        ));
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn api_http_errors_are_provider_errors() {
        let root = PathBuf::from(r"C:\Users\me\Dropbox");
        let path = root.join(r"Photos\a.jpg");
        let fake = FakeTransport::new(vec![Reply::Status(
            400,
            r#"{"error_summary":"path/not_found/","error":{".tag":"path/not_found"}}"#,
        )]);
        let err = links_for_paths_in(
            &fake,
            &tokens(),
            &dropbox_settings(&root),
            CloudProvider::Dropbox,
            std::slice::from_ref(&path),
            std::slice::from_ref(&root),
        )
        .unwrap_err();
        assert!(
            matches!(&err, CloudError::Provider(message) if message.contains("HTTP 400")),
            "{err:?}"
        );
        assert!(!err.to_string().contains("access-token"));

        let fake = FakeTransport::new(vec![Reply::Status(
            403,
            r#"{"error":{"message":"permission denied"}}"#,
        )]);
        let google_root = PathBuf::from(r"C:\Users\me\My Drive");
        let google_path = google_root.join("a.txt");
        let err = links_for_paths_in(
            &fake,
            &tokens(),
            &google_settings(&google_root),
            CloudProvider::GoogleDrive,
            std::slice::from_ref(&google_path),
            std::slice::from_ref(&google_root),
        )
        .unwrap_err();
        assert!(
            matches!(&err, CloudError::Provider(message) if message.contains("HTTP 403")),
            "{err:?}"
        );
        assert!(!err.to_string().contains("access-token"));

        // A transport failure is a network error.
        let fake = FakeTransport::new(vec![Reply::Error]);
        let err = links_for_paths_in(
            &fake,
            &tokens(),
            &google_settings(&google_root),
            CloudProvider::GoogleDrive,
            std::slice::from_ref(&google_path),
            std::slice::from_ref(&google_root),
        )
        .unwrap_err();
        assert!(matches!(err, CloudError::Network(_)));
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn existing_permission_is_not_an_error() {
        let root = PathBuf::from(r"C:\Users\me\My Drive");
        let path = root.join("a.txt");
        let fake = FakeTransport::new(vec![
            Reply::Status(200, r#"{"files":[{"id":"file-id","name":"a.txt"}]}"#),
            Reply::Status(
                409,
                r#"{"error":{"code":409,"message":"The permission already exists","errors":[{"reason":"alreadyExists"}]}}"#,
            ),
            Reply::Status(
                200,
                r#"{"webViewLink":"https://drive.google.com/file/d/file-id/view"}"#,
            ),
        ]);
        let links = links_for_paths_in(
            &fake,
            &tokens(),
            &google_settings(&root),
            CloudProvider::GoogleDrive,
            std::slice::from_ref(&path),
            std::slice::from_ref(&root),
        )
        .unwrap();
        assert_eq!(links, ["https://drive.google.com/file/d/file-id/view"]);
    }

    #[test]
    fn provider_roots_are_still_the_detected_ones() {
        assert!(provider_roots(CloudProvider::OneDrive).is_empty());
    }
}
