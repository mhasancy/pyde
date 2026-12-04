//! The main window: the title band, the file tabs, the editor with Output and
//! Shell below it, the views on the right, and the status bar.
//!
//! The layout is the one in `docs/DESIGN.md`. Panels that later phases fill
//! in (running, the Assistant's explanations) show a calm empty state now.
//! The file commands are in `files`, the line commands and Go to Line in
//! `editing`, and find and replace in `find`.

mod editing;
mod files;
mod find;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::input::{Diagnostic, DiagnosticSeverity};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Editor, EditorState, InputEvent, Rope, RopeExt as _, TabSize};
use gpui_kit::component::menu::{AppMenuBar, DropdownMenu as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _, TitleBar, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use pyde_core::analysis::{Check, CodeProblem};
use pyde_core::session::{self, Session, StoredDocument};
use pyde_core::theme::Mode;

use crate::actions::*;
use crate::appearance::{self, Prefs};
use crate::components::{
    BODY, LABEL, SMALL, empty_state, icon_button, rail_button, run_button, segmented, u,
};
use crate::document::{self, Document};
use crate::{code_help, dialogs, platform};

use find::Find;

/// The views' icon rail and the open view to its right.
const RAIL_WIDTH: f32 = 40.;
const PANEL_WIDTH: f32 = 272.;
const OUTPUT_HEIGHT: f32 = 190.;

/// How long typing must pause before the live check runs.
const CHECK_DELAY: Duration = Duration::from_millis(300);

/// What the status bar says about Python.
#[derive(Clone, Debug, PartialEq)]
enum PythonState {
    Looking,
    Found(String),
    Missing,
}

/// What the learner chose when asked about unsaved changes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    Saved,
    Discarded,
    Cancelled,
}

pub struct Workspace {
    /// The open files, in tab order. There is always at least one.
    docs: Vec<Document>,
    active: usize,
    next_id: u64,
    find: Find,
    menu_bar: Option<Entity<AppMenuBar>>,
    assistant_open: bool,
    shell_selected: bool,
    python: PythonState,
    /// A question about unsaved changes is open, so a second one waits.
    asking: bool,
    /// Kept while the Go to Line dialog is open.
    dialog_events: Option<Subscription>,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (find, find_events) = Find::new(window, cx);
        let mut subscriptions = vec![
            // "Same as my computer" switches the moment the computer does.
            cx.observe_window_appearance(window, |_, _, cx| appearance::follow_system(cx)),
            // A new tab size or live-check setting reaches every open file.
            cx.observe_global_in::<Prefs>(window, |this, window, cx| {
                this.settings_changed(window, cx)
            }),
        ];
        subscriptions.extend(find_events);

        let mut this = Self {
            docs: Vec::new(),
            active: 0,
            next_id: 0,
            find,
            menu_bar: platform::menus_in_title_bar().then(|| AppMenuBar::new(cx)),
            assistant_open: true,
            shell_selected: false,
            python: PythonState::Looking,
            asking: false,
            dialog_events: None,
            _subscriptions: subscriptions,
        };

        // Tests run without saving, so they never read the learner's session.
        let session = appearance::persist(cx)
            .then(session::load)
            .flatten()
            .unwrap_or_else(session::starter_session);
        for stored in session.docs {
            this.restore(stored, window, cx);
        }
        if this.docs.is_empty() {
            this.add_untitled(window, cx);
        }
        this.active = session.active_index.min(this.docs.len() - 1);
        this.focus_active(window, cx);
        this.update_title(window, cx);

        let workspace = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            workspace
                .update(cx, |this, cx| this.should_close(window, cx))
                .unwrap_or(true)
        });
        this.find_python(cx);
        this
    }

    /// Whether the Assistant is open beside the editor.
    pub fn assistant_open(&self) -> bool {
        self.assistant_open
    }

    /// The editor of the file on show.
    pub fn editor(&self) -> &Entity<EditorState> {
        &self.active().editor
    }

    /// The open files, in tab order.
    pub fn documents(&self) -> &[Document] {
        &self.docs
    }

    /// The file on show.
    pub fn active(&self) -> &Document {
        &self.docs[self.active]
    }

    fn doc(&self, id: u64) -> Option<&Document> {
        self.docs.iter().find(|doc| doc.id == id)
    }

    fn doc_mut(&mut self, id: u64) -> Option<&mut Document> {
        self.docs.iter_mut().find(|doc| doc.id == id)
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.docs.iter().position(|doc| doc.id == id)
    }

    /// Adds a document at the end of the tabs and returns its id. It is not
    /// shown until it is activated.
    fn push_document(
        &mut self,
        text: &str,
        path: Option<PathBuf>,
        name: String,
        saved_text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let mut doc = Document::new(id, text, path, name, saved_text, window, cx);
        doc.events = vec![
            cx.subscribe_in(&doc.editor, window, Self::on_editor_event),
            // The status bar shows the cursor, so it follows the editor.
            cx.observe(&doc.editor, |_, _, cx| cx.notify()),
        ];
        self.docs.push(doc);
        self.schedule_check(id, Duration::ZERO, window, cx);
        id
    }

    /// Adds an empty, never-saved file with a name no open file uses.
    fn add_untitled(&mut self, window: &mut Window, cx: &mut Context<Self>) -> u64 {
        let name = pyde_core::files::untitled_name(self.docs.iter().map(|doc| doc.name.as_str()));
        self.push_document("", None, name, String::new(), window, cx)
    }

    /// Brings back one file of the last session.
    fn restore(&mut self, stored: StoredDocument, window: &mut Window, cx: &mut Context<Self>) {
        let path = stored.path.map(PathBuf::from);
        let (text, saved_text) = match &path {
            // A file with no unsaved changes is read again, in case it changed
            // on disk while PyDE was closed. Unsaved changes are kept as they
            // were on screen.
            Some(path) if stored.text == stored.saved_text => {
                match pyde_core::files::read_text(path) {
                    Ok(text) => (text.clone(), text),
                    Err(_) => (stored.text, stored.saved_text),
                }
            }
            _ => (stored.text, stored.saved_text),
        };
        self.push_document(&text, path, stored.name, saved_text, window, cx);
    }

    /// Shows the file at `index`.
    pub fn activate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.docs.len() {
            return;
        }
        if index != self.active {
            self.docs[self.active].highlights.clear(cx);
        }
        self.active = index;
        self.focus_active(window, cx);
        self.update_title(window, cx);
        if self.find.open {
            self.search(false, window, cx);
        }
        self.save_session(cx);
        cx.notify();
    }

    fn activate_id(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.index_of(id) {
            self.activate(index, window, cx);
        }
    }

    fn focus_active(&self, window: &mut Window, cx: &mut App) {
        self.active()
            .editor
            .read(cx)
            .focus_handle(cx)
            .focus(window, cx);
    }

    /// The window's title names the file, as each system shows it.
    fn update_title(&self, window: &mut Window, _: &App) {
        let doc = self.active();
        if platform::IS_MAC {
            // macOS marks unsaved changes in the close button instead.
            window.set_window_title(&format!("{} — PyDE", doc.name));
            window.set_window_edited(doc.dirty);
            window.set_document_path(doc.path.as_deref());
        } else {
            let mark = if doc.dirty { "• " } else { "" };
            window.set_window_title(&format!("{mark}{} — PyDE", doc.name));
        }
    }

    fn on_editor_event(
        &mut self,
        editor: &Entity<EditorState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(event, InputEvent::Change) {
            return;
        }
        let Some(index) = self.docs.iter().position(|doc| doc.editor == *editor) else {
            return;
        };
        let id = self.docs[index].id;
        // Typing marks the file at once; the check then says whether the text
        // is really different from the saved file (after an undo, say).
        if !self.docs[index].dirty {
            self.docs[index].dirty = true;
            if index == self.active {
                self.update_title(window, cx);
            }
        }
        self.schedule_check(id, CHECK_DELAY, window, cx);
        if index == self.active && self.find.open {
            self.search(false, window, cx);
        }
        cx.notify();
    }

    /// Runs the live check on a file after `delay`. A newer edit replaces the
    /// pending check, so only the last text is checked.
    fn schedule_check(
        &mut self,
        id: u64,
        delay: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(doc) = self.doc_mut(id) else {
            return;
        };
        doc.check = cx.spawn_in(window, async move |this, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
            }
            let Ok(Some(text)) = this.update(cx, |this, cx| this.doc(id).map(|doc| doc.text(cx)))
            else {
                return;
            };
            let checked = text.clone();
            let check = cx
                .background_spawn(async move { pyde_core::analysis::check(&checked) })
                .await;
            this.update_in(cx, |this, window, cx| {
                this.apply_check(id, &text, &check, window, cx)
            })
            .ok();
        });
    }

    fn apply_check(
        &mut self,
        id: u64,
        text: &str,
        check: &Check,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let live = appearance::settings(cx).live_check;
        let Some(doc) = self.doc_mut(id) else {
            return;
        };
        doc.dirty = text != doc.saved_text;
        doc.editor.update(cx, |state, cx| {
            let rope = state.text().clone();
            if let Some(set) = state.diagnostics_mut() {
                set.reset(&rope);
                if live {
                    for problem in &check.problems {
                        set.push(diagnostic(&rope, text, problem));
                    }
                }
            }
            cx.notify();
        });
        self.update_title(window, cx);
        self.save_session(cx);
        cx.notify();
    }

    fn settings_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tab_size = TabSize {
            tab_size: appearance::settings(cx).tab_size as usize,
            hard_tabs: false,
        };
        let ids: Vec<u64> = self.docs.iter().map(|doc| doc.id).collect();
        for doc in &self.docs {
            doc.editor
                .update(cx, |state, cx| state.set_tab_size(tab_size, cx));
        }
        // Live check may have been turned on or off.
        for id in ids {
            self.schedule_check(id, Duration::ZERO, window, cx);
        }
        cx.notify();
    }

    /// The open files as the session stores them.
    fn session(&self, cx: &App) -> Session {
        Session {
            docs: self.docs.iter().map(|doc| doc.stored(cx)).collect(),
            active_index: self.active,
        }
    }

    /// The session as it would be after "Don't Save": saved files go back to
    /// their saved text, and new files with changes are left out.
    fn session_without_changes(&self, cx: &App) -> Session {
        let docs: Vec<StoredDocument> = self
            .docs
            .iter()
            .filter(|doc| doc.path.is_some() || !doc.dirty)
            .map(|doc| StoredDocument {
                text: doc.saved_text.clone(),
                ..doc.stored(cx)
            })
            .collect();
        Session {
            active_index: self.active.min(docs.len().saturating_sub(1)),
            docs,
        }
    }

    /// Saves the session away from the interface.
    fn save_session(&self, cx: &mut Context<Self>) {
        if !appearance::persist(cx) {
            return;
        }
        let session = self.session(cx);
        let order = next_session_write();
        cx.background_spawn(async move { store_session(&session, order) })
            .detach();
    }

    /// Asks before closing the window when a file has unsaved changes.
    /// Returning `false` keeps the window open while the question is asked.
    fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.asking {
            return false;
        }
        if self.docs.iter().any(|doc| doc.dirty) {
            self.close_window(false, window, cx);
            return false;
        }
        if appearance::persist(cx) {
            store_session(&self.session(cx), next_session_write());
        }
        true
    }

    /// Closes the window, or quits, once unsaved changes are saved or let go.
    fn close_window(&mut self, quit: bool, window: &mut Window, cx: &mut Context<Self>) {
        let unsaved = self.unsaved_ids();
        let answer = self.ask_about_unsaved(unsaved, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            let choice = answer.await;
            this.update_in(cx, |this, window, cx| {
                let session = match choice {
                    Choice::Saved => this.session(cx),
                    Choice::Discarded => this.session_without_changes(cx),
                    Choice::Cancelled => return,
                };
                if appearance::persist(cx) {
                    store_session(&session, next_session_write());
                }
                if quit {
                    cx.quit();
                } else {
                    window.remove_window();
                }
            })
            .ok();
        })
        .detach();
    }

    fn unsaved_ids(&self) -> Vec<u64> {
        self.docs
            .iter()
            .filter(|doc| doc.dirty)
            .map(|doc| doc.id)
            .collect()
    }

    /// Asks whether to save the changes in these files, and saves them when
    /// the learner says so. With nothing unsaved, it resolves to `Saved`.
    fn ask_about_unsaved(
        &mut self,
        ids: Vec<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<Choice> {
        if ids.is_empty() {
            return Task::ready(Choice::Saved);
        }
        if self.asking {
            return Task::ready(Choice::Cancelled);
        }
        let message = match &ids[..] {
            [id] => format!(
                "Do you want to save the changes to {}?",
                self.doc(*id).map_or("this file", |doc| doc.name.as_str())
            ),
            many => format!("Do you want to save the changes to {} files?", many.len()),
        };
        let answer = window.prompt(
            PromptLevel::Warning,
            &message,
            Some("Your changes will be lost if you don't save them."),
            &["Save", "Don't Save", "Cancel"],
            cx,
        );
        self.asking = true;
        cx.spawn_in(window, async move |this, cx| {
            let choice = match answer.await.unwrap_or(2) {
                0 => {
                    let saving =
                        this.update_in(cx, |this, window, cx| this.save_documents(ids, window, cx));
                    match saving {
                        Ok(task) => {
                            if task.await {
                                Choice::Saved
                            } else {
                                Choice::Cancelled
                            }
                        }
                        Err(_) => Choice::Cancelled,
                    }
                }
                1 => Choice::Discarded,
                _ => Choice::Cancelled,
            };
            this.update(cx, |this, _| this.asking = false).ok();
            choice
        })
    }

    /// Looks for Python away from the interface, because it starts a process,
    /// and starts the helper the completion list asks about modules.
    fn find_python(&mut self, cx: &mut Context<Self>) {
        let preferred = appearance::settings(cx).python_path.clone();
        let search = cx.background_spawn(async move {
            let preferred = (!preferred.trim().is_empty()).then_some(preferred);
            let found = pyde_core::python::find_python(preferred.as_deref());
            let tools = found
                .as_ref()
                .ok()
                .and_then(|info| pyde_core::runner::ToolsServer::start(info).ok());
            (found, tools)
        });
        cx.spawn(async move |this, cx| {
            let (found, tools) = search.await;
            this.update(cx, |this, cx| {
                this.python = match found {
                    Ok(info) => PythonState::Found(info.version),
                    Err(_) => PythonState::Missing,
                };
                code_help::set_tools(tools.map(Arc::new), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Everything right of the editor column: the rail, and the open view.
    fn side_width(&self) -> Rems {
        let panel = if self.assistant_open {
            PANEL_WIDTH + 1.
        } else {
            0.
        };
        u(RAIL_WIDTH + 1. + panel)
    }

    fn title_bar(&self, window: &Window, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let doc = self.active();
        let left = h_flex()
            .h_full()
            .items_center()
            // macOS: the traffic lights sit here and the menus are in the
            // system menu bar, so the band shows the file name instead.
            .when(!platform::menus_in_title_bar(), |this| {
                this.pl(platform::title_bar_leading_inset())
                    .gap(u(6.))
                    .text_size(u(BODY))
                    .text_color(theme.muted_foreground)
                    .child(doc.name.clone())
                    .when(doc.dirty, |this| {
                        this.child(div().text_color(theme.muted_foreground).child("— Edited"))
                    })
            })
            .when_some(self.menu_bar.clone(), |this, bar| this.child(bar));

        // Run and the theme button belong to the code, so they end where the
        // editor column ends, not at the window's edge.
        let actions = h_flex()
            .h_full()
            .items_center()
            .gap(u(6.))
            .pr(u(8.))
            .child(self.theme_button(cx))
            .child(run_button());

        // The window buttons (Windows, Linux) fill part of the band over the
        // side panel; the rest stays empty so the actions line up.
        let side = self.side_width().to_pixels(window.rem_size());
        let over_side_panel = (side - platform::caption_buttons_width()).max(px(0.));

        // Linux draws its own close button; it must ask about unsaved work
        // like the system's close does on Windows and macOS.
        TitleBar::new()
            .on_close_window(|_, window, cx| window.dispatch_action(Box::new(CloseWindow), cx))
            .child(
                h_flex()
                    .flex_1()
                    .h_full()
                    .items_center()
                    .child(left)
                    .child(div().flex_1())
                    .child(actions)
                    .child(div().w(over_side_panel).flex_shrink_0()),
            )
    }

    fn theme_button(&self, cx: &App) -> impl IntoElement + use<> {
        let mode = appearance::settings(cx).theme;
        icon_button("theme", IconName::Palette, "Theme").dropdown_menu_with_anchor(
            Anchor::TopRight,
            move |menu, _, _| {
                menu.menu_with_check(Mode::Light.label(), mode == Mode::Light, Box::new(UseLight))
                    .menu_with_check(Mode::Dark.label(), mode == Mode::Dark, Box::new(UseDark))
                    .menu_with_check(
                        Mode::System.label(),
                        mode == Mode::System,
                        Box::new(UseSystem),
                    )
            },
        )
    }

    fn file_tab(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let doc = &self.docs[index];
        let active = index == self.active;
        let id = doc.id;
        let tip: SharedString = doc
            .path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| format!("{} (not saved yet)", doc.name))
            .into();
        let close = Button::new(("close-tab", id))
            .ghost()
            .xsmall()
            .icon(Icon::new(IconName::X).size(u(12.)))
            .tooltip("Close File")
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.close_document(id, window, cx);
            }));
        let theme = cx.theme();
        h_flex()
            .id(("tab", id))
            .h(u(24.))
            .flex_shrink_0()
            .pl(u(8.))
            .pr(u(2.))
            .gap(u(6.))
            .items_center()
            .rounded(u(7.))
            .text_size(u(LABEL))
            .cursor_pointer()
            .when(active, |this| {
                this.bg(theme.tab_active)
                    .shadow_xs()
                    .border_1()
                    .border_color(theme.border)
                    .text_color(theme.tab_active_foreground)
            })
            .when(!active, |this| {
                this.border_1()
                    .border_color(transparent_black())
                    .text_color(theme.muted_foreground)
                    .hover(|style| style.bg(theme.secondary_hover))
            })
            .child(
                Icon::new(IconName::FileCode)
                    .size(u(13.))
                    .text_color(theme.muted_foreground),
            )
            .child(doc.name.clone())
            .when(doc.dirty, |this| {
                this.child(div().size(u(7.)).rounded_full().bg(theme.muted_foreground))
            })
            .child(close)
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .on_click(cx.listener(move |this, _, window, cx| this.activate_id(id, window, cx)))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, _, window, cx| this.close_document(id, window, cx)),
            )
    }

    fn file_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let tabs: Vec<_> = (0..self.docs.len())
            .map(|index| self.file_tab(index, cx))
            .collect();
        let new_file = icon_button("new-file", IconName::Plus, "New File")
            .on_click(|_, window, cx| window.dispatch_action(Box::new(NewFile), cx));
        let theme = cx.theme();
        h_flex()
            .h(u(34.))
            .flex_shrink_0()
            .px(u(6.))
            .gap(u(4.))
            .items_center()
            .bg(theme.tab_bar)
            .border_b_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .id("tabs")
                    .min_w_0()
                    .gap(u(4.))
                    .items_center()
                    .overflow_x_scroll()
                    .children(tabs),
            )
            .child(new_file)
    }

    fn output_panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.entity().downgrade();
        let switch = segmented(
            "output-switch",
            &["Output", "Shell"],
            usize::from(self.shell_selected),
            move |index, _, cx| {
                this.update(cx, |this, cx| {
                    this.shell_selected = index == 1;
                    cx.notify();
                })
                .ok();
            },
            cx,
        );
        let theme = cx.theme();
        let header = h_flex()
            .h(u(32.))
            .flex_shrink_0()
            .px(u(8.))
            .gap(u(8.))
            .items_center()
            .justify_between()
            .bg(theme.title_bar)
            .border_y_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .gap(u(8.))
                    .items_center()
                    .child(
                        Icon::new(IconName::SquareTerminal)
                            .size(u(14.))
                            .text_color(theme.muted_foreground),
                    )
                    .child(switch),
            )
            .child(icon_button("clear", IconName::Eraser, "Clear").disabled(true));

        let hint = if self.shell_selected {
            "Type a line of Python here to try it at once. The shell is not ready yet."
        } else {
            "Press Run or F5. What your program prints appears here."
        };
        v_flex()
            .h(u(OUTPUT_HEIGHT))
            .flex_shrink_0()
            .child(header)
            .child(
                div()
                    .id("output")
                    .flex_1()
                    .overflow_y_scroll()
                    .px(u(12.))
                    .py(u(8.))
                    .bg(theme.background)
                    .text_size(u(BODY))
                    .text_color(theme.muted_foreground)
                    .child(hint),
            )
    }

    fn side_panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let rail = v_flex()
            .w(u(RAIL_WIDTH))
            .h_full()
            .flex_shrink_0()
            .justify_start()
            .pt(u(6.))
            .items_center()
            .bg(theme.title_bar)
            .border_l_1()
            .border_color(theme.border)
            .child(
                rail_button(
                    "rail-assistant",
                    IconName::Lightbulb,
                    "Assistant",
                    self.assistant_open,
                )
                .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleAssistant), cx)),
            );

        let panel = self.assistant_open.then(|| {
            let header = h_flex()
                .h(u(34.))
                .flex_shrink_0()
                .px(u(12.))
                .gap(u(8.))
                .items_center()
                .border_b_1()
                .border_color(theme.border)
                .text_size(u(BODY))
                .font_weight(FontWeight::SEMIBOLD)
                .child(
                    Icon::new(IconName::Lightbulb)
                        .size(u(14.))
                        .text_color(theme.muted_foreground),
                )
                .child("Assistant");
            v_flex()
                .w(u(PANEL_WIDTH))
                .h_full()
                .bg(theme.sidebar)
                .border_l_1()
                .border_color(theme.border)
                .child(header)
                .child(div().flex_1().p(u(14.)).child(empty_state(
                    IconName::Lightbulb,
                    "Nothing to explain yet",
                    "Run your program. If it stops with an error, you will see here \
                     what went wrong and how to fix it.",
                    cx,
                )))
        });

        h_flex()
            .h_full()
            .flex_shrink_0()
            .child(rail)
            .children(panel)
    }

    fn status_bar(&self, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let settings = appearance::settings(cx);
        let editor = self.active().editor.read(cx);
        let cursor = editor.cursor_position();
        // The editor counts columns in UTF-16 units; the learner counts the
        // characters they see, so `é` or an emoji is one column.
        let column = {
            let rope = editor.text();
            let line_start = rope.line_start_offset(cursor.line as usize);
            let offset = editor.cursor().max(line_start);
            rope.slice(line_start..offset).chars().count()
        };
        let problems = editor.diagnostics().map_or(0, |set| set.len());
        let (dot, python) = match &self.python {
            PythonState::Looking => (theme.muted_foreground, "Looking for Python…".to_string()),
            PythonState::Found(version) => (theme.success, format!("Python {version}")),
            PythonState::Missing => (theme.danger, "Python not found".to_string()),
        };
        let check = match problems {
            0 => "No problems found".to_string(),
            1 => "1 problem".to_string(),
            n => format!("{n} problems"),
        };
        let step =
            |id: &'static str, icon: IconName, tip: &'static str, action: Box<dyn Action>| {
                Button::new(id)
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(icon).size(u(12.)))
                    .tooltip(tip)
                    .on_click(move |_, window, cx| window.dispatch_action(action.boxed_clone(), cx))
            };
        h_flex()
            .h(u(26.))
            .flex_shrink_0()
            .px(u(10.))
            .justify_between()
            .items_center()
            .bg(theme.status_bar)
            .border_t_1()
            .border_color(theme.border)
            .text_size(u(SMALL))
            .text_color(theme.muted_foreground)
            .child(
                h_flex()
                    .gap(u(14.))
                    .items_center()
                    .child(
                        h_flex()
                            .gap(u(6.))
                            .items_center()
                            .child(div().size(u(7.)).rounded_full().bg(dot))
                            .child("Ready"),
                    )
                    .child(python)
                    .when(settings.live_check, |this| this.child(check)),
            )
            .child(
                h_flex()
                    .gap(u(14.))
                    .items_center()
                    .child(format!("Ln {}, Col {}", cursor.line + 1, column + 1))
                    .child(format!("Spaces: {}", settings.tab_size))
                    .child("UTF-8")
                    .child(
                        h_flex()
                            .gap(u(2.))
                            .items_center()
                            .child(step(
                                "text-smaller",
                                IconName::Minus,
                                "Decrease Text Size",
                                Box::new(DecreaseTextSize),
                            ))
                            .child(format!("{}px", settings.font_size))
                            .child(step(
                                "text-bigger",
                                IconName::Plus,
                                "Increase Text Size",
                                Box::new(IncreaseTextSize),
                            )),
                    ),
            )
    }

    fn toggle_assistant(&mut self, _: &ToggleAssistant, _: &mut Window, cx: &mut Context<Self>) {
        self.assistant_open = !self.assistant_open;
        cx.notify();
    }

    fn focus_editor(&mut self, _: &FocusEditor, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_active(window, cx);
    }

    fn on_close_window(&mut self, _: &CloseWindow, window: &mut Window, cx: &mut Context<Self>) {
        self.close_window(false, window, cx);
    }

    fn on_quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        self.close_window(true, window, cx);
    }
}

/// One problem of the live check, as the editor underlines it.
fn diagnostic(rope: &Rope, text: &str, problem: &CodeProblem) -> Diagnostic {
    let span = document::problem_span(text, problem);
    let severity = if problem.severity == "error" {
        DiagnosticSeverity::Error
    } else {
        DiagnosticSeverity::Warning
    };
    Diagnostic::new(
        rope.offset_to_position(span.start)..rope.offset_to_position(span.end),
        problem.message.clone(),
    )
    .with_severity(severity)
}

/// Session writes run away from the interface and may finish in any order.
/// Each takes a number when its session is read, and a write older than the
/// last one written is skipped, so the file on disk is never an old session.
static SESSION_WRITES: AtomicU64 = AtomicU64::new(0);
static SESSION_WRITTEN: Mutex<u64> = Mutex::new(0);

fn next_session_write() -> u64 {
    SESSION_WRITES.fetch_add(1, Ordering::Relaxed) + 1
}

fn store_session(session: &Session, order: u64) {
    let mut written = SESSION_WRITTEN
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if order < *written {
        return;
    }
    *written = order;
    if let Err(error) = session::save(session) {
        eprintln!("PyDE could not save the open files: {error}");
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let find_bar = self.find.open.then(|| self.find_bar(cx));
        let editor_column = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.file_tabs(cx))
            .children(find_bar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(Editor::new(&self.active().editor).h_full().bordered(false)),
            )
            .child(self.output_panel(cx));
        let side_panel = self.side_panel(cx);
        let title_bar = self.title_bar(window, cx);
        let status_bar = self.status_bar(cx);

        let theme = cx.theme();
        let mut root = v_flex();
        // Learners must see `!=` and `<=` as typed, never as joined symbols.
        root.text_style().font_features = Some(FontFeatures::disable_ligatures());
        root.id("workspace")
            .key_context("Workspace")
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .on_action(cx.listener(Self::toggle_assistant))
            .on_action(cx.listener(Self::focus_editor))
            .on_action(cx.listener(Self::on_close_window))
            .on_action(cx.listener(Self::on_quit))
            .on_action(|_: &About, window, cx| dialogs::about(window, cx))
            .on_action(|_: &OpenSettings, window, cx| dialogs::settings(window, cx))
            .on_action(|_: &ToggleFullScreen, window, _| window.toggle_fullscreen())
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .map(|this| self.file_actions(this, cx))
            .map(|this| self.edit_actions(this, cx))
            .map(|this| self.find_actions(this, cx))
            .child(title_bar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(editor_column)
                    .child(side_panel),
            )
            .child(status_bar)
    }
}

#[cfg(test)]
mod tests {
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn the_welcome_program_is_valid_python() {
        let source = pyde_core::session::STARTER_CODE;
        let parsed = pyde_core::syntax::Parsed::parse(source).expect("parses");
        assert!(parsed.syntax_diagnostics().is_empty());
        assert!(parsed.name_diagnostics().is_empty());
    }
}
