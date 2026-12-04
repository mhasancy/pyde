//! The files opened recently, for File > Recent Files.

use std::path::{Path, PathBuf};

use gpui_kit::*;

use crate::{appearance, menus};

/// How many recent files the menu lists.
pub const MAX_RECENTS: usize = 10;

/// The recent files, newest first.
pub struct Recents(pub Vec<PathBuf>);

impl Global for Recents {}

/// Reads the list from disk, unless the app runs without saving (tests).
pub fn install(cx: &mut App) {
    let list = if appearance::persist(cx) {
        pyde_core::session::load_recents()
    } else {
        Vec::new()
    };
    cx.set_global(Recents(list));
}

/// The recent files, newest first.
pub fn list(cx: &App) -> &[PathBuf] {
    cx.try_global::<Recents>()
        .map(|recents| recents.0.as_slice())
        .unwrap_or_default()
}

/// The list with `path` moved to the front.
pub fn with_added(list: &[PathBuf], path: &Path) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = list.iter().filter(|p| *p != path).cloned().collect();
    list.insert(0, path.to_path_buf());
    list.truncate(MAX_RECENTS);
    list
}

/// Puts a file at the top of the list, saves it, and updates the menu.
pub fn add(path: &Path, cx: &mut App) {
    let list = with_added(list(cx), path);
    store(list, cx);
}

/// Takes a file off the list, as when it is no longer on disk.
pub fn remove(path: &Path, cx: &mut App) {
    let list = list(cx).iter().filter(|p| *p != path).cloned().collect();
    store(list, cx);
}

/// Empties the list.
pub fn clear(cx: &mut App) {
    store(Vec::new(), cx);
}

fn store(list: Vec<PathBuf>, cx: &mut App) {
    if appearance::persist(cx)
        && let Err(error) = pyde_core::session::save_recents(&list)
    {
        eprintln!("PyDE could not save the recent files: {error}");
    }
    cx.set_global(Recents(list));
    menus::install(cx);
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn the_newest_comes_first_and_none_twice() {
        let a = PathBuf::from("a.py");
        let b = PathBuf::from("b.py");
        let list = with_added(&[a.clone(), b.clone()], &b);
        assert_eq!(list, [b.clone(), a.clone()]);
    }

    #[test]
    fn the_list_stays_short() {
        let many: Vec<PathBuf> = (0..20).map(|n| PathBuf::from(format!("{n}.py"))).collect();
        let list = with_added(&many, Path::new("new.py"));
        assert_eq!(list.len(), MAX_RECENTS);
        assert_eq!(list[0], PathBuf::from("new.py"));
    }
}
