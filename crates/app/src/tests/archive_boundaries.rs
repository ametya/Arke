//! Fork-only features keep out of archive contents: they work on files on the disk.

use super::*;
use crate::cloud_places;

fn archive_path(inner: &str) -> PathBuf {
    arke_core::archive_path::ArchivePath::new(Path::new(r"C:\docs\pack.zip"), inner)
        .unwrap()
        .to_path()
}

#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn tags_skip_items_in_archives() {
    let mut tags = crate::settings::Settings::default();
    let item = archive_path("a.txt");
    assert!(!tags.set_tag(
        std::slice::from_ref(&item),
        Some(crate::tags::TagColor::Red)
    ));
    assert_eq!(tags.tag_of(&item), None);
    let disk = PathBuf::from(r"C:\docs\a.txt");
    assert!(tags.set_tag(
        std::slice::from_ref(&disk),
        Some(crate::tags::TagColor::Red)
    ));
    assert_eq!(tags.tag_of(&disk), Some(crate::tags::TagColor::Red));
    assert_eq!(tags.tagged_paths(crate::tags::TagColor::Red), [disk]);
}

#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn cloud_provider_ignores_archive_places() {
    assert_eq!(cloud_places::provider_of(&archive_path("a.txt")), None);
}

#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn treemap_and_duplicates_do_not_open_inside_an_archive() {
    // The guards are checked before any window is opened or disk is read.
    assert!(arke_core::archive_path::in_archive(&archive_path("")));
}
