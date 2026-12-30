//! Writing to phones and other portable devices through the remote shell (#737): copies and
//! moves in, out and on the device, against a fake device that behaves as one does. A moved
//! original goes only once its copy is whole, and what a device doesn't allow or has no room for
//! is refused before anything is written.

use super::*;
use crate::remote_shell::RemoteShell;
use crate::shell::OpProgress;
use arke_remote::RemoteError;
use arke_remote::mtp::{Access, Device, NewFile, Object, Portable, WriteFailure};
use arke_remote::testing_mtp::{FakeDevices, Node, Trip};

const PHONE: &str = "phone";
const DCIM: &str = "mtp://phone/Internal/DCIM";
const DOWNLOAD: &str = "mtp://phone/Internal/Download";

/// A phone with a photo in DCIM and an empty Download folder, set up as `devices` says, and the
/// shell over it; files here go in the folder of its own the guard deletes.
fn phone_as(devices: Arc<dyn Portable>) -> (Arc<FakeShell>, RemoteShell, tempfile::TempDir) {
    let dir = tempfile::Builder::new()
        .prefix("arke-app-phone-")
        .tempdir()
        .unwrap();
    let remotes = crate::remote_shell::test_remotes_with(devices, dir.path().join("cache"));
    let local = Arc::new(FakeShell::default());
    let shell = RemoteShell::new(Arc::clone(&local) as Arc<dyn Shell>, remotes);
    (local, shell, dir)
}

fn plugged() -> Arc<FakeDevices> {
    let devices = Arc::new(FakeDevices::default());
    devices.plug(
        PHONE,
        "Phone",
        Node::folder([(
            "Internal",
            Node::folder([
                ("DCIM", Node::folder([("a.jpg", Node::file(b"jpeg bytes"))])),
                ("Download", Node::folder([])),
            ]),
        )]),
    );
    devices
}

fn phone() -> (
    Arc<FakeDevices>,
    Arc<FakeShell>,
    RemoteShell,
    tempfile::TempDir,
) {
    let devices = plugged();
    let (local, shell, dir) = phone_as(Arc::clone(&devices) as Arc<dyn Portable>);
    (devices, local, shell, dir)
}

/// Runs `op` as a job does, after its conflicts were settled.
fn run(shell: &RemoteShell, op: &FileOp) -> Result<OpOutcome, ShellError> {
    shell
        .file_op_tracked(op, None, &Arc::new(OpProgress::default()))
        .0
}

/// A file here, holding `text`.
fn local_file(dir: &tempfile::TempDir, name: &str, text: &str) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn files_and_folders_are_copied_into_a_phone_whole() {
    let (devices, _local, shell, dir) = phone();
    let album = dir.path().join("album");
    std::fs::create_dir(&album).unwrap();
    std::fs::write(album.join("b.jpg"), "photo").unwrap();
    let a = local_file(&dir, "a.txt", "hello");
    let op = FileOp::Copy {
        sources: vec![a, album],
        dest: PathBuf::from(DOWNLOAD),
    };
    let result = run(&shell, &op);
    assert!(matches!(result, Ok(OpOutcome::Done)), "{result:?}");
    let download = devices.node(PHONE, "/Internal/Download").unwrap();
    assert_eq!(download.names(), ["a.txt", "album"]);
    let b = devices
        .node(PHONE, "/Internal/Download/album/b.jpg")
        .unwrap();
    assert_eq!(b.bytes(), Some(&b"photo"[..]));
}

/// The original goes to the Recycle Bin only once its copy on the phone is whole: a copy the
/// phone ends short is removed, and the original stays.
#[test]
fn a_move_into_a_phone_lets_the_original_go_only_once_its_copy_is_whole() {
    let (devices, local, shell, dir) = phone();
    let a = local_file(&dir, "a.txt", "0123456789");
    let op = FileOp::Move {
        sources: vec![a.clone()],
        dest: PathBuf::from(DOWNLOAD),
    };
    devices.trip(PHONE, 6, Trip::Short);
    let result = run(&shell, &op);
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::Incomplete))),
        "{result:?}"
    );
    assert!(local.ops.lock().is_empty(), "the original stays");
    assert!(
        devices.node(PHONE, "/Internal/Download/a.txt").is_none(),
        "the short copy is gone"
    );
    let result = run(&shell, &op);
    assert!(matches!(result, Ok(OpOutcome::Done)), "{result:?}");
    let copy = devices.node(PHONE, "/Internal/Download/a.txt").unwrap();
    assert_eq!(copy.bytes(), Some(&b"0123456789"[..]));
    let recycled = FileOp::Delete {
        paths: vec![a],
        recycle: true,
    };
    assert_eq!(*local.ops.lock(), [recycled]);
}

/// What doesn't fit is refused before the phone is asked to write anything.
#[test]
fn what_does_not_fit_on_a_phone_is_refused_before_anything_is_written() {
    let (devices, _local, shell, dir) = phone();
    devices.set_access(
        PHONE,
        Access {
            free: Some(8),
            ..Access::ALL
        },
    );
    let op = FileOp::Copy {
        sources: vec![local_file(&dir, "a.txt", "0123456789")],
        dest: PathBuf::from(DOWNLOAD),
    };
    let result = run(&shell, &op);
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::NoSpace))),
        "{result:?}"
    );
    assert!(devices.journal().is_empty(), "{:?}", devices.journal());
}

/// Which of copy in, delete, rename, new folder and move out a phone that allows `access`
/// refuses at once, before anything is asked or written.
fn refused(access: Access) -> [bool; 5] {
    let (devices, _local, shell, dir) = phone();
    devices.set_access(PHONE, access);
    let photo = PathBuf::from(DCIM).join("a.jpg");
    let ops = [
        FileOp::Copy {
            sources: vec![local_file(&dir, "a.txt", "x")],
            dest: PathBuf::from(DCIM),
        },
        FileOp::Delete {
            paths: vec![photo.clone()],
            recycle: false,
        },
        FileOp::Rename {
            path: photo.clone(),
            new_name: "b.jpg".into(),
        },
        FileOp::NewFolder {
            parent: PathBuf::from(DCIM),
            name: "new".into(),
        },
        FileOp::Move {
            sources: vec![photo],
            dest: dir.path().to_path_buf(),
        },
    ];
    let refused = ops.map(|op| shell.refuses(&op).is_some());
    assert!(devices.journal().is_empty(), "{:?}", devices.journal());
    refused
}

/// A phone, an iPhone or camera whose photos can only be deleted, and a locked card: each change
/// is refused at once where the device said it doesn't allow it (#737).
#[test]
fn what_a_phone_does_not_allow_is_refused_at_once() {
    assert_eq!(refused(Access::ALL), [false; 5]);
    let photos = Access {
        delete: true,
        ..Access::default()
    };
    assert_eq!(refused(photos), [true, false, true, true, false]);
    assert_eq!(refused(Access::default()), [true; 5]);
}

/// Replacing a file on a phone that gives no dates (a console in MTP mode, #2281): the file there
/// is told by its size, so the copy goes over it and nothing is left beside it, with a device that
/// can rename and with one that can't.
#[test]
fn replacing_a_file_on_a_phone_that_dates_nothing_works() {
    use crate::shell::{Landing, Placed, Seen, SettledOp};
    for renames in [true, false] {
        let devices = plugged();
        devices.set_undated(PHONE);
        devices.set_access(
            PHONE,
            Access {
                rename: renames,
                ..Access::ALL
            },
        );
        let dir = tempfile::Builder::new()
            .prefix("arke-app-phone-")
            .tempdir()
            .unwrap();
        let remotes = crate::remote_shell::test_remotes_with(
            Arc::clone(&devices) as Arc<dyn Portable>,
            dir.path().join("cache"),
        );
        let shell = RemoteShell::new(
            Arc::new(FakeShell::default()) as Arc<dyn Shell>,
            Arc::clone(&remotes),
        );
        // The hub learns what the device allows when it lists a folder.
        let folder = arke_core::remote::RemoteUrl::from_path(std::path::Path::new(DCIM)).unwrap();
        remotes.list(&folder).unwrap();
        let source = local_file(&dir, "a.jpg", "new photo");
        let target = PathBuf::from(DCIM).join("a.jpg");
        let op = FileOp::Copy {
            sources: vec![source.clone()],
            dest: PathBuf::from(DCIM),
        };
        let seen = Seen {
            path: target,
            size: b"jpeg bytes".len() as u64,
            modified: None,
        };
        let agreed = SettledOp {
            items: vec![Placed {
                source,
                folder: PathBuf::from(DCIM),
                landing: Landing::Replaces,
            }],
            replaced: vec![seen],
            ..SettledOp::plain(op)
        };
        let result = shell
            .file_op_settled(&agreed, None, &Arc::new(OpProgress::default()))
            .0;
        assert!(
            matches!(result, Ok(OpOutcome::Done)),
            "{renames}: {result:?}"
        );
        let dcim = devices.node(PHONE, "/Internal/DCIM").unwrap();
        assert_eq!(dcim.names(), ["a.jpg"], "{renames}: nothing beside it");
        let photo = devices.node(PHONE, "/Internal/DCIM/a.jpg").unwrap();
        assert_eq!(photo.bytes(), Some(&b"new photo"[..]), "{renames}");
    }
}

/// A phone whose files come out one byte short.
struct ShortReads(Arc<FakeDevices>);

impl Portable for ShortReads {
    fn devices(&self) -> arke_remote::RemoteResult<Vec<Device>> {
        self.0.devices()
    }
    fn list(&self, device: &str, path: &str) -> arke_remote::RemoteResult<Vec<Object>> {
        self.0.list(device, path)
    }
    fn stat(&self, device: &str, path: &str) -> arke_remote::RemoteResult<Object> {
        self.0.stat(device, path)
    }
    fn read(
        &self,
        device: &str,
        path: &str,
        out: &mut dyn std::io::Write,
        max: u64,
        sink: &dyn arke_remote::TransferSink,
    ) -> arke_remote::RemoteResult<u64> {
        let mut bytes = Vec::new();
        self.0.read(device, path, &mut bytes, max, sink)?;
        bytes.pop();
        out.write_all(&bytes)?;
        Ok(bytes.len() as u64)
    }
    fn access(&self, device: &str, path: &str) -> arke_remote::RemoteResult<Access> {
        self.0.access(device, path)
    }
    fn delete(&self, device: &str, path: &str) -> arke_remote::RemoteResult<()> {
        self.0.delete(device, path)
    }
}

/// Cut on the phone and pasted here: the phone's file goes only once the copy here is whole. One
/// that comes out short is removed, and the phone keeps its file.
#[test]
fn a_move_off_a_phone_lets_the_original_go_only_once_its_copy_is_whole() {
    let devices = plugged();
    let (_local, shell, dir) = phone_as(Arc::new(ShortReads(Arc::clone(&devices))));
    let op = FileOp::Move {
        sources: vec![PathBuf::from(DCIM).join("a.jpg")],
        dest: dir.path().to_path_buf(),
    };
    let result = run(&shell, &op);
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::Incomplete))),
        "{result:?}"
    );
    assert!(!dir.path().join("a.jpg").exists(), "the short copy is gone");
    assert!(devices.node(PHONE, "/Internal/DCIM/a.jpg").is_some());

    let (devices, _local, shell, dir) = phone();
    let op = FileOp::Move {
        sources: vec![PathBuf::from(DCIM).join("a.jpg")],
        dest: dir.path().to_path_buf(),
    };
    let result = run(&shell, &op);
    assert!(matches!(result, Ok(OpOutcome::Done)), "{result:?}");
    assert_eq!(
        std::fs::read(dir.path().join("a.jpg")).unwrap(),
        b"jpeg bytes"
    );
    assert!(devices.node(PHONE, "/Internal/DCIM/a.jpg").is_none());
}

/// Copies and moves between a phone's folders, and renames, new folders and deletes on it.
/// `own`: the phone moves items itself; otherwise that goes by way of the PC, as every copy does.
/// Returns the phone's journal.
fn change_on_phone(own: bool) -> Vec<String> {
    let (devices, _local, shell, _dir) = phone();
    devices.set_access(
        PHONE,
        Access {
            moves: own,
            ..Access::ALL
        },
    );
    let photo = PathBuf::from(DCIM).join("a.jpg");
    let ops = [
        FileOp::Copy {
            sources: vec![photo.clone()],
            dest: PathBuf::from(DOWNLOAD),
        },
        FileOp::NewFolder {
            parent: PathBuf::from("mtp://phone/Internal"),
            name: "Moved".into(),
        },
        FileOp::Move {
            sources: vec![PathBuf::from(DOWNLOAD).join("a.jpg")],
            dest: PathBuf::from("mtp://phone/Internal/Moved"),
        },
        FileOp::Rename {
            path: photo,
            new_name: "beach.jpg".into(),
        },
        FileOp::Delete {
            paths: vec![PathBuf::from(DOWNLOAD)],
            recycle: false,
        },
    ];
    for op in &ops {
        let result = run(&shell, op);
        assert!(matches!(result, Ok(OpOutcome::Done)), "{op:?}: {result:?}");
    }
    let internal = devices.node(PHONE, "/Internal").unwrap();
    assert_eq!(internal.names(), ["DCIM", "Moved"]);
    let dcim = devices.node(PHONE, "/Internal/DCIM").unwrap();
    assert_eq!(dcim.names(), ["beach.jpg"]);
    let moved = devices.node(PHONE, "/Internal/Moved/a.jpg").unwrap();
    assert_eq!(moved.bytes(), Some(&b"jpeg bytes"[..]));
    devices.journal()
}

#[test]
fn moves_on_a_phone_are_its_own_where_it_has_them() {
    let journal = change_on_phone(true);
    assert!(
        journal.contains(&"move /Internal/Download/a.jpg -> /Internal/Moved".to_owned()),
        "{journal:?}"
    );
    let writes: Vec<_> = journal.iter().filter(|l| l.starts_with("write ")).collect();
    assert_eq!(
        writes,
        ["write /Internal/Download/a.jpg"],
        "the copy, by way of the PC"
    );
}

#[test]
fn moves_on_a_phone_without_them_go_by_way_of_the_pc() {
    let journal = change_on_phone(false);
    assert!(
        !journal.iter().any(|l| l.starts_with("move ")),
        "{journal:?}"
    );
    assert!(
        journal.contains(&"write /Internal/Moved/a.jpg".to_owned()),
        "{journal:?}"
    );
    assert!(
        journal.contains(&"delete /Internal/Download/a.jpg".to_owned()),
        "{journal:?}"
    );
}

/// A phone that doesn't say how much room it has, though it may still fill up.
struct UnknownFree(Arc<FakeDevices>);

impl Portable for UnknownFree {
    fn devices(&self) -> arke_remote::RemoteResult<Vec<Device>> {
        self.0.devices()
    }
    fn list(&self, device: &str, path: &str) -> arke_remote::RemoteResult<Vec<Object>> {
        self.0.list(device, path)
    }
    fn stat(&self, device: &str, path: &str) -> arke_remote::RemoteResult<Object> {
        self.0.stat(device, path)
    }
    fn read(
        &self,
        device: &str,
        path: &str,
        out: &mut dyn std::io::Write,
        max: u64,
        sink: &dyn arke_remote::TransferSink,
    ) -> arke_remote::RemoteResult<u64> {
        self.0.read(device, path, out, max, sink)
    }
    fn access(&self, device: &str, path: &str) -> arke_remote::RemoteResult<Access> {
        let mut access = self.0.access(device, path)?;
        access.free = None;
        Ok(access)
    }
    fn create_folder(&self, device: &str, path: &str) -> arke_remote::RemoteResult<()> {
        self.0.create_folder(device, path)
    }
    fn write(
        &self,
        device: &str,
        path: &str,
        reader: &mut dyn std::io::Read,
        file: NewFile,
        sink: &dyn arke_remote::TransferSink,
    ) -> Result<u64, WriteFailure> {
        self.0.write(device, path, reader, file, sink)
    }
    fn delete(&self, device: &str, path: &str) -> arke_remote::RemoteResult<()> {
        self.0.delete(device, path)
    }
    fn rename(&self, device: &str, path: &str, name: &str) -> arke_remote::RemoteResult<()> {
        self.0.rename(device, path, name)
    }
    fn move_into(&self, device: &str, path: &str, folder: &str) -> arke_remote::RemoteResult<()> {
        self.0.move_into(device, path, folder)
    }
}

/// A device that doesn't say how much room it has is tried; one that fills up partway still says
/// so, and what got there goes again.
#[test]
fn unknown_free_space_is_tried_and_a_full_device_says_so() {
    let devices = plugged();
    devices.set_access(
        PHONE,
        Access {
            free: Some(5),
            ..Access::ALL
        },
    );
    let (_local, shell, dir) = phone_as(Arc::new(UnknownFree(Arc::clone(&devices))));
    let op = FileOp::Copy {
        sources: vec![local_file(&dir, "a.txt", "0123456789")],
        dest: PathBuf::from(DOWNLOAD),
    };
    let result = run(&shell, &op);
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::NoSpace))),
        "{result:?}"
    );
    assert!(devices.node(PHONE, "/Internal/Download/a.txt").is_none());
    assert_eq!(devices.free(PHONE), Some(5), "the part goes again");
}

/// A device's storages, and the device itself, are not items to delete, rename or move; copying
/// and making folders in a storage still works.
#[test]
fn storage_roots_are_not_items_to_change() {
    let (devices, _local, shell, dir) = phone();
    let storage = PathBuf::from("mtp://phone/Internal");
    let photo = PathBuf::from(DCIM).join("a.jpg");
    assert!(
        shell
            .refuses(&FileOp::Delete {
                paths: vec![storage.clone()],
                recycle: false,
            })
            .is_some()
    );
    assert!(
        shell
            .refuses(&FileOp::Rename {
                path: storage.clone(),
                new_name: "Other".into(),
            })
            .is_some()
    );
    assert!(
        shell
            .refuses(&FileOp::Move {
                sources: vec![storage.clone()],
                dest: dir.path().to_path_buf(),
            })
            .is_some()
    );
    assert!(
        shell
            .refuses(&FileOp::Delete {
                paths: vec![PathBuf::from("mtp://phone")],
                recycle: false,
            })
            .is_some()
    );
    assert!(
        shell
            .refuses(&FileOp::Copy {
                sources: vec![photo],
                dest: storage.clone(),
            })
            .is_none()
    );
    assert!(
        shell
            .refuses(&FileOp::NewFolder {
                parent: storage,
                name: "new".into(),
            })
            .is_none()
    );
    assert!(devices.journal().is_empty(), "{:?}", devices.journal());
}

/// Replacing a file on a device that cannot delete is refused before anything is written or
/// deleted, and the old file stays as it was.
#[test]
fn replacing_on_a_device_that_cannot_delete_is_refused() {
    use crate::shell::{Landing, Placed, Seen, SettledOp};
    let devices = plugged();
    devices.set_undated(PHONE);
    devices.set_access(
        PHONE,
        Access {
            delete: false,
            ..Access::ALL
        },
    );
    let dir = tempfile::Builder::new()
        .prefix("arke-app-phone-")
        .tempdir()
        .unwrap();
    let remotes = crate::remote_shell::test_remotes_with(
        Arc::clone(&devices) as Arc<dyn Portable>,
        dir.path().join("cache"),
    );
    let shell = RemoteShell::new(
        Arc::new(FakeShell::default()) as Arc<dyn Shell>,
        Arc::clone(&remotes),
    );
    let folder = arke_core::remote::RemoteUrl::from_path(Path::new(DCIM)).unwrap();
    remotes.list(&folder).unwrap();
    let source = local_file(&dir, "a.jpg", "new photo");
    let target = PathBuf::from(DCIM).join("a.jpg");
    let op = FileOp::Copy {
        sources: vec![source.clone()],
        dest: PathBuf::from(DCIM),
    };
    let seen = Seen {
        path: target,
        size: b"jpeg bytes".len() as u64,
        modified: None,
    };
    let agreed = SettledOp {
        items: vec![Placed {
            source,
            folder: PathBuf::from(DCIM),
            landing: Landing::Replaces,
        }],
        replaced: vec![seen],
        ..SettledOp::plain(op)
    };
    let result = shell
        .file_op_settled(&agreed, None, &Arc::new(OpProgress::default()))
        .0;
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::ReadOnly))),
        "{result:?}"
    );
    let photo = devices.node(PHONE, "/Internal/DCIM/a.jpg").unwrap();
    assert_eq!(photo.bytes(), Some(&b"jpeg bytes"[..]));
    assert_eq!(
        devices.node(PHONE, "/Internal/DCIM").unwrap().names(),
        ["a.jpg"]
    );
    assert!(devices.journal().is_empty(), "{:?}", devices.journal());
}

/// Moving over a file on a device that cannot rename deletes the old file first and moves the
/// original into its place; one that cannot delete refuses before anything moves.
#[test]
fn replacing_by_a_move_on_a_device_without_rename_or_delete() {
    use crate::shell::{Landing, Placed, Seen, SettledOp};
    for delete in [true, false] {
        let devices = plugged();
        devices.set_access(
            PHONE,
            Access {
                rename: false,
                delete,
                ..Access::ALL
            },
        );
        let mut reader = &b"old photo"[..];
        devices
            .write(
                PHONE,
                "/Internal/Download/a.jpg",
                &mut reader,
                NewFile {
                    len: 9,
                    modified: None,
                },
                &arke_remote::NoProgress,
            )
            .unwrap();
        let before = devices.journal().len();
        let dir = tempfile::Builder::new()
            .prefix("arke-app-phone-")
            .tempdir()
            .unwrap();
        let remotes = crate::remote_shell::test_remotes_with(
            Arc::clone(&devices) as Arc<dyn Portable>,
            dir.path().join("cache"),
        );
        let shell = RemoteShell::new(
            Arc::new(FakeShell::default()) as Arc<dyn Shell>,
            Arc::clone(&remotes),
        );
        let source = PathBuf::from(DCIM).join("a.jpg");
        let target = PathBuf::from(DOWNLOAD).join("a.jpg");
        let found = remotes
            .stat(&arke_core::remote::RemoteUrl::from_path(&target).unwrap())
            .unwrap();
        let seen = Seen {
            path: target,
            size: found.size,
            modified: found.modified,
        };
        let op = FileOp::Move {
            sources: vec![source.clone()],
            dest: PathBuf::from(DOWNLOAD),
        };
        let agreed = SettledOp {
            items: vec![Placed {
                source,
                folder: PathBuf::from(DOWNLOAD),
                landing: Landing::Replaces,
            }],
            replaced: vec![seen],
            ..SettledOp::plain(op)
        };
        let result = shell
            .file_op_settled(&agreed, None, &Arc::new(OpProgress::default()))
            .0;
        if delete {
            assert!(matches!(result, Ok(OpOutcome::Done)), "{result:?}");
            let moved = devices.node(PHONE, "/Internal/Download/a.jpg").unwrap();
            assert_eq!(moved.bytes(), Some(&b"jpeg bytes"[..]));
            assert!(devices.node(PHONE, "/Internal/DCIM/a.jpg").is_none());
            assert!(
                devices
                    .journal()
                    .iter()
                    .any(|line| line == "delete /Internal/Download/a.jpg"),
                "{:?}",
                devices.journal()
            );
        } else {
            assert!(
                matches!(result, Err(ShellError::Remote(RemoteError::ReadOnly))),
                "{result:?}"
            );
            let old = devices.node(PHONE, "/Internal/Download/a.jpg").unwrap();
            assert_eq!(old.bytes(), Some(&b"old photo"[..]));
            assert!(devices.node(PHONE, "/Internal/DCIM/a.jpg").is_some());
            assert_eq!(devices.journal().len(), before, "{:?}", devices.journal());
        }
    }
}

/// A folder copied from another device counts every file in it against the destination's free
/// space before anything is staged or written.
#[test]
fn a_folder_from_another_device_counts_against_free_space() {
    let devices = Arc::new(FakeDevices::default());
    devices.plug(
        "source",
        "Source",
        Node::folder([(
            "Internal",
            Node::folder([("DCIM", Node::folder([("big.bin", Node::file(&[b'x'; 10]))]))]),
        )]),
    );
    devices.plug(
        "dest",
        "Dest",
        Node::folder([("Internal", Node::folder([("Download", Node::folder([]))]))]),
    );
    devices.set_access(
        "dest",
        Access {
            free: Some(5),
            ..Access::ALL
        },
    );
    let dir = tempfile::Builder::new()
        .prefix("arke-app-phone-")
        .tempdir()
        .unwrap();
    let remotes = crate::remote_shell::test_remotes_with(
        Arc::clone(&devices) as Arc<dyn Portable>,
        dir.path().join("cache"),
    );
    let shell = RemoteShell::new(Arc::new(FakeShell::default()) as Arc<dyn Shell>, remotes);
    let op = FileOp::Copy {
        sources: vec![PathBuf::from("mtp://source/Internal/DCIM")],
        dest: PathBuf::from("mtp://dest/Internal/Download"),
    };
    let result = run(&shell, &op);
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::NoSpace))),
        "{result:?}"
    );
    assert!(devices.journal().is_empty(), "{:?}", devices.journal());
}

/// A folder in an archive counts every file in it against the destination phone's free space
/// before anything is staged or written.
#[test]
fn a_folder_from_an_archive_counts_against_free_space() {
    use arke_core::archive_service::{ArchiveConfig, Archives};
    use std::io::Write as _;
    let devices = plugged();
    devices.set_access(
        PHONE,
        Access {
            free: Some(5),
            ..Access::ALL
        },
    );
    let dir = tempfile::Builder::new()
        .prefix("arke-app-phone-")
        .tempdir()
        .unwrap();
    let remotes = crate::remote_shell::test_remotes_with(
        Arc::clone(&devices) as Arc<dyn Portable>,
        dir.path().join("cache"),
    );
    let zip_path = dir.path().join("pack.zip");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
    zip.start_file("big.bin", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(&[b'x'; 10]).unwrap();
    zip.finish().unwrap();
    let archives = Archives::new(ArchiveConfig {
        cache_dir: dir.path().join("archive-cache"),
        decode_legacy: Box::new(|bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned()),
        local_time: Box::new(|_| None),
        keep_for: Duration::from_secs(600),
    });
    let shell = RemoteShell::new(Arc::new(FakeShell::default()) as Arc<dyn Shell>, remotes)
        .with_archives(archives);
    let root = arke_core::archive_path::ArchivePath::new(&zip_path, "")
        .unwrap()
        .to_path();
    let op = FileOp::Copy {
        sources: vec![root],
        dest: PathBuf::from(DOWNLOAD),
    };
    let result = run(&shell, &op);
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::NoSpace))),
        "{result:?}"
    );
    assert!(devices.journal().is_empty(), "{:?}", devices.journal());
}

/// Moving a phone file into a zip checks the copy out of the phone first: one that comes out
/// short leaves the phone's file and the zip as they were.
#[test]
fn a_short_move_into_a_zip_keeps_the_phone_file_and_leaves_the_zip_unchanged() {
    use arke_core::archive_service::{ArchiveConfig, Archives};
    let devices = plugged();
    let dir = tempfile::Builder::new()
        .prefix("arke-app-phone-")
        .tempdir()
        .unwrap();
    let remotes = crate::remote_shell::test_remotes_with(
        Arc::new(ShortReads(Arc::clone(&devices))),
        dir.path().join("cache"),
    );
    let zip_path = dir.path().join("pack.zip");
    let zip = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
    zip.finish().unwrap();
    let archives = Archives::new(ArchiveConfig {
        cache_dir: dir.path().join("archive-cache"),
        decode_legacy: Box::new(|bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned()),
        local_time: Box::new(|_| None),
        keep_for: Duration::from_secs(600),
    });
    let shell = RemoteShell::new(Arc::new(FakeShell::default()) as Arc<dyn Shell>, remotes)
        .with_archives(archives);
    let root = arke_core::archive_path::ArchivePath::new(&zip_path, "")
        .unwrap()
        .to_path();
    let op = FileOp::Move {
        sources: vec![PathBuf::from(DCIM).join("a.jpg")],
        dest: root,
    };
    let result = run(&shell, &op);
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::Incomplete))),
        "{result:?}"
    );
    assert!(devices.node(PHONE, "/Internal/DCIM/a.jpg").is_some());
}

/// Moving a short read from a phone onto an existing local file removes the short copy and
/// keeps the old file as it was.
#[test]
fn a_short_move_onto_an_existing_local_file_keeps_it() {
    use crate::shell::{Landing, Placed, Seen, SettledOp};
    let devices = plugged();
    let dir = tempfile::Builder::new()
        .prefix("arke-app-phone-")
        .tempdir()
        .unwrap();
    let old = dir.path().join("a.jpg");
    std::fs::write(&old, b"old photo").unwrap();
    let seen = Seen {
        path: old.clone(),
        size: 9,
        modified: std::fs::metadata(&old).unwrap().modified().ok(),
    };
    let remotes = crate::remote_shell::test_remotes_with(
        Arc::new(ShortReads(Arc::clone(&devices))),
        dir.path().join("cache"),
    );
    let shell = RemoteShell::new(Arc::new(FakeShell::default()) as Arc<dyn Shell>, remotes);
    let source = PathBuf::from(DCIM).join("a.jpg");
    let op = FileOp::Move {
        sources: vec![source.clone()],
        dest: dir.path().to_path_buf(),
    };
    let agreed = SettledOp {
        items: vec![Placed {
            source,
            folder: dir.path().to_path_buf(),
            landing: Landing::Replaces,
        }],
        replaced: vec![seen],
        ..SettledOp::plain(op)
    };
    let result = shell
        .file_op_settled(&agreed, None, &Arc::new(OpProgress::default()))
        .0;
    assert!(
        matches!(result, Err(ShellError::Remote(RemoteError::Incomplete))),
        "{result:?}"
    );
    assert_eq!(std::fs::read(&old).unwrap(), b"old photo");
    assert!(devices.node(PHONE, "/Internal/DCIM/a.jpg").is_some());
}

/// A selection with one item on a storage that won't let it go is refused whole, before anything
/// is asked or written.
#[test]
fn a_mixed_selection_with_a_read_only_part_is_refused_whole() {
    let (devices, _local, shell, dir) = phone();
    devices.set_access(
        PHONE,
        Access {
            delete: false,
            ..Access::ALL
        },
    );
    let local = local_file(&dir, "local.txt", "x");
    let op = FileOp::Move {
        sources: vec![PathBuf::from(DCIM).join("a.jpg"), local.clone()],
        dest: dir.path().to_path_buf(),
    };
    assert!(shell.refuses(&op).is_some());
    assert!(devices.node(PHONE, "/Internal/DCIM/a.jpg").is_some());
    assert!(local.exists());
    assert!(devices.journal().is_empty(), "{:?}", devices.journal());
}
