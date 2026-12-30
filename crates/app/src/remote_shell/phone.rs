//! What file operations do on phones, e-book readers, cameras and other portable devices (#737),
//! beyond what they do on a server. Each device says what it allows in each of its storages
//! ([`Access`]): what it doesn't is refused at once, before a question is asked or anything is
//! written ([`refused`]), and so is what doesn't fit ([`check_space`]). The menus and the drop
//! policy go by the same answers, kept as the devices gave them, without asking again.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use arke_core::remote::RemoteUrl;
use arke_remote::mtp::{Access, AccessBook, segments, storage_of};
use arke_remote::{RemoteError, Remotes};

use super::remote;
use crate::shell::{FileOp, ShellError};

/// What the devices said they allow, for the drop policy, which has no hub at hand. Set once, by
/// [`keep_book`] as the app's hub starts.
static PHONE_ACCESS: OnceLock<Arc<AccessBook>> = OnceLock::new();

/// Has [`phone_access`] go by what `remotes` learns.
pub(super) fn keep_book(remotes: &Remotes) {
    let _ = PHONE_ACCESS.set(remotes.phone_access_book());
}

/// The device `path` is on, when it is on one.
fn on_device(path: &Path) -> Option<RemoteUrl> {
    remote(path).filter(|url| url.scheme.is_mtp())
}

/// What the device of `path` said it allows there, as last asked: `None` when `path` isn't on a
/// device, or the device wasn't asked yet. Memory only, for the UI thread: the drop policy.
pub(crate) fn phone_access(path: &Path) -> Option<Access> {
    let url = on_device(path)?;
    PHONE_ACCESS.get()?.get(&url.host, &url.path)
}

/// [`phone_access`] from the hub `remotes`: the menus and buttons of a pane, which has one.
pub(crate) fn device_allows(remotes: &Remotes, path: &Path) -> Option<Access> {
    remotes.phone_access(&on_device(path)?)
}

/// Whether `path` is the top of a device or one of its storages: never an item to delete, rename
/// or move, though items can go into a storage.
pub(crate) fn is_storage_root(path: &Path) -> bool {
    on_device(path).is_some_and(|url| segments(&url.path).len() < 2)
}

/// [`device_allows`] for the folder itself: a storage root can take items, but isn't one to
/// delete, rename or move; the device's top takes nothing.
pub(crate) fn item_allows(remotes: &Remotes, path: &Path) -> Option<Access> {
    let mut access = device_allows(remotes, path)?;
    if is_storage_root(path) {
        access.delete = false;
        access.rename = false;
        access.moves = false;
    }
    Some(access)
}

/// What the device of `url` allows now, asking when it wasn't asked yet.
pub(super) fn access_now(remotes: &Remotes, url: &RemoteUrl) -> Result<Access, RemoteError> {
    match remotes.phone_access(url) {
        Some(access) => Ok(access),
        None => remotes.ask_phone_access(url),
    }
}

/// Whether the device of `folder` reports how much room it has now. Devices that don't say
/// take what comes without the tree being weighed first.
pub(super) fn reports_free(remotes: &Remotes, folder: &Path) -> bool {
    let Some(url) = on_device(folder) else {
        return false;
    };
    matches!(access_now(remotes, &url), Ok(access) if access.free.is_some())
}

/// What the device of `path` allows there, asked when it wasn't yet; `None` off devices.
fn allows(remotes: &Remotes, path: &Path) -> Result<Option<Access>, RemoteError> {
    let Some(url) = on_device(path) else {
        return Ok(None);
    };
    match remotes.phone_access(&url) {
        Some(access) => Ok(Some(access)),
        None => remotes.ask_phone_access(&url).map(Some),
    }
}

/// Whether a move from `source` into `folder` stays on one device that moves items itself, as
/// far as it said: it needs no room and leaves nothing to delete.
pub(super) fn moves_within(remotes: &Remotes, source: &Path, folder: &Path) -> bool {
    let (Some(from), Some(to)) = (on_device(source), on_device(folder)) else {
        return false;
    };
    from.same_origin(&to)
        && remotes
            .phone_access(&from)
            .is_some_and(|access| access.moves)
}

/// Why `op` can't be done on the devices it touches: one doesn't allow it, or doesn't answer.
/// `None` when it can, and for an operation that touches no device. Asks the devices not asked
/// yet: a background thread's.
pub(super) fn refused(remotes: &Remotes, op: &FileOp) -> Option<ShellError> {
    check(remotes, op).err().map(ShellError::from)
}

fn check(remotes: &Remotes, op: &FileOp) -> Result<(), RemoteError> {
    let need = |path: &Path, wanted: fn(Access) -> bool| -> Result<(), RemoteError> {
        match allows(remotes, path)? {
            Some(access) if !wanted(access) => Err(RemoteError::ReadOnly),
            _ => Ok(()),
        }
    };
    let need_item = |path: &Path, wanted: fn(Access) -> bool| -> Result<(), RemoteError> {
        if is_storage_root(path) {
            return Err(RemoteError::ReadOnly);
        }
        need(path, wanted)
    };
    match op {
        FileOp::Copy { dest, .. } => need(dest, |a| a.create),
        FileOp::Move { sources, dest } => {
            need(dest, |a| a.create)?;
            // What leaves a device is deleted there, unless the device moves it itself. A
            // storage, or the device itself, never leaves.
            for source in sources {
                if is_storage_root(source) {
                    return Err(RemoteError::ReadOnly);
                }
                if !moves_within(remotes, source, dest) {
                    need(source, |a| a.delete)?;
                }
            }
            Ok(())
        }
        FileOp::Delete { paths, .. } => paths.iter().try_for_each(|p| need_item(p, |a| a.delete)),
        FileOp::Rename { path, .. } => need_item(path, |a| a.rename),
        FileOp::RenameMany { items } => items
            .iter()
            .try_for_each(|(p, _)| need_item(p, |a| a.rename)),
        FileOp::NewFolder { parent, .. } | FileOp::NewFile { parent, .. } => {
            need(parent, |a| a.create)
        }
    }
}

/// Refuses what won't fit, before anything is written: what goes to each storage of a device
/// (`going`: the folder and the bytes), added up, against what it has free now. Devices that
/// don't say, and servers, take what comes; a device that fills up anyway says so then.
pub(super) fn check_space(remotes: &Remotes, going: &[(PathBuf, u64)]) -> Result<(), RemoteError> {
    let mut by_storage: HashMap<(String, String), (RemoteUrl, u64)> = HashMap::new();
    for (folder, size) in going {
        let Some(url) = on_device(folder) else {
            continue;
        };
        let Some(storage) = storage_of(&url.path).map(str::to_owned) else {
            continue;
        };
        let key = (url.host.clone(), storage);
        by_storage.entry(key).or_insert((url, 0)).1 += size;
    }
    for (url, total) in by_storage.values() {
        if let Some(free) = remotes.free_space(url)?
            && free < *total
        {
            log::info!("portable device: {total} bytes to write, {free} free");
            return Err(RemoteError::NoSpace);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use arke_remote::testing_mtp::{FakeDevices, Node};

    use super::*;

    #[test]
    fn storage_roots_are_not_items_to_change() {
        assert!(is_storage_root(Path::new("mtp://phone")));
        assert!(is_storage_root(Path::new("mtp://phone/Internal")));
        assert!(!is_storage_root(Path::new("mtp://phone/Internal/DCIM")));
        assert!(!is_storage_root(Path::new("sftp://host/Internal")));
    }

    #[test]
    fn item_allows_clears_changes_at_a_storage_root() {
        let devices = Arc::new(FakeDevices::default());
        devices.plug(
            "phone",
            "Phone",
            Node::folder([("Internal", Node::folder([("DCIM", Node::folder([]))]))]),
        );
        let remotes = crate::remote_shell::test_remotes_with(devices, std::env::temp_dir());
        let root = RemoteUrl::from_path(Path::new("mtp://phone/Internal")).unwrap();
        remotes.list(&root).unwrap();
        let storage = item_allows(&remotes, Path::new("mtp://phone/Internal")).unwrap();
        assert!(storage.create);
        assert!(!storage.delete && !storage.rename && !storage.moves);
        let inside = item_allows(&remotes, Path::new("mtp://phone/Internal/DCIM")).unwrap();
        assert_eq!(inside, Access::ALL);
    }
}
