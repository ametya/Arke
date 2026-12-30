//! Which cloud folders This PC lists (#93): the ones File Explorer's navigation pane shows.
//!
//! Windows lists every Cloud Files sync root, and some providers register one per synced folder
//! (Nutstore: one per library), while the navigation pane shows only the folder each provider pins
//! there (`Desktop\NameSpace` with `System.IsPinnedToNameSpaceTree`). So:
//! - a sync root that is a pinned folder, or inside one, is shown through that pinned folder
//!   (once, under the sync root's own name when they're the same folder);
//! - a provider that pinned any of its roots has its other roots left out, as in Explorer;
//! - a provider that pinned nothing keeps all its roots (Explorer would show none, but they're
//!   still worth a click).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use arke_core::path::{key, key_within};
use gpui::Rgba;
use rust_i18n::t;

use crate::theme;

/// A provider Arke can tell from the path, for the badge and the provider link command. Sync state
/// comes separately from Windows Cloud Files when the provider registers a sync root; some modern
/// Dropbox installations do, while Google Drive is currently detected by path only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum CloudProvider {
    OneDrive,
    Dropbox,
    GoogleDrive,
}

impl CloudProvider {
    /// Its name, for the badge's tooltip.
    pub(crate) fn label(self) -> String {
        match self {
            Self::OneDrive => t!("cloud.provider_onedrive").into_owned(),
            Self::Dropbox => t!("cloud.provider_dropbox").into_owned(),
            Self::GoogleDrive => t!("cloud.provider_google_drive").into_owned(),
        }
    }

    /// The cloud glyph's color. Dropbox and Google Drive are both blue; the tooltip names them.
    pub(crate) fn color(self) -> Rgba {
        match self {
            Self::GoogleDrive => theme::tag_green(),
            Self::OneDrive | Self::Dropbox => theme::tag_blue(),
        }
    }
}

/// The Dropbox and Google Drive folders found on this PC, as (label, path), for the sidebar.
/// Only folders that exist; the client itself is never started.
#[cfg_attr(
    not(windows),
    expect(dead_code, reason = "the sidebar places are Windows' for now")
)]
pub(crate) fn provider_places() -> Vec<(String, PathBuf)> {
    let mut places: Vec<(String, PathBuf)> = Vec::new();
    for provider in [CloudProvider::Dropbox, CloudProvider::GoogleDrive] {
        for path in provider_roots(provider) {
            if !path.is_dir() || places.iter().any(|(_, seen)| seen == &path) {
                continue;
            }
            let label = path.file_name().map_or_else(
                || provider.label(),
                |name| name.to_string_lossy().into_owned(),
            );
            places.push((label, path));
        }
    }
    places
}

/// Which known provider root contains `path`. Dropbox roots may also come from `info.json`; no
/// provider APIs are called and no sync client is started.
pub(crate) fn provider_of(path: &Path) -> Option<CloudProvider> {
    if arke_core::archive_path::in_archive(path) {
        return None;
    }
    let (dropbox, google, onedrive) = provider_root_keys();
    provider_of_key(path, &key(path), dropbox, google, onedrive)
}

/// Cached canonical roots keep each row's provider check to one path normalization, regardless of
/// how many Dropbox, Google Drive, or OneDrive roots are configured.
fn provider_root_keys() -> &'static (Vec<String>, Vec<String>, Vec<String>) {
    static ROOT_KEYS: OnceLock<(Vec<String>, Vec<String>, Vec<String>)> = OnceLock::new();
    ROOT_KEYS.get_or_init(|| {
        let keys = |roots: &[PathBuf]| roots.iter().map(|root| key(root)).collect();
        (
            keys(dropbox_roots()),
            keys(google_roots()),
            keys(onedrive_roots()),
        )
    })
}

#[cfg(test)]
fn provider_of_in(
    path: &Path,
    dropbox: &[PathBuf],
    google: &[PathBuf],
    onedrive: &[PathBuf],
) -> Option<CloudProvider> {
    let keys = |roots: &[PathBuf]| roots.iter().map(|root| key(root)).collect::<Vec<_>>();
    provider_of_key(
        path,
        &key(path),
        &keys(dropbox),
        &keys(google),
        &keys(onedrive),
    )
}

fn provider_of_key(
    path: &Path,
    path_key: &str,
    dropbox: &[String],
    google: &[String],
    onedrive: &[String],
) -> Option<CloudProvider> {
    if dropbox.iter().any(|root| key_within(path_key, root)) {
        return Some(CloudProvider::Dropbox);
    }
    if google.iter().any(|root| key_within(path_key, root)) || is_google_my_drive(path) {
        return Some(CloudProvider::GoogleDrive);
    }
    if onedrive.iter().any(|root| key_within(path_key, root)) {
        return Some(CloudProvider::OneDrive);
    }
    None
}

/// Known OneDrive sync roots, from the client's environment variables and its usual folders.
fn onedrive_roots() -> &'static [PathBuf] {
    static ONEDRIVE_ROOTS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    ONEDRIVE_ROOTS.get_or_init(|| {
        let mut roots = ["OneDrive", "OneDriveCommercial", "OneDriveConsumer"]
            .into_iter()
            .filter_map(std::env::var_os)
            .map(PathBuf::from)
            .collect::<Vec<_>>();
        if let Some(home) = std::env::var_os("USERPROFILE") {
            let home = PathBuf::from(home);
            if let Ok(entries) = std::fs::read_dir(&home) {
                roots.extend(entries.flatten().filter_map(|entry| {
                    let path = entry.path();
                    let name = path.file_name()?.to_str()?;
                    (path.is_dir()
                        && (name.eq_ignore_ascii_case("OneDrive")
                            || name
                                .get(..9)
                                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("OneDrive "))))
                    .then_some(path)
                }));
            }
        }
        roots.sort();
        roots.dedup();
        roots
    })
}

/// Google Drive for desktop mounts its files as `X:\My Drive` (and `My Drive (user@…)`), not
/// under a folder called "Google Drive".
fn is_google_my_drive(path: &Path) -> bool {
    path.ancestors().any(|ancestor| {
        ancestor
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(is_google_root_name)
            && ancestor
                .parent()
                .is_some_and(|parent| parent.parent().is_none())
    })
}

/// The local folders of `provider` Arke knows of. OneDrive has no API link support here.
pub(crate) fn provider_roots(provider: CloudProvider) -> Vec<PathBuf> {
    match provider {
        CloudProvider::Dropbox => dropbox_roots().to_vec(),
        CloudProvider::GoogleDrive => google_roots().to_vec(),
        CloudProvider::OneDrive => Vec::new(),
    }
}

/// Folders for `provider` that exist on this PC (the Cloud accounts page and its defaults).
pub(crate) fn existing_roots(provider: CloudProvider) -> Vec<PathBuf> {
    #[cfg(test)]
    {
        let roots = TEST_ROOTS.with(|roots| {
            roots
                .lock()
                .as_ref()
                .and_then(|map| map.get(&provider).cloned())
        });
        if let Some(roots) = roots {
            return roots;
        }
    }
    provider_roots(provider)
        .into_iter()
        .filter(|root| root.is_dir())
        .collect()
}

#[cfg(test)]
thread_local! {
    /// Roots tests inject for the Cloud accounts page (per test thread).
    static TEST_ROOTS: parking_lot::Mutex<Option<std::collections::HashMap<CloudProvider, Vec<PathBuf>>>> =
        const { parking_lot::Mutex::new(None) };
}

#[cfg(test)]
pub(crate) fn set_test_roots(roots: Option<Vec<(CloudProvider, Vec<PathBuf>)>>) {
    TEST_ROOTS.with(|slot| {
        *slot.lock() = roots.map(|roots| roots.into_iter().collect());
    });
}

/// The user's home folder: `USERPROFILE` (Windows), then `HOME` (Unix).
fn home_dir() -> Option<PathBuf> {
    home_dir_with(
        std::env::var_os("USERPROFILE").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

fn home_dir_with(
    profile: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    [profile, home]
        .into_iter()
        .flatten()
        .find(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// The usual Dropbox and Google Drive folders directly under `home`.
fn home_roots(home: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    (
        vec![home.join("Dropbox")],
        vec![home.join("Google Drive"), home.join("My Drive")],
    )
}

/// The deepest root of `roots` that contains `path`, or none.
pub(crate) fn root_for_path(roots: &[PathBuf], path: &Path) -> Option<PathBuf> {
    let path_key = key(path);
    roots
        .iter()
        .map(|root| (key(root), root))
        .filter(|(root_key, _)| key_within(&path_key, root_key))
        .max_by_key(|(root_key, _)| root_key.len())
        .map(|(_, root)| root.clone())
}

/// The usual Dropbox folders, plus the paths its `info.json` names (a moved Dropbox).
fn dropbox_roots() -> &'static [PathBuf] {
    static DROPBOX_ROOTS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    DROPBOX_ROOTS.get_or_init(|| {
        let mut roots = Vec::new();
        if let Some(home) = home_dir() {
            roots.extend(home_roots(&home).0);
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA")
            && let Ok(text) =
                std::fs::read_to_string(PathBuf::from(local).join("Dropbox/info.json"))
            && let Ok(info) = serde_json::from_str::<serde_json::Value>(&text)
        {
            for account in ["personal", "business"] {
                if let Some(path) = info[account]["path"].as_str() {
                    roots.push(PathBuf::from(path));
                }
            }
        }
        roots.sort();
        roots.dedup();
        roots
    })
}

/// The folder Google Drive for desktop usually uses when it is not a mounted drive, and the
/// `My Drive`/`Shared drives` folders on its mounted drive if it has one.
fn google_roots() -> &'static [PathBuf] {
    static GOOGLE_ROOTS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    GOOGLE_ROOTS.get_or_init(|| {
        let mut roots = Vec::new();
        if let Some(home) = home_dir() {
            roots.extend(home_roots(&home).1);
        }
        #[cfg(windows)]
        for drive in crate::platform::sys::fixed_drive_roots() {
            let Ok(entries) = std::fs::read_dir(&drive) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if is_google_root_name(&name) {
                    roots.push(entry.path());
                }
            }
        }
        roots.sort();
        roots.dedup();
        roots
    })
}

/// Whether a folder directly under a drive is one Google Drive for desktop mounts.
fn is_google_root_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("My Drive")
        || name.eq_ignore_ascii_case("Shared drives")
        || name
            .get(..10)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("My Drive ("))
}

/// A Cloud Files sync root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SyncRoot {
    /// Provider part of the sync root id (`OneDrive` in `OneDrive!S-1-5-...!Personal`).
    pub(crate) provider: String,
    pub(crate) label: String,
    pub(crate) path: PathBuf,
}

/// A folder pinned to the navigation pane: its name there and its target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pinned {
    pub(crate) label: String,
    pub(crate) path: PathBuf,
}

/// What a sync root is called: its folder's own name (#801), so a folder named `工作專案` synced
/// by Synology Drive isn't shown as "Synology Drive" and OneDrive's "OneDrive - Contoso" stays.
/// The provider's display name only stands in for a root with no folder name (a drive root).
pub(crate) fn root_label(display_name: &str, folder: String) -> String {
    if folder.is_empty() {
        display_name.to_owned()
    } else {
        folder
    }
}

/// The cloud folders to list, as (label, path), in the order of the sync roots.
pub(crate) fn pick(roots: &[SyncRoot], pinned: &[Pinned]) -> Vec<(String, PathBuf)> {
    let pinned_keys: Vec<String> = pinned.iter().map(|p| key(&p.path)).collect();
    // The pinned folder each root is shown through, if any.
    let through: Vec<Option<usize>> = roots
        .iter()
        .map(|r| {
            let k = key(&r.path);
            pinned_keys.iter().position(|p| key_within(&k, p))
        })
        .collect();
    let pinning: Vec<&str> = roots
        .iter()
        .zip(&through)
        .filter(|(_, t)| t.is_some())
        .map(|(r, _)| r.provider.as_str())
        .collect();
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    let mut shown_pins: Vec<usize> = Vec::new();
    for (root, through) in roots.iter().zip(&through) {
        match *through {
            Some(pin) if shown_pins.contains(&pin) => {}
            Some(pin) => {
                shown_pins.push(pin);
                let entry = if key(&root.path) == pinned_keys[pin] {
                    (root.label.clone(), root.path.clone())
                } else {
                    (pinned[pin].label.clone(), pinned[pin].path.clone())
                };
                out.push(entry);
            }
            None if pinning.contains(&root.provider.as_str()) => {}
            None => out.push((root.label.clone(), root.path.clone())),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(provider: &str, label: &str, path: &str) -> SyncRoot {
        SyncRoot {
            provider: provider.into(),
            label: label.into(),
            path: path.into(),
        }
    }

    fn pin(label: &str, path: &str) -> Pinned {
        Pinned {
            label: label.into(),
            path: path.into(),
        }
    }

    fn labels(list: &[(String, PathBuf)]) -> Vec<&str> {
        list.iter().map(|(l, _)| l.as_str()).collect()
    }

    #[test]
    fn a_root_is_named_after_its_folder_not_the_provider() {
        assert_eq!(root_label("Synology Drive", "工作專案".into()), "工作專案");
        assert_eq!(
            root_label("OneDrive", "OneDrive - Contoso".into()),
            "OneDrive - Contoso"
        );
        assert_eq!(root_label("OneDrive", "OneDrive".into()), "OneDrive");
        assert_eq!(
            root_label("Synology Drive", String::new()),
            "Synology Drive"
        );
    }

    #[test]
    fn a_synced_folder_keeps_its_own_name_when_listed() {
        let label = root_label("Synology Drive", "工作專案".into());
        let roots = [root("SynologyDrive", &label, r"C:\Users\me\工作專案")];
        let pinned = [pin("Synology Drive", r"C:\Users\me\工作專案")];
        assert_eq!(labels(&pick(&roots, &pinned)), ["工作專案"]);
    }

    #[test]
    fn one_provider_one_root_is_unchanged() {
        let roots = [root("OneDrive", "OneDrive", r"C:\Users\me\OneDrive")];
        let pinned = [pin("OneDrive", r"c:\users\me\onedrive\")];
        assert_eq!(labels(&pick(&roots, &pinned)), ["OneDrive"]);
        assert_eq!(labels(&pick(&roots, &[])), ["OneDrive"], "nothing pinned");
    }

    #[test]
    fn a_provider_with_a_root_per_library_shows_the_pinned_one() {
        let roots = [
            root("Nutstore", "Nutstore", r"C:\Users\me\Nutstore\Nutstore"),
            root("Nutstore", "Nutstore-media", r"D:\media"),
            root("Nutstore", "Nutstore-work", r"C:\Users\me\Nutstore\work"),
            root("OneDrive", "OneDrive", r"C:\Users\me\OneDrive"),
        ];
        let pinned = [
            pin("Nutstore", r"C:\Users\me\Nutstore\Nutstore"),
            pin("OneDrive", r"C:\Users\me\OneDrive"),
        ];
        assert_eq!(labels(&pick(&roots, &pinned)), ["Nutstore", "OneDrive"]);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn roots_inside_a_pinned_folder_show_as_that_folder_once() {
        let roots = [
            root("Nutstore", "Nutstore", r"C:\Users\me\Nutstore\Nutstore"),
            root("Nutstore", "Nutstore-work", r"C:\Users\me\Nutstore\work"),
        ];
        let pinned = [pin("坚果云", r"C:\Users\me\Nutstore")];
        let picked = pick(&roots, &pinned);
        assert_eq!(labels(&picked), ["坚果云"]);
        assert_eq!(picked[0].1, PathBuf::from(r"C:\Users\me\Nutstore"));
    }

    #[test]
    fn a_provider_that_pinned_nothing_keeps_its_roots() {
        let roots = [
            root("Other", "A", r"C:\a"),
            root("Other", "B", r"C:\b"),
            root("OneDrive", "OneDrive", r"C:\Users\me\OneDrive"),
        ];
        let pinned = [pin("OneDrive", r"C:\Users\me\OneDrive")];
        assert_eq!(labels(&pick(&roots, &pinned)), ["A", "B", "OneDrive"]);
    }

    #[test]
    fn a_sibling_with_a_common_prefix_is_not_inside() {
        let roots = [
            root("P", "Docs", r"C:\Docs"),
            root("P", "Docs2", r"C:\Docs2"),
        ];
        let pinned = [pin("Docs", r"C:\Docs")];
        assert_eq!(labels(&pick(&roots, &pinned)), ["Docs"]);
        assert!(!key_within(r"c:\docs2", r"c:\docs"));
    }

    #[test]
    fn home_falls_back_from_userprofile_to_home() {
        let profile = std::ffi::OsStr::new(r"C:\Users\me");
        let home = std::ffi::OsStr::new("/home/me");
        assert_eq!(
            home_dir_with(Some(profile), Some(home)),
            Some(PathBuf::from(r"C:\Users\me"))
        );
        assert_eq!(
            home_dir_with(None, Some(home)),
            Some(PathBuf::from("/home/me"))
        );
        assert_eq!(home_dir_with(Some(std::ffi::OsStr::new("")), None), None);

        let (dropbox, google) = home_roots(Path::new("/home/me"));
        assert_eq!(dropbox, [PathBuf::from("/home/me/Dropbox")]);
        assert_eq!(
            google,
            [
                PathBuf::from("/home/me/Google Drive"),
                PathBuf::from("/home/me/My Drive")
            ]
        );
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn roots_are_found_and_the_deepest_containing_one_wins() {
        let roots = [
            PathBuf::from(r"C:\Users\me\Dropbox"),
            PathBuf::from(r"C:\Users\me\Dropbox\Work"),
        ];
        assert_eq!(
            root_for_path(&roots, Path::new(r"C:\Users\me\Dropbox\Work\a.txt")),
            Some(PathBuf::from(r"C:\Users\me\Dropbox\Work"))
        );
        assert_eq!(
            root_for_path(&roots, Path::new(r"C:\Users\me\Dropbox\b.txt")),
            Some(PathBuf::from(r"C:\Users\me\Dropbox"))
        );
        assert_eq!(
            root_for_path(&roots, Path::new(r"C:\Users\me\Dropbox2\a.txt")),
            None
        );
        assert!(provider_roots(CloudProvider::OneDrive).is_empty());
    }

    #[test]
    fn google_mount_names_are_recognized_without_false_positives() {
        assert!(is_google_root_name("My Drive"));
        assert!(is_google_root_name("my drive (me@example.com)"));
        assert!(is_google_root_name("Shared drives"));
        assert!(!is_google_root_name("My Drives"));
        assert!(!is_google_root_name("My Drive backup"));
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn providers_are_told_from_the_path() {
        let dropbox = [PathBuf::from(r"C:\Users\me\Dropbox")];
        let google = [PathBuf::from(r"C:\Users\me\Google Drive")];
        let onedrive = [PathBuf::from(r"C:\Users\me\OneDrive")];
        let provider = |path| provider_of_in(path, &dropbox, &google, &onedrive);
        assert_eq!(
            provider(Path::new(r"C:\Users\me\OneDrive\photo.jpg")),
            Some(CloudProvider::OneDrive)
        );
        assert_eq!(
            provider(Path::new(r"C:\Users\me\Dropbox\work\a.docx")),
            Some(CloudProvider::Dropbox)
        );
        assert_eq!(
            provider(Path::new(r"C:\Users\me\Google Drive\a.txt")),
            Some(CloudProvider::GoogleDrive)
        );
        assert_eq!(
            provider(Path::new(r"G:\My Drive\notes\a.txt")),
            Some(CloudProvider::GoogleDrive)
        );
        assert_eq!(provider(Path::new(r"C:\Work\a.txt")), None);
        assert_eq!(provider(Path::new(r"C:\Work\Dropbox\a.txt")), None);
        assert_eq!(provider(Path::new(r"C:\Work\Google Drive\a.txt")), None);
        assert_eq!(provider(Path::new(r"C:\Work\OneDrive\a.txt")), None);
    }
}
