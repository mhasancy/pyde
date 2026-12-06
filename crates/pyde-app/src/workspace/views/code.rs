//! The views about the files: Files, Outline, Program tree, TODO, Notes and
//! Program arguments.

use std::path::{Path, PathBuf};

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, Textarea, TextareaState};
use gpui_kit::component::notification::Notification;
use pyde_core::files::FileEntry;

use super::*;

/// The folder the Files view shows.
#[derive(Default)]
pub(super) struct Folder {
    /// The file on show when the folder was chosen.
    of: Option<PathBuf>,
    dir: Option<PathBuf>,
    entries: Option<Result<Vec<FileEntry>, String>>,
    loading: Option<Task<()>>,
}

/// The notes of one program.
pub(super) struct Note {
    input: Entity<TextareaState>,
    saved: String,
    /// Notes that could not be read are never written over.
    problem: Option<String>,
    /// The text a failed save has already been reported for at closing.
    warned: Option<String>,
    _events: Subscription,
}

fn is_python(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("py") || extension.eq_ignore_ascii_case("pyw")
    })
}

impl Workspace {
    /// Shows the folder of the file on show, when that file has changed.
    pub(super) fn sync_folder(&mut self, cx: &mut Context<Self>) {
        let path = self.active().path.clone();
        if self.views.folder.of != path {
            self.views.folder.of = path.clone();
            match path.as_deref().map(pyde_core::files::parent_of) {
                Some(dir) => self.open_folder(dir, cx),
                None => self.views.folder = Folder::default(),
            }
        }
    }

    /// Lists a folder away from the interface; a network folder can be slow.
    fn open_folder(&mut self, dir: PathBuf, cx: &mut Context<Self>) {
        let folder = &mut self.views.folder;
        folder.dir = Some(dir.clone());
        folder.entries = None;
        let listing = cx.background_spawn(async move { pyde_core::files::list_dir(&dir) });
        // A newer folder drops this task, so a late list is never shown.
        folder.loading = Some(cx.spawn(async move |this, cx| {
            let entries = listing.await;
            this.update(cx, |this, cx| {
                this.views.folder.entries = Some(entries);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn choose_entry(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.views.folder.dir.as_ref().map(|dir| dir.join(name)) else {
            return;
        };
        if path.is_dir() {
            self.open_folder(path, cx);
        } else if is_python(&path) {
            self.open_path(path, window, cx);
        } else {
            let message = format!("{name} is not a Python file.");
            window.push_notification(Notification::info(message), cx);
        }
    }

    pub(super) fn files_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let folder = &self.views.folder;
        let Some(dir) = folder.dir.clone() else {
            return hint("Save the file and the Files view shows its folder.", cx);
        };
        let up = dir.parent().map(Path::to_path_buf);
        let header = h_flex()
            .gap(u(6.))
            .px(u(8.))
            .py(u(4.))
            .items_center()
            .child(
                icon_button("folder-up", IconName::ArrowUp, "Up one folder")
                    .disabled(up.is_none())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(up) = up.clone() {
                            this.open_folder(up, cx);
                        }
                    })),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(u(SMALL))
                    .text_color(cx.theme().muted_foreground)
                    .child(dir.display().to_string()),
            );
        let list = match &folder.entries {
            None => hint("Reading the folder…", cx),
            Some(Err(problem)) => hint(problem.clone(), cx),
            Some(Ok(entries)) if entries.is_empty() => hint("This folder is empty.", cx),
            Some(Ok(entries)) => {
                let more = entries.len().saturating_sub(MAX_ROWS);
                let muted = cx.theme().muted_foreground;
                let rows: Vec<_> = entries
                    .iter()
                    .take(MAX_ROWS)
                    .enumerate()
                    .map(|(index, entry)| {
                        let icon = if entry.is_dir {
                            IconName::Folder
                        } else {
                            IconName::FileCode
                        };
                        let name = entry.name.clone();
                        let content = h_flex()
                            .gap(u(6.))
                            .items_center()
                            .child(Icon::new(icon).size(u(16.)).text_color(muted))
                            .child(div().min_w_0().truncate().child(name.clone()));
                        row(("entry", index), 0, content)
                            .accessibility_label(name.clone())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.choose_entry(&name, window, cx)
                            }))
                    })
                    .collect();
                v_flex()
                    .children(rows)
                    .when(more > 0, |this| {
                        this.child(hint(format!("{more} more are not shown."), cx))
                    })
                    .into_any_element()
            }
        };
        v_flex().child(header).child(list).into_any_element()
    }

    /// What the Files view lists now.
    pub fn listed_files(&self) -> Vec<String> {
        match &self.views.folder.entries {
            Some(Ok(entries)) => entries.iter().map(|entry| entry.name.clone()).collect(),
            _ => Vec::new(),
        }
    }

    /// The rows of Outline, Program tree and TODO: choosing one goes to it.
    fn jump_list(
        &self,
        id: &'static str,
        items: Vec<(u32, u32, String)>,
        empty: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if items.is_empty() {
            return hint(empty, cx);
        }
        let muted = cx.theme().muted_foreground;
        let mono = cx.theme().mono_font_family.clone();
        let rows: Vec<_> = items
            .into_iter()
            .take(MAX_ROWS)
            .enumerate()
            .map(|(index, (line, depth, text))| {
                let label = format!("{text}, line {line}");
                let content = h_flex()
                    .gap(u(8.))
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(mono.clone())
                            .child(text),
                    )
                    .child(div().text_color(muted).child(line.to_string()));
                row((id, index), depth, content)
                    .accessibility_label(label)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.jump_to_line(line, window, cx)),
                    )
            })
            .collect();
        v_flex().py(u(4.)).children(rows).into_any_element()
    }

    pub(super) fn outline_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let items = self
            .active()
            .structure
            .outline
            .iter()
            .map(|item| {
                let kind = if item.is_class { "class" } else { "def" };
                (item.line, item.depth, format!("{kind} {}", item.name))
            })
            .collect();
        self.jump_list(
            "outline",
            items,
            "No def or class in this file yet. Add one and it appears here.",
            cx,
        )
    }

    pub(super) fn tree_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let items = self
            .active()
            .structure
            .tree
            .iter()
            .map(|item| (item.line, item.depth, item.code.clone()))
            .collect();
        self.jump_list(
            "tree",
            items,
            "Write a line of code and the tree grows here.",
            cx,
        )
    }

    pub(super) fn todo_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let items = self
            .active()
            .structure
            .todos
            .iter()
            .map(|item| (item.line, 0, item.text.clone()))
            .collect();
        self.jump_list(
            "todo",
            items,
            "Write a comment with TODO in it, and this lists what you still want to do.",
            cx,
        )
    }

    /// Reads the notes of the program on show, once.
    pub(super) fn sync_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(program) = self.active().path.clone() else {
            return;
        };
        if self.views.notes.contains_key(&program) {
            return;
        }
        let (saved, problem) = match pyde_core::notes::load(&program) {
            Ok(text) => (text, None),
            Err(problem) => (String::new(), Some(problem)),
        };
        let text = saved.clone();
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("What should you remember about this program?")
                .default_value(text)
        });
        let events = cx.subscribe(&input, |_, _, _: &InputEvent, cx| cx.notify());
        self.views.notes.insert(
            program,
            Note {
                input,
                saved,
                problem,
                warned: None,
                _events: events,
            },
        );
    }

    /// The notes typed for the program on show, for tests.
    pub fn note_input(&self) -> Option<Entity<TextareaState>> {
        let program = self.active().path.as_ref()?;
        self.views.notes.get(program).map(|note| note.input.clone())
    }

    /// Writes the notes of one program next to it, if they have changed.
    fn save_note(&mut self, program: &Path, cx: &App) -> Result<(), String> {
        let Some(note) = self.views.notes.get_mut(program) else {
            return Ok(());
        };
        let text = note.input.read(cx).value().to_string();
        if note.problem.is_some() || text == note.saved {
            return Ok(());
        }
        pyde_core::notes::save(program, &text)?;
        note.saved = text;
        Ok(())
    }

    /// Writes every changed note, as the window closes. When one cannot be
    /// written, says so and returns `false`, so the window stays open. Closing
    /// again leaves without it, so a read-only folder never traps anyone.
    pub(in crate::workspace) fn save_notes_or_say(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let programs: Vec<PathBuf> = self.views.notes.keys().cloned().collect();
        let mut may_close = true;
        for program in programs {
            let Err(error) = self.save_note(&program, cx) else {
                continue;
            };
            let Some(note) = self.views.notes.get_mut(&program) else {
                continue;
            };
            let text = note.input.read(cx).value().to_string();
            if note.warned.as_ref() == Some(&text) {
                continue;
            }
            note.warned = Some(text);
            let message = format!(
                "PyDE could not save your notes. Copy them somewhere safe, or close again \
                 to leave without them. {error}"
            );
            window.push_notification(Notification::error(message), cx);
            may_close = false;
        }
        may_close
    }

    pub(super) fn notes_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(program) = self.active().path.clone() else {
            return hint("Save the program first. Then write your notes here.", cx);
        };
        let Some(note) = self.views.notes.get(&program) else {
            return hint("Reading the notes…", cx);
        };
        if let Some(problem) = &note.problem {
            return hint(format!("The notes could not be read. {problem}"), cx);
        }
        let saved = note.input.read(cx).value().as_ref() == note.saved;
        let muted = cx.theme().muted_foreground;
        v_flex()
            .p(u(10.))
            .gap(u(8.))
            .child(Textarea::new(&note.input).h(u(160.)))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(div().text_size(u(SMALL)).text_color(muted).child(if saved {
                        "Saved"
                    } else {
                        "Not saved yet"
                    }))
                    .child(
                        Motion::new("save-note")
                            .small()
                            .label("Save note")
                            .disabled(saved)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if let Err(error) = this.save_note(&program, cx) {
                                    let message = format!("PyDE could not save the notes. {error}");
                                    window.push_notification(Notification::error(message), cx);
                                }
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn args_view(&self, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .p(u(10.))
            .gap(u(8.))
            .child(
                div()
                    .text_size(u(LABEL))
                    .text_color(cx.theme().muted_foreground)
                    .child(
                        "Words your program is given at its next run, in sys.argv. \
                         Put quotes around text with spaces.",
                    ),
            )
            .child(
                Input::new(&self.views.args)
                    .aria_label("Program arguments")
                    .small(),
            )
            .child(
                Motion::new("run-with-args")
                    .small()
                    .label("Run with these words")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.run_program(None, window, cx)),
                    ),
            )
            .into_any_element()
    }
}
