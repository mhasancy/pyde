//! The File menu: new, open, save, close and print.

use std::path::{Path, PathBuf};

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use pyde_core::files;

use super::{Choice, Workspace};
use crate::actions::*;
use crate::document::{file_name, same_file};
use crate::recents;

impl Workspace {
    pub(super) fn file_actions(&self, root: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        root.on_action(cx.listener(|this, _: &NewFile, window, cx| this.new_file(window, cx)))
            .on_drop(cx.listener(|this, files: &ExternalPaths, window, cx| {
                if !window.has_active_dialog(cx) {
                    this.open_paths(files.paths().to_vec(), window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &NewTab, window, cx| this.new_file(window, cx)))
            .on_action(cx.listener(|this, action: &NewFromExample, window, cx| {
                this.new_from_example(&action.file_name, window, cx)
            }))
            .on_action(cx.listener(|this, _: &NextFile, window, cx| {
                this.activate((this.active + 1) % this.docs.len(), window, cx);
            }))
            .on_action(cx.listener(|this, _: &PreviousFile, window, cx| {
                let previous = this.active.checked_sub(1).unwrap_or(this.docs.len() - 1);
                this.activate(previous, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Open, window, cx| this.open(window, cx)))
            .on_action(cx.listener(|this, action: &OpenRecent, window, cx| {
                this.open_recent(PathBuf::from(action.path.as_ref()), window, cx)
            }))
            .on_action(|_: &ClearRecentFiles, _, cx| recents::clear(cx))
            .on_action(cx.listener(|this, _: &CloseFile, window, cx| {
                let id = this.active().id;
                this.close_document(id, window, cx);
            }))
            .on_action(
                cx.listener(|this, _: &CloseAllFiles, window, cx| this.close_all(window, cx)),
            )
            .on_action(cx.listener(|this, _: &Save, window, cx| {
                let id = this.active().id;
                this.save_document(id, false, window, cx).detach();
            }))
            .on_action(cx.listener(|this, _: &SaveAs, window, cx| {
                let id = this.active().id;
                this.save_document(id, true, window, cx).detach();
            }))
            .on_action(cx.listener(|this, _: &SaveCopy, window, cx| this.save_copy(window, cx)))
            .on_action(cx.listener(|this, _: &SaveAll, window, cx| {
                let ids = this.unsaved_ids();
                this.save_documents(ids, window, cx).detach();
            }))
            .on_action(cx.listener(|this, _: &MoveRename, window, cx| this.move_rename(window, cx)))
            .on_action(cx.listener(|this, _: &Print, window, cx| this.print(window, cx)))
    }

    fn new_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.add_untitled(window, cx);
        self.activate_id(id, window, cx);
    }

    /// Opens an example in a new tab that is not saved yet, so the learner
    /// can change it freely and save it where they like. A new, empty file
    /// on show gives its place to it.
    pub fn new_from_example(
        &mut self,
        file_name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(example) = pyde_core::examples::find(file_name) else {
            return;
        };
        let blank = self.active().is_blank(cx).then(|| self.active().id);
        let id = self.push_document(
            example.source,
            None,
            example.file_name.to_string(),
            String::new(),
            window,
            cx,
        );
        if let Some(blank) = blank.and_then(|blank| self.index_of(blank)) {
            self.docs.remove(blank);
            self.active = self.active.min(self.docs.len() - 1);
        }
        self.activate_id(id, window, cx);
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Open".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| this.open_paths(paths, window, cx))
                .ok();
        })
        .detach();
    }

    /// Opens files, such as those named on the command line.
    pub fn open_paths(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        for path in paths {
            self.open_path(path, window, cx);
        }
    }

    /// Opens a file in a new tab, or shows it when it is open already. A new,
    /// empty file on show gives its place to the opened one.
    pub fn open_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        // A program runs in its own folder, where a relative path would point
        // somewhere else.
        let path = std::path::absolute(&path).unwrap_or(path);
        if let Some(index) = self.docs.iter().position(|doc| doc.is_at(&path)) {
            self.activate(index, window, cx);
            recents::add(&path, cx);
            return;
        }
        let text = match files::read_text(&path) {
            Ok(text) => text,
            Err(error) => {
                let message = format!("PyDE could not open {}. {error}", file_name(&path));
                window.push_notification(Notification::error(message), cx);
                return;
            }
        };
        let blank = self.active().is_blank(cx).then(|| self.active().id);
        let name = file_name(&path);
        let id = self.push_document(&text, Some(path.clone()), name, text.clone(), window, cx);
        if let Some(blank) = blank.and_then(|blank| self.index_of(blank)) {
            self.docs.remove(blank);
            self.active = self.active.min(self.docs.len() - 1);
        }
        self.activate_id(id, window, cx);
        recents::add(&path, cx);
    }

    fn open_recent(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if !path.is_file() {
            let message = format!(
                "PyDE could not find {}. It may have been moved or deleted.",
                file_name(&path)
            );
            window.push_notification(Notification::error(message), cx);
            recents::remove(&path, cx);
            return;
        }
        self.open_path(path, window, cx);
    }

    /// Closes a file, asking first when it has unsaved changes. The last file
    /// gives way to a new, empty one, so the editor is never missing.
    pub fn close_document(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let unsaved = self
            .doc(id)
            .filter(|doc| doc.dirty)
            .map(|doc| vec![doc.id])
            .unwrap_or_default();
        let answer = self.ask_about_unsaved(unsaved, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            if answer.await == Choice::Cancelled {
                return;
            }
            this.update_in(cx, |this, window, cx| this.remove_document(id, window, cx))
                .ok();
        })
        .detach();
    }

    fn close_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let unsaved = self.unsaved_ids();
        let answer = self.ask_about_unsaved(unsaved, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            if answer.await == Choice::Cancelled {
                return;
            }
            this.update_in(cx, |this, window, cx| {
                let old = std::mem::take(&mut this.docs);
                let id = this.add_untitled(window, cx);
                this.active = 0;
                drop(old);
                this.activate_id(id, window, cx);
            })
            .ok();
        })
        .detach();
    }

    fn remove_document(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        self.docs.remove(index);
        if self.docs.is_empty() {
            self.add_untitled(window, cx);
        }
        // The tab to the right takes the closed tab's place, or the one to
        // the left when it was the last.
        if index < self.active {
            self.active -= 1;
        }
        self.active = self.active.min(self.docs.len() - 1);
        let active = self.active;
        self.activate(active, window, cx);
    }

    /// Saves a file, asking where when it is new or when `choose` is set (Save
    /// As). Resolves to whether it was saved.
    pub(super) fn save_document(
        &mut self,
        id: u64,
        choose: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        let Some(doc) = self.doc(id) else {
            return Task::ready(false);
        };
        let known = doc.path.clone().filter(|_| !choose);
        let folder = doc
            .path
            .as_deref()
            .map(files::parent_of)
            .unwrap_or_else(files::default_folder);
        let suggested = doc.name.clone();
        cx.spawn_in(window, async move |this, cx| {
            let path = match known {
                Some(path) => path,
                None => {
                    let Ok(chosen) = this.update(cx, |_, cx| {
                        cx.prompt_for_new_path(&folder, Some(&suggested))
                    }) else {
                        return false;
                    };
                    let Ok(Ok(Some(chosen))) = chosen.await else {
                        return false;
                    };
                    match with_ending_confirmed(chosen, cx).await {
                        Some(path) => path,
                        None => return false,
                    }
                }
            };
            this.update_in(cx, |this, window, cx| {
                this.write_document(id, path, window, cx)
            })
            .unwrap_or(false)
        })
    }

    /// Saves several files one after another, showing each as it is saved so
    /// the learner knows which file a save dialog is for. Stops at the first
    /// one that is not saved.
    pub(super) fn save_documents(
        &mut self,
        ids: Vec<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        cx.spawn_in(window, async move |this, cx| {
            for id in ids {
                let saving = this.update_in(cx, |this, window, cx| {
                    this.activate_id(id, window, cx);
                    this.save_document(id, false, window, cx)
                });
                let Ok(task) = saving else {
                    return false;
                };
                if !task.await {
                    return false;
                }
            }
            true
        })
    }

    fn write_document(
        &mut self,
        id: u64,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        if self.refuse_if_open_elsewhere(id, &path, window, cx) {
            return false;
        }
        let text = self.docs[index].text(cx);
        if let Err(error) = files::write_text(&path, &text) {
            let message = format!("PyDE could not save {}. {error}", file_name(&path));
            window.push_notification(Notification::error(message), cx);
            return false;
        }
        self.docs[index].mark_saved(path.clone(), text);
        recents::add(&path, cx);
        self.update_title(window, cx);
        self.save_session(cx);
        cx.notify();
        true
    }

    fn save_copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doc = self.active();
        let text = doc.text(cx);
        let folder = doc
            .path
            .as_deref()
            .map(files::parent_of)
            .unwrap_or_else(files::default_folder);
        let stem = doc.name.trim_end_matches(".py");
        let chosen = cx.prompt_for_new_path(&folder, Some(&format!("{stem} copy.py")));
        cx.spawn_in(window, async move |_, cx| {
            let Ok(Ok(Some(chosen))) = chosen.await else {
                return;
            };
            let Some(path) = with_ending_confirmed(chosen, cx).await else {
                return;
            };
            let note = match files::write_text(&path, &text) {
                Ok(()) => Notification::success(format!("Saved a copy as {}.", file_name(&path))),
                Err(error) => Notification::error(format!(
                    "PyDE could not save the copy {}. {error}",
                    file_name(&path)
                )),
            };
            cx.update(|window, cx| window.push_notification(note, cx))
                .ok();
        })
        .detach();
    }

    /// Moves or renames the file on disk. A file never saved is saved instead.
    fn move_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doc = self.active();
        let id = doc.id;
        let Some(old) = doc.path.clone() else {
            self.save_document(id, true, window, cx).detach();
            return;
        };
        let chosen = cx.prompt_for_new_path(&files::parent_of(&old), Some(&doc.name));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(new))) = chosen.await else {
                return;
            };
            let new = files::with_py_extension(new);
            if same_file(&old, &new) {
                return;
            }
            this.update_in(cx, |this, window, cx| {
                if this.refuse_if_open_elsewhere(id, &new, window, cx) {
                    return;
                }
                if let Err(error) = files::rename(&old, &new) {
                    let message = format!("PyDE could not move {}. {error}", file_name(&old));
                    window.push_notification(Notification::error(message), cx);
                    return;
                }
                if let Some(doc) = this.doc_mut(id) {
                    doc.name = file_name(&new);
                    doc.path = Some(new.clone());
                }
                recents::remove(&old, cx);
                recents::add(&new, cx);
                this.update_title(window, cx);
                this.save_session(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Two tabs must never hold one file, or saving one would silently undo
    /// the other. Says so, and returns `true`, when `path` is open in a tab
    /// other than `id`.
    fn refuse_if_open_elsewhere(
        &self,
        id: u64,
        path: &Path,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let open = self.docs.iter().any(|doc| doc.id != id && doc.is_at(path));
        if open {
            let message = format!(
                "{} is open in another tab. Close that tab first, or choose another name.",
                file_name(path)
            );
            window.push_notification(Notification::warning(message), cx);
        }
        open
    }

    /// Opens the program as a coloured page in the browser, which prints it.
    fn print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doc = self.active();
        let page = pyde_core::print::to_html(&doc.text(cx), &doc.name);
        let stem = doc.name.trim_end_matches(".py");
        let path = std::env::temp_dir().join(format!("PyDE print - {stem}.html"));
        match std::fs::write(&path, page) {
            Ok(()) => cx.open_with_system(&path),
            Err(error) => {
                let message = format!("PyDE could not prepare the page to print. {error}");
                window.push_notification(Notification::error(message), cx);
            }
        }
    }
}

/// The chosen path with `.py` added when it has no ending. The save dialog
/// asked about replacing the name as typed, not the name with `.py`, so when
/// that file exists this asks again. `None` means the learner said no.
async fn with_ending_confirmed(chosen: PathBuf, cx: &mut AsyncWindowContext) -> Option<PathBuf> {
    let path = files::with_py_extension(chosen.clone());
    if path == chosen || !path.exists() {
        return Some(path);
    }
    let message = format!(
        "{} already exists. Do you want to replace it?",
        file_name(&path)
    );
    let answer = cx
        .update(|window, cx| {
            window.prompt(
                PromptLevel::Warning,
                &message,
                Some("Replacing it overwrites what is in it now."),
                &["Replace", "Cancel"],
                cx,
            )
        })
        .ok()?;
    (answer.await.ok()? == 0).then_some(path)
}
