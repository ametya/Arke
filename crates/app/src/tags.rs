//! Color tags: a file or folder marked with one of seven colors, kept by path in the settings
//! file so a tag follows an item across folders and sessions. The list shows a dot of the color
//! after the name; the "Smart folders" rows open the tagged items together.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use arke_core::path::key;
use gpui::{IntoElement, Rgba, Styled, div};
use rust_i18n::t;
use serde::{Deserialize, Serialize};

use crate::theme;

/// A tag's color, in the order the menu lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TagColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Gray,
}

impl TagColor {
    pub(crate) const ALL: [Self; 7] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Purple,
        Self::Gray,
    ];

    /// Its key in the settings file and in `tag.*`.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Purple => "purple",
            Self::Gray => "gray",
        }
    }

    /// Its name as the menu and the sidebar say it.
    pub(crate) fn label(self) -> String {
        let key = format!("tag.{}", self.key());
        t!(key.as_str()).into_owned()
    }

    /// The dot's color.
    pub(crate) fn color(self) -> Rgba {
        match self {
            Self::Red => theme::tag_red(),
            Self::Orange => theme::tag_orange(),
            Self::Yellow => theme::tag_yellow(),
            Self::Green => theme::tag_green(),
            Self::Blue => theme::tag_blue(),
            Self::Purple => theme::tag_purple(),
            Self::Gray => theme::tag_gray(),
        }
    }
}

/// One tagged path, as settings stores it: the path in its own spelling, and its color.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TaggedPath {
    pub(crate) path: PathBuf,
    pub(crate) color: TagColor,
}

/// Tags by [`key`] of their path, so the case Windows ignores doesn't split one item into two.
pub(crate) type Tags = BTreeMap<String, TaggedPath>;

impl crate::settings::Settings {
    /// The tag of `path`, if it has one.
    pub(crate) fn tag_of(&self, path: &Path) -> Option<TagColor> {
        if arke_core::archive_path::in_archive(path) {
            return None;
        }
        // Most folders have no tags. Avoid allocating and lowercasing every row's full path just
        // to miss in an empty map while the virtual list is rendered.
        if self.tags.is_empty() {
            return None;
        }
        self.tags.get(&key(path)).map(|tag| tag.color)
    }

    /// Tags `paths`, or takes their tags away with `None`. Returns whether anything changed.
    pub(crate) fn set_tag(&mut self, paths: &[PathBuf], tag: Option<TagColor>) -> bool {
        let mut changed = false;
        for path in paths {
            if arke_core::archive_path::in_archive(path) {
                continue;
            }
            let k = key(path);
            match tag {
                Some(color) => {
                    let entry = TaggedPath {
                        path: path.clone(),
                        color,
                    };
                    if self.tags.get(&k) != Some(&entry) {
                        self.tags.insert(k, entry);
                        changed = true;
                    }
                }
                None => changed |= self.tags.remove(&k).is_some(),
            }
        }
        changed
    }

    /// The tags of `from` and everything below it follow a rename or move to `to`.
    pub(crate) fn rekey_tags(&mut self, from: &Path, to: &Path) {
        let moved: Vec<(String, TaggedPath)> = self
            .tags
            .iter()
            .filter_map(|(key, tag)| {
                let relative = tag.path.strip_prefix(from).ok()?;
                let path = to.join(relative);
                Some((
                    key.clone(),
                    TaggedPath {
                        path,
                        color: tag.color,
                    },
                ))
            })
            .collect();
        for (old, tag) in moved {
            self.tags.remove(&old);
            self.tags.insert(key(&tag.path), tag);
        }
    }

    /// Every tagged path in `color`, in name order.
    pub(crate) fn tagged_paths(&self, color: TagColor) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = self
            .tags
            .values()
            .filter(|tag| tag.color == color)
            .filter(|tag| !arke_core::archive_path::in_archive(&tag.path))
            .map(|tag| tag.path.clone())
            .collect();
        paths.sort_by_cached_key(|path| path.to_string_lossy().to_lowercase());
        paths
    }

    /// How many items have `color`.
    pub(crate) fn tag_count(&self, color: TagColor) -> usize {
        self.tags.values().filter(|tag| tag.color == color).count()
    }

    /// The colors that have at least one item, in menu order.
    pub(crate) fn tags_in_use(&self) -> Vec<TagColor> {
        TagColor::ALL
            .into_iter()
            .filter(|color| self.tag_count(*color) > 0)
            .collect()
    }
}

/// A small dot of `color`, for a row or a menu swatch.
pub(crate) fn dot(color: TagColor, size: gpui::Pixels) -> impl IntoElement {
    div()
        .flex_none()
        .size(size)
        .rounded(theme::R_FULL)
        .bg(color.color())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn tags_follow_a_path_whatever_its_case() {
        let mut settings = Settings::default();
        let path = PathBuf::from(r"C:\Work\Report.PDF");
        assert!(settings.tag_of(&path).is_none());
        assert!(settings.set_tag(std::slice::from_ref(&path), Some(TagColor::Red)));
        assert_eq!(settings.tag_of(&path), Some(TagColor::Red));
        assert_eq!(
            settings.tag_of(Path::new(r"c:\work\report.pdf")),
            Some(TagColor::Red),
            "Windows paths compare without case"
        );
        assert!(
            !settings.set_tag(std::slice::from_ref(&path), Some(TagColor::Red)),
            "no change"
        );
        assert!(settings.set_tag(&[path], None));
        assert!(settings.tags.is_empty());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn tags_follow_a_rename_or_move() {
        let mut settings = Settings::default();
        let file = PathBuf::from(r"C:\Work\a.txt");
        settings.set_tag(std::slice::from_ref(&file), Some(TagColor::Green));
        settings.rekey_tags(Path::new(r"C:\Work"), Path::new(r"D:\Archive"));
        assert_eq!(settings.tag_of(&file), None);
        assert_eq!(
            settings.tag_of(Path::new(r"D:\Archive\a.txt")),
            Some(TagColor::Green)
        );
    }

    #[test]
    fn colors_are_listed_in_menu_order_only_when_used() {
        let mut settings = Settings::default();
        let paths = [PathBuf::from(r"C:\a"), PathBuf::from(r"C:\b")];
        settings.set_tag(&paths[..1], Some(TagColor::Blue));
        settings.set_tag(&paths[1..], Some(TagColor::Red));
        assert_eq!(settings.tags_in_use(), [TagColor::Red, TagColor::Blue]);
        assert_eq!(settings.tag_count(TagColor::Red), 1);
        assert_eq!(
            settings.tagged_paths(TagColor::Blue),
            [PathBuf::from(r"C:\a")]
        );
    }
}
