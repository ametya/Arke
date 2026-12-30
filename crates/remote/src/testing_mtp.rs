// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! A fake phone for tests (#292, #737): devices and their files in memory, behind the same
//! [`Portable`] trait the WPD backend implements, so everything above it is tested without a
//! phone. It behaves as a device does: it refuses what its [`Access`] doesn't allow, announces a
//! file before its bytes (a write cut off leaves part of it), deletes a folder only once it is
//! empty, and can be made to run out of space, lose its cable or lock its screen partway.

#![expect(missing_docs, reason = "test support: a failure should stop the test")]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::time::SystemTime;

use parking_lot::Mutex;

use crate::error::{RemoteError, RemoteResult};
use crate::hub::TransferSink;
use crate::mtp::{
    Access, Device, NewFile, Object, Portable, WriteFailure, parent_and_name, segments, storage_of,
};

/// A file or folder on a fake device.
#[derive(Clone, Debug)]
pub enum Node {
    File(Vec<u8>),
    Folder(BTreeMap<String, Self>),
}

impl Node {
    /// A folder holding `items`.
    pub fn folder<const N: usize>(items: [(&str, Self); N]) -> Self {
        Self::Folder(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    }

    /// A file holding `bytes`.
    pub fn file(bytes: &[u8]) -> Self {
        Self::File(bytes.to_vec())
    }

    /// The file's bytes; `None` for a folder.
    pub fn bytes(&self) -> Option<&[u8]> {
        match self {
            Self::File(bytes) => Some(bytes),
            Self::Folder(_) => None,
        }
    }

    /// The names in the folder; none for a file.
    pub fn names(&self) -> Vec<String> {
        match self {
            Self::Folder(items) => items.keys().cloned().collect(),
            Self::File(_) => Vec::new(),
        }
    }

    fn at(&self, path: &str) -> Option<&Self> {
        let mut node = self;
        for name in segments(path) {
            match node {
                Self::Folder(items) => node = items.get(name)?,
                Self::File(_) => return None,
            }
        }
        Some(node)
    }

    fn at_mut(&mut self, path: &str) -> Option<&mut Self> {
        let mut node = self;
        for name in segments(path) {
            match node {
                Self::Folder(items) => node = items.get_mut(name)?,
                Self::File(_) => return None,
            }
        }
        Some(node)
    }

    /// The folder `path`'s items.
    fn items_mut(&mut self, path: &str) -> RemoteResult<&mut BTreeMap<String, Self>> {
        match self.at_mut(path) {
            Some(Self::Folder(items)) => Ok(items),
            Some(Self::File(_)) => Err(RemoteError::Server("not a folder".into())),
            None => Err(RemoteError::NotFound),
        }
    }

    /// Bytes in it, all the way down.
    fn size(&self) -> u64 {
        match self {
            Self::File(bytes) => bytes.len() as u64,
            Self::Folder(items) => items.values().map(Self::size).sum(),
        }
    }

    fn object(name: &str, node: &Self) -> Object {
        Object {
            name: name.to_owned(),
            is_folder: matches!(node, Self::Folder(_)),
            size: match node {
                Self::File(bytes) => bytes.len() as u64,
                Self::Folder(_) => 0,
            },
            modified: Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000)),
        }
    }
}

/// The longest name a fake device holds, in UTF-8 bytes, as an Android phone's file system: a
/// name Windows takes can be too long for it.
const LONGEST_NAME: usize = 255;

/// Refuses a name the device can't hold, before anything is made.
fn holds(name: &str) -> RemoteResult<()> {
    if name.len() > LONGEST_NAME {
        return Err(RemoteError::Server("file name too long".into()));
    }
    Ok(())
}

/// What happens partway through a write ([`FakeDevices::trip`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trip {
    /// The cable is pulled: the device goes, with what it was sent so far.
    Unplug,
    /// The screen locks: the device refuses everything until it is unlocked.
    Lock,
    /// The device takes no more bytes but ends the file as if it were whole: it is short.
    Short,
}

/// One fake device.
struct Fake {
    device: Device,
    root: Node,
    locked: bool,
    /// What it allows; its free space is counted down as it is written to.
    access: Access,
    /// After how many more bytes written what happens.
    trip: Option<(u64, Trip)>,
    /// What it won't delete.
    kept: Vec<String>,
    /// It gives no last-change date for anything it lists.
    undated: bool,
}

impl Fake {
    /// `object`, without its date when the device gives none.
    fn shown(&self, object: Object) -> Object {
        Object {
            modified: object.modified.filter(|_| !self.undated),
            ..object
        }
    }
}

impl Fake {
    /// Appends `bytes` to the file `path`, as far as the space and a trip let it; says the trip.
    fn append(&mut self, path: &str, bytes: &[u8]) -> RemoteResult<Option<Trip>> {
        let mut bytes = bytes;
        let mut tripped = None;
        if let Some((left, trip)) = self.trip {
            let n = bytes.len() as u64;
            if n >= left {
                bytes = &bytes[..usize::try_from(left).unwrap_or(0)];
                self.trip = None;
                tripped = Some(trip);
            } else {
                self.trip = Some((left - n, trip));
            }
        }
        let room = self.access.free.unwrap_or(u64::MAX);
        let fits = (bytes.len() as u64) <= room;
        if !fits {
            bytes = &bytes[..usize::try_from(room).unwrap_or(0)];
        }
        if let Some(free) = &mut self.access.free {
            *free -= bytes.len() as u64;
        }
        match self.root.at_mut(path) {
            Some(Node::File(data)) => data.extend_from_slice(bytes),
            _ => return Err(RemoteError::NotFound),
        }
        if fits {
            Ok(tripped)
        } else {
            Err(RemoteError::NoSpace)
        }
    }
}

/// Fake devices: plug them in and out, lock their screens, say what they allow.
#[derive(Default)]
pub struct FakeDevices {
    devices: Mutex<Vec<Fake>>,
    /// Devices whose cable was pulled, as they were then ([`Self::replug`]).
    away: Mutex<Vec<Fake>>,
    /// What the devices were asked to change, in order: "write /a", "move /a -> /b".
    journal: Mutex<Vec<String>>,
    /// Each file written and the date it was given, in order ([`Self::written_dates`]).
    dates: Mutex<Vec<(String, Option<SystemTime>)>>,
}

impl FakeDevices {
    /// Connects a device named `name` with key `key` holding `root` (its storages). It allows
    /// everything, with no limit of space.
    pub fn plug(&self, key: &str, name: &str, root: Node) {
        self.devices.lock().push(Fake {
            device: Device {
                key: key.to_owned(),
                name: name.to_owned(),
            },
            root,
            locked: false,
            access: Access::ALL,
            trip: None,
            kept: Vec::new(),
            undated: false,
        });
    }

    /// The device gives no last-change date for anything it lists, as some do.
    pub fn set_undated(&self, key: &str) {
        self.change(key, |fake| fake.undated = true);
    }

    /// Disconnects the device `key`; it keeps what it holds.
    pub fn unplug(&self, key: &str) {
        move_fake(&self.devices, &self.away, key);
    }

    /// Connects the device `key` again, as it was when unplugged.
    pub fn replug(&self, key: &str) {
        move_fake(&self.away, &self.devices, key);
    }

    /// Locks or unlocks the device's screen (locked devices refuse access).
    pub fn set_locked(&self, key: &str, locked: bool) {
        self.change(key, |fake| fake.locked = locked);
    }

    /// What the device allows from now on; its `free` is the space it has.
    pub fn set_access(&self, key: &str, access: Access) {
        self.change(key, |fake| fake.access = access);
    }

    /// Has `trip` happen after `bytes` more bytes are written to the device.
    pub fn trip(&self, key: &str, bytes: u64, trip: Trip) {
        self.change(key, |fake| fake.trip = Some((bytes, trip)));
    }

    /// The device won't delete `path`.
    pub fn keep(&self, key: &str, path: &str) {
        self.change(key, |fake| fake.kept.push(path.to_owned()));
    }

    /// What is at `path` on the device, plugged in or not.
    pub fn node(&self, key: &str, path: &str) -> Option<Node> {
        let find = |fakes: &[Fake]| {
            let fake = fakes.iter().find(|f| f.device.key == key)?;
            fake.root.at(path).cloned()
        };
        find(&self.devices.lock()).or_else(|| find(&self.away.lock()))
    }

    /// The free space the device has left, when it was given a limit.
    pub fn free(&self, key: &str) -> Option<u64> {
        self.devices
            .lock()
            .iter()
            .find(|f| f.device.key == key)
            .and_then(|f| f.access.free)
    }

    /// What the devices were asked to change, in order.
    pub fn journal(&self) -> Vec<String> {
        self.journal.lock().clone()
    }

    /// Each file written and the last change it was given (`None`: now), in order.
    pub fn written_dates(&self) -> Vec<(String, Option<SystemTime>)> {
        self.dates.lock().clone()
    }

    fn note(&self, line: String) {
        self.journal.lock().push(line);
    }

    fn change(&self, key: &str, f: impl FnOnce(&mut Fake)) {
        let mut devices = self.devices.lock();
        if let Some(fake) = devices.iter_mut().find(|f| f.device.key == key) {
            f(fake);
        }
    }

    /// Runs `f` on the device `key`, refused when it is gone or locked.
    fn with<T>(&self, key: &str, f: impl FnOnce(&mut Fake) -> RemoteResult<T>) -> RemoteResult<T> {
        let mut devices = self.devices.lock();
        let fake = devices
            .iter_mut()
            .find(|f| f.device.key == key)
            .ok_or(RemoteError::DeviceGone)?;
        let done = if fake.locked {
            Err(RemoteError::Locked)
        } else {
            f(fake)
        };
        drop(devices);
        done
    }
}

/// Moves the device `key`, if it is there, from one list to the other.
fn move_fake(from: &Mutex<Vec<Fake>>, to: &Mutex<Vec<Fake>>, key: &str) {
    let moved: Vec<Fake> = from
        .lock()
        .extract_if(.., |f| f.device.key == key)
        .collect();
    to.lock().extend(moved);
}

impl Portable for FakeDevices {
    fn devices(&self) -> RemoteResult<Vec<Device>> {
        Ok(self
            .devices
            .lock()
            .iter()
            .map(|f| f.device.clone())
            .collect())
    }

    fn list(&self, device: &str, path: &str) -> RemoteResult<Vec<Object>> {
        self.with(device, |fake| match fake.root.at(path) {
            Some(Node::Folder(items)) => Ok(items
                .iter()
                .map(|(k, v)| fake.shown(Node::object(k, v)))
                .collect()),
            Some(Node::File(_)) => Err(RemoteError::Server("not a folder".into())),
            None => Err(RemoteError::NotFound),
        })
    }

    fn stat(&self, device: &str, path: &str) -> RemoteResult<Object> {
        self.with(device, |fake| {
            let node = fake.root.at(path).ok_or(RemoteError::NotFound)?;
            let name = segments(path).last().copied().unwrap_or_default();
            Ok(fake.shown(Node::object(name, node)))
        })
    }

    fn read(
        &self,
        device: &str,
        path: &str,
        out: &mut dyn Write,
        max: u64,
        sink: &dyn TransferSink,
    ) -> RemoteResult<u64> {
        let bytes = self.with(device, |fake| match fake.root.at(path) {
            Some(Node::File(bytes)) => Ok(bytes.clone()),
            Some(Node::Folder(_)) => Err(RemoteError::Server("not a file".into())),
            None => Err(RemoteError::NotFound),
        })?;
        let n = bytes.len().min(usize::try_from(max).unwrap_or(usize::MAX));
        for chunk in bytes[..n].chunks(4) {
            if sink.cancelled() {
                return Err(RemoteError::Cancelled);
            }
            out.write_all(chunk)?;
            sink.add_bytes(chunk.len() as u64);
        }
        Ok(n as u64)
    }

    fn access(&self, device: &str, path: &str) -> RemoteResult<Access> {
        self.with(device, |fake| {
            Ok(if storage_of(path).is_some() {
                fake.access
            } else {
                Access::default()
            })
        })
    }

    fn create_folder(&self, device: &str, path: &str) -> RemoteResult<()> {
        let (folder, name) = parent_and_name(path).ok_or(RemoteError::ReadOnly)?;
        self.with(device, |fake| {
            if !fake.access.create {
                return Err(RemoteError::ReadOnly);
            }
            holds(name)?;
            let items = fake.root.items_mut(&folder)?;
            if items.contains_key(name) {
                return Err(RemoteError::Exists);
            }
            items.insert(name.to_owned(), Node::Folder(BTreeMap::new()));
            Ok(())
        })?;
        self.note(format!("new folder {path}"));
        Ok(())
    }

    fn write(
        &self,
        device: &str,
        path: &str,
        reader: &mut dyn Read,
        file: NewFile,
        sink: &dyn TransferSink,
    ) -> Result<u64, WriteFailure> {
        self.dates.lock().push((path.to_owned(), file.modified));
        let Some((folder, name)) = parent_and_name(path) else {
            return Err(WriteFailure::before(RemoteError::ReadOnly));
        };
        // The file is announced first, as MTP does: from here on part of it may stay.
        self.with(device, |fake| {
            if !fake.access.create {
                return Err(RemoteError::ReadOnly);
            }
            holds(name)?;
            let items = fake.root.items_mut(&folder)?;
            if items.contains_key(name) {
                return Err(RemoteError::Exists);
            }
            items.insert(name.to_owned(), Node::File(Vec::new()));
            Ok(())
        })
        .map_err(WriteFailure::before)?;
        self.note(format!("write {path}"));
        let mut buf = [0u8; 4];
        loop {
            if sink.cancelled() {
                return Err(WriteFailure::after(RemoteError::Cancelled));
            }
            let n = reader
                .read(&mut buf)
                .map_err(|e| WriteFailure::after(e.into()))?;
            if n == 0 {
                break;
            }
            let tripped = self
                .with(device, |fake| fake.append(path, &buf[..n]))
                .map_err(WriteFailure::after)?;
            match tripped {
                None => sink.add_bytes(n as u64),
                Some(Trip::Unplug) => {
                    self.unplug(device);
                    return Err(WriteFailure::after(RemoteError::DeviceGone));
                }
                Some(Trip::Lock) => {
                    self.set_locked(device, true);
                    return Err(WriteFailure::after(RemoteError::Locked));
                }
                Some(Trip::Short) => break,
            }
        }
        self.with(device, |fake| Ok(fake.root.at(path).map_or(0, Node::size)))
            .map_err(WriteFailure::after)
    }

    fn delete(&self, device: &str, path: &str) -> RemoteResult<()> {
        let (folder, name) = parent_and_name(path).ok_or(RemoteError::ReadOnly)?;
        self.with(device, |fake| {
            if !fake.access.delete {
                return Err(RemoteError::ReadOnly);
            }
            if fake.kept.iter().any(|kept| kept == path) {
                return Err(RemoteError::Denied);
            }
            let items = fake.root.items_mut(&folder)?;
            match items.get(name) {
                None => return Err(RemoteError::NotFound),
                Some(Node::Folder(inside)) if !inside.is_empty() => {
                    return Err(RemoteError::Server("not empty".into()));
                }
                Some(_) => {}
            }
            let freed = items.remove(name).map_or(0, |node| node.size());
            if let Some(free) = &mut fake.access.free {
                *free += freed;
            }
            Ok(())
        })?;
        self.note(format!("delete {path}"));
        Ok(())
    }

    fn rename(&self, device: &str, path: &str, name: &str) -> RemoteResult<()> {
        let (folder, old) = parent_and_name(path).ok_or(RemoteError::ReadOnly)?;
        self.with(device, |fake| {
            if !fake.access.rename {
                return Err(RemoteError::ReadOnly);
            }
            holds(name)?;
            let items = fake.root.items_mut(&folder)?;
            if old != name && items.contains_key(name) {
                return Err(RemoteError::Exists);
            }
            let node = items.remove(old).ok_or(RemoteError::NotFound)?;
            items.insert(name.to_owned(), node);
            Ok(())
        })?;
        self.note(format!("rename {path} -> {name}"));
        Ok(())
    }

    fn move_into(&self, device: &str, path: &str, folder: &str) -> RemoteResult<()> {
        let (from, name) = parent_and_name(path).ok_or(RemoteError::ReadOnly)?;
        self.with(device, |fake| {
            if !fake.access.moves {
                return Err(RemoteError::Unsupported);
            }
            let inside = folder == path || folder.starts_with(&format!("{path}/"));
            if inside {
                return Err(RemoteError::Server("into itself".into()));
            }
            if fake.root.items_mut(folder)?.contains_key(name) {
                return Err(RemoteError::Exists);
            }
            let items = fake.root.items_mut(&from)?;
            let node = items.remove(name).ok_or(RemoteError::NotFound)?;
            fake.root.items_mut(folder)?.insert(name.to_owned(), node);
            Ok(())
        })?;
        self.note(format!("move {path} -> {folder}"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use arke_core::fs::Fs as _;
    use arke_core::remote::RemoteUrl;

    use super::*;
    use crate::hub::{NoProgress, Remotes, RemotesConfig};

    struct NoHttp;

    impl crate::dav::Transport for NoHttp {
        fn send(
            &self,
            _: crate::dav::Request<'_>,
            _: &mut dyn Write,
            _: crate::dav::Progress<'_>,
        ) -> RemoteResult<u16> {
            Err(RemoteError::Server("no http".into()))
        }
    }

    fn phone() -> (Arc<FakeDevices>, Arc<Remotes>) {
        let devices = Arc::new(FakeDevices::default());
        devices.plug(
            "pixel-7-3fa2c1",
            "Pixel 7",
            Node::folder([(
                "Internal shared storage",
                Node::folder([(
                    "DCIM",
                    Node::folder([("IMG_0001.jpg", Node::file(b"jpeg bytes"))]),
                )]),
            )]),
        );
        let remotes = Remotes::new(RemotesConfig {
            known_hosts: None,
            cache_dir: std::env::temp_dir().join(format!("arke-mtp-test-{}", std::process::id())),
            secrets: Arc::new(crate::creds::NoSecrets),
            transport: Arc::new(NoHttp),
            portable: Arc::clone(&devices) as Arc<dyn Portable>,
        });
        (devices, remotes)
    }

    fn url(s: &str) -> RemoteUrl {
        RemoteUrl::from_path(Path::new(s)).unwrap()
    }

    /// Browsing and copying off the phone go through the same calls as any remote location.
    #[test]
    fn a_phone_is_browsed_and_read_like_a_remote_folder() {
        let (_, remotes) = phone();
        assert_eq!(remotes.portable_devices().unwrap()[0].name, "Pixel 7");
        let fs = crate::RoutingFs::new(Arc::new(arke_core::RealFs), Arc::clone(&remotes));
        let root: Vec<String> = fs
            .read_dir(Path::new("mtp://pixel-7-3fa2c1"))
            .unwrap()
            .map(|e| e.unwrap().name.to_string())
            .collect();
        assert_eq!(root, ["Internal shared storage"]);
        let photo = url("mtp://pixel-7-3fa2c1/Internal shared storage/DCIM/IMG_0001.jpg");
        let entry = remotes.stat(&photo).unwrap();
        assert_eq!((entry.size, entry.is_dir_like()), (10, false));
        assert_eq!(remotes.read_head(&photo, 4).unwrap(), b"jpeg");
        let tmp_dir = tempfile::tempdir().unwrap();
        let dest = tmp_dir.path().join("copy.jpg");
        remotes.download_file(&photo, &dest, &NoProgress).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"jpeg bytes");
    }

    /// A listing keeps only names of items in the folder; ones that would be a path, or empty,
    /// are left out.
    #[test]
    fn a_listing_leaves_out_names_that_are_not_names() {
        let devices = Arc::new(FakeDevices::default());
        devices.plug(
            "odd",
            "Odd",
            Node::folder([(
                "Storage",
                Node::folder([
                    ("ok.txt", Node::file(b"x")),
                    ("..", Node::file(b"x")),
                    ("", Node::file(b"x")),
                    ("a/b", Node::file(b"x")),
                    (r"..\..\c", Node::file(b"x")),
                    ("d\0e", Node::file(b"x")),
                ]),
            )]),
        );
        let remotes = Remotes::new(RemotesConfig {
            known_hosts: None,
            cache_dir: std::env::temp_dir().join(format!("arke-mtp-odd-{}", std::process::id())),
            secrets: Arc::new(crate::creds::NoSecrets),
            transport: Arc::new(NoHttp),
            portable: Arc::clone(&devices) as Arc<dyn Portable>,
        });
        let names: Vec<String> = remotes
            .list(&url("mtp://odd/Storage"))
            .unwrap()
            .iter()
            .map(|e| e.name.to_string())
            .collect();
        assert_eq!(names, ["ok.txt"]);
    }

    /// Nothing on the phone changes in this version.
    #[test]
    fn nothing_on_a_phone_is_changed() {
        let (_, remotes) = phone();
        let dcim = url("mtp://pixel-7-3fa2c1/Internal shared storage/DCIM");
        let photo = dcim.join("IMG_0001.jpg");
        assert!(matches!(
            remotes.mkdir(&dcim.join("new")),
            Err(RemoteError::ReadOnly)
        ));
        assert!(matches!(
            remotes.delete(&photo, &NoProgress),
            Err(RemoteError::ReadOnly)
        ));
        assert!(matches!(
            remotes.rename(&photo, &dcim.join("b.jpg")),
            Err(RemoteError::ReadOnly)
        ));
        assert!(matches!(
            remotes.upload_file(
                Path::new("a"),
                &dcim.join("a"),
                &mut std::io::empty(),
                0,
                &NoProgress
            ),
            Err(RemoteError::ReadOnly)
        ));
        assert!(matches!(
            remotes.create_empty(&dcim.join("a")),
            Err(RemoteError::ReadOnly)
        ));
    }

    /// A locked phone and a pulled cable say what happened.
    #[test]
    fn a_locked_or_unplugged_phone_says_so() {
        let (devices, remotes) = phone();
        let root = url("mtp://pixel-7-3fa2c1");
        devices.set_locked("pixel-7-3fa2c1", true);
        assert!(matches!(remotes.list(&root), Err(RemoteError::Locked)));
        devices.set_locked("pixel-7-3fa2c1", false);
        assert!(remotes.list(&root).is_ok());
        devices.unplug("pixel-7-3fa2c1");
        assert!(matches!(remotes.list(&root), Err(RemoteError::DeviceGone)));
        assert!(remotes.portable_devices().unwrap().is_empty());
    }

    fn writable_phone() -> FakeDevices {
        let devices = FakeDevices::default();
        devices.plug(
            "phone",
            "Phone",
            Node::folder([(
                "Storage",
                Node::folder([
                    (
                        "DCIM",
                        Node::folder([("IMG_0001.jpg", Node::file(b"jpeg bytes"))]),
                    ),
                    ("Download", Node::folder([])),
                ]),
            )]),
        );
        devices
    }

    fn write_bytes(
        devices: &FakeDevices,
        path: &str,
        bytes: &[u8],
        modified: Option<SystemTime>,
    ) -> Result<u64, crate::mtp::WriteFailure> {
        let mut reader = bytes;
        devices.write(
            "phone",
            path,
            &mut reader,
            crate::mtp::NewFile {
                len: bytes.len() as u64,
                modified,
            },
            &NoProgress,
        )
    }

    /// The fake device allows everything, counts its free space down, and refuses at the device
    /// top just as a device does.
    #[test]
    fn a_fake_device_says_what_each_storage_allows() {
        let devices = writable_phone();
        assert_eq!(
            devices.access("phone", "/Storage/DCIM").unwrap(),
            crate::mtp::Access::ALL
        );
        assert_eq!(
            devices.access("phone", "/").unwrap(),
            crate::mtp::Access::default()
        );
        devices.set_access(
            "phone",
            crate::mtp::Access {
                free: Some(5),
                ..crate::mtp::Access::ALL
            },
        );
        assert_eq!(devices.free("phone"), Some(5));
        assert_eq!(devices.access("phone", "/Storage").unwrap().free, Some(5));
    }

    /// New folders and files are made on the fake device, and a written file keeps the date it
    /// was given; the journal records what was asked of it.
    #[test]
    fn a_fake_device_makes_folders_and_writes_files_whole() {
        let devices = writable_phone();
        devices.create_folder("phone", "/Storage/Books").unwrap();
        let then = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
        assert_eq!(
            write_bytes(&devices, "/Storage/Books/a.epub", b"an e-book", Some(then)).unwrap(),
            9
        );
        assert_eq!(
            devices.node("phone", "/Storage/Books").unwrap().names(),
            ["a.epub"]
        );
        assert_eq!(
            devices
                .node("phone", "/Storage/Books/a.epub")
                .unwrap()
                .bytes(),
            Some(&b"an e-book"[..])
        );
        assert_eq!(
            devices.written_dates(),
            [("/Storage/Books/a.epub".to_owned(), Some(then))]
        );
        assert_eq!(
            devices.journal(),
            ["new folder /Storage/Books", "write /Storage/Books/a.epub"]
        );
    }

    /// Deleting takes a file or an empty folder, never a non-empty folder, and a taken name is
    /// refused; renames and moves change what is where.
    #[test]
    fn a_fake_device_deletes_renames_and_moves() {
        let devices = writable_phone();
        assert!(matches!(
            devices.delete("phone", "/Storage/DCIM"),
            Err(RemoteError::Server(_))
        ));
        devices.create_folder("phone", "/Storage/Empty").unwrap();
        devices.delete("phone", "/Storage/Empty").unwrap();
        devices
            .rename("phone", "/Storage/DCIM/IMG_0001.jpg", "beach.jpg")
            .unwrap();
        assert_eq!(
            devices.node("phone", "/Storage/DCIM").unwrap().names(),
            ["beach.jpg"]
        );
        devices
            .move_into("phone", "/Storage/DCIM/beach.jpg", "/Storage/Download")
            .unwrap();
        assert!(
            devices
                .node("phone", "/Storage/DCIM")
                .unwrap()
                .names()
                .is_empty()
        );
        assert_eq!(
            devices
                .node("phone", "/Storage/Download/beach.jpg")
                .unwrap()
                .bytes(),
            Some(&b"jpeg bytes"[..])
        );
        assert!(matches!(
            write_bytes(&devices, "/Storage/Download/beach.jpg", b"other", None),
            Err(failure) if matches!(failure.error, RemoteError::Exists) && !failure.begun
        ));
        let journal = devices.journal();
        assert!(journal.iter().any(|line| line == "delete /Storage/Empty"));
        assert!(
            journal
                .iter()
                .any(|line| line == "rename /Storage/DCIM/IMG_0001.jpg -> beach.jpg")
        );
        assert!(
            journal
                .iter()
                .any(|line| line == "move /Storage/DCIM/beach.jpg -> /Storage/Download")
        );
    }

    /// A read-only storage refuses every change before anything is noted.
    #[test]
    fn a_fake_read_only_storage_changes_nothing() {
        let devices = writable_phone();
        devices.set_access("phone", crate::mtp::Access::default());
        assert!(matches!(
            devices.create_folder("phone", "/Storage/New"),
            Err(RemoteError::ReadOnly)
        ));
        assert!(matches!(
            write_bytes(&devices, "/Storage/a.txt", b"a", None),
            Err(failure) if matches!(failure.error, RemoteError::ReadOnly) && !failure.begun
        ));
        assert!(matches!(
            devices.delete("phone", "/Storage/DCIM/IMG_0001.jpg"),
            Err(RemoteError::ReadOnly)
        ));
        assert!(matches!(
            devices.rename("phone", "/Storage/DCIM/IMG_0001.jpg", "b.jpg"),
            Err(RemoteError::ReadOnly)
        ));
        assert!(matches!(
            devices.move_into("phone", "/Storage/DCIM/IMG_0001.jpg", "/Storage/Download"),
            Err(RemoteError::Unsupported)
        ));
        assert!(devices.journal().is_empty());
    }

    /// A device that ends a file short leaves what it took; a pulled cable or a locked screen
    /// says the write was begun, and the part stays until it is unlocked or plugged back in.
    #[test]
    fn a_fake_device_trips_partway_through_a_write() {
        let devices = writable_phone();
        devices.trip("phone", 4, Trip::Short);
        assert_eq!(
            write_bytes(&devices, "/Storage/short.bin", b"0123456789", None).unwrap(),
            4
        );
        assert_eq!(
            devices.node("phone", "/Storage/short.bin").unwrap().bytes(),
            Some(&b"0123"[..])
        );

        devices.trip("phone", 4, Trip::Unplug);
        let result = write_bytes(&devices, "/Storage/gone.bin", b"0123456789", None);
        assert!(
            matches!(&result, Err(failure) if matches!(failure.error, RemoteError::DeviceGone) && failure.begun)
        );
        assert!(devices.devices().unwrap().is_empty());
        devices.replug("phone");
        assert_eq!(
            devices.node("phone", "/Storage/gone.bin").unwrap().bytes(),
            Some(&b"0123"[..])
        );

        devices.trip("phone", 4, Trip::Lock);
        let result = write_bytes(&devices, "/Storage/locked.bin", b"0123456789", None);
        assert!(
            matches!(&result, Err(failure) if matches!(failure.error, RemoteError::Locked) && failure.begun)
        );
        assert!(matches!(
            devices.stat("phone", "/Storage/locked.bin"),
            Err(RemoteError::Locked)
        ));
        devices.set_locked("phone", false);
        assert_eq!(
            devices
                .node("phone", "/Storage/locked.bin")
                .unwrap()
                .bytes(),
            Some(&b"0123"[..])
        );
    }

    /// A device that gives no dates shows none; the fake device can be told to keep a file.
    #[test]
    fn a_fake_device_can_be_undated_and_keep_a_file() {
        let devices = writable_phone();
        devices.set_undated("phone");
        assert_eq!(
            devices
                .stat("phone", "/Storage/DCIM/IMG_0001.jpg")
                .unwrap()
                .modified,
            None
        );
        devices.keep("phone", "/Storage/DCIM/IMG_0001.jpg");
        assert!(matches!(
            devices.delete("phone", "/Storage/DCIM/IMG_0001.jpg"),
            Err(RemoteError::Denied)
        ));
    }
}
