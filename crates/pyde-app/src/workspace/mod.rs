//! The main window: the title band, the file tabs, the editor with Output and
//! Shell below it, the views on the right, and the status bar.
//!
//! The layout and sizing rules are in `docs/DESIGN.md`.
//! The file commands are in `files`, the line commands and Go to Line in
//! `editing`, find and replace in `find`, and running and debugging in `run`.

mod editing;
mod files;
mod find;
mod run;
mod split;
mod views;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::motion::{mix, reveal};
use gpui_kit::assets::IconName;
use gpui_kit::base::input::{Diagnostic, DiagnosticSeverity};
use gpui_kit::base::{Tab, Tabs, Transition, transition};
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::{
    Editor, EditorState, InputEvent, InputHit, InputHitArea, InputState, Rope, RopeExt as _,
    TabSize,
};
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _, TitleBar, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use pyde_core::analysis::CodeProblem;
use pyde_core::i18n::{fill, t};
use pyde_core::session::{self, Session, StoredDocument};

use crate::actions::*;
use crate::appearance::{self, Prefs};
use crate::assistant::Advice;
use crate::components::{
    BAR_HEIGHT, BAR_HIT, BODY, ICON, LABEL, Motion, SMALL, SMALL_ICON, TITLE_HEIGHT, debug_button,
    glyph, icon_button, readable, run_button, segmented, u,
};
use crate::console::{Console, LogFont};
use crate::document::{self, Document, Structure};
use crate::focus::{after_command, focus_after_command};
use crate::menus::{self, RunMenu};
use crate::panels::{self, Panels, ViewId};
use crate::recents::Recents;
use crate::{code_help, dialogs, platform, tools};

use find::Find;
use run::RunState;
pub use run::Status;
use views::{PANEL_WIDTH, RAIL_WIDTH, ViewsState};

/// Output's height below the editor, and its width when it sits on the right.
const OUTPUT_HEIGHT: f32 = 190.;
const OUTPUT_WIDTH: f32 = 340.;
/// Where the Output's header glyph and its text start.
const OUTPUT_INSET: f32 = 12.;

/// How long typing must pause before the live check runs.
const CHECK_DELAY: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Code,
    Console,
    Views,
}

#[derive(Clone, Copy)]
enum DockArea {
    Bottom,
    Side(Pixels),
    Full,
}

#[derive(PartialEq)]
struct TabLayout {
    width: Pixels,
    rem: Pixels,
    dirty: bool,
    running: bool,
}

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
    page: Page,
    last_view: Option<ViewId>,
    side_width_override: Option<u16>,
    bottom_height_override: Option<u16>,
    side_focus: FocusHandle,
    bottom_focus: FocusHandle,
    workspace_focus: FocusHandle,
    /// The open files, in tab order. There is always at least one.
    docs: Vec<Document>,
    tab_scroll: ScrollHandle,
    tab_layout: Option<TabLayout>,
    active: usize,
    next_id: u64,
    find: Find,
    menu_bar: Option<Entity<AppMenuBar>>,
    python: PythonState,
    /// A question about unsaved changes is open, so a second one waits.
    asking: bool,
    /// Kept while the Go to Line dialog is open.
    dialog_events: Option<Subscription>,
    /// The Shell: what the program printed, the answers typed for it, and
    /// the `>>>` lines after it.
    output: Console,
    run: RunState,
    /// What the Assistant shows.
    pub(crate) advice: Advice,
    /// The program as it was last run, for the tutor.
    last_source: String,
    /// What the views remember.
    views: ViewsState,
    /// The Python path the status bar and the helper were started with.
    python_path: String,
    /// The newest search for Python; a newer one drops it.
    python_search: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (find, find_events) = Find::new(window, cx);
        let mut subscriptions = vec![
            // The answer box goes when its program ends, and a view's field when
            // the view is put away. Without this the keys would go nowhere.
            cx.on_focus_lost(window, |this, window, cx| {
                this.focus_visible_page(window, cx)
            }),
            // "Same as my computer" switches the moment the computer does.
            cx.observe_window_appearance(window, |_, _, cx| appearance::follow_system(cx)),
            // A new tab size or live-check setting reaches every open file.
            cx.observe_global_in::<Prefs>(window, |this, window, cx| {
                this.settings_changed(window, cx);
                this.reload_menus(cx);
            }),
            cx.observe_global::<Recents>(|this, cx| this.reload_menus(cx)),
            cx.observe_global_in::<Panels>(window, |this, window, cx| {
                let layout = panels::layout(cx);
                let active = panels::active(layout);
                if active.is_some() && active != this.last_view {
                    this.page = Page::Views;
                } else if (this.page == Page::Views && panels::open_views(layout).is_empty())
                    || (this.page == Page::Console && !layout.output_open)
                {
                    this.page = Page::Code;
                    if Self::compact(window) {
                        this.focus_active(window, cx);
                    }
                }
                this.last_view = active;
                this.reload_menus(cx);
                cx.notify();
            }),
        ];
        subscriptions.extend(find_events);

        let output = Console::new("Answer or Python line", window, cx);
        subscriptions.push(cx.subscribe_in(
            &output.input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.send_answer(window, cx);
                }
            },
        ));

        let (views, args_events) = ViewsState::new(window, cx);
        subscriptions.push(args_events);

        let mut this = Self {
            page: Page::Code,
            last_view: panels::active(panels::layout(cx)),
            side_width_override: panels::layout(cx).side_width,
            bottom_height_override: panels::layout(cx).bottom_height,
            side_focus: cx.focus_handle().tab_stop(true),
            bottom_focus: cx.focus_handle().tab_stop(true),
            workspace_focus: cx.focus_handle(),
            docs: Vec::new(),
            tab_scroll: ScrollHandle::new(),
            tab_layout: None,
            active: 0,
            next_id: 0,
            find,
            menu_bar: platform::menus_in_title_bar().then(|| AppMenuBar::new(cx)),
            python: PythonState::Looking,
            asking: false,
            dialog_events: None,
            output,
            run: RunState::default(),
            advice: Advice::Idle,
            last_source: String::new(),
            views,
            python_path: appearance::settings(cx).python_path.clone(),
            python_search: Task::ready(()),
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
        this.find_python(Duration::ZERO, cx);
        this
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
        // Sessions from before paths were made whole may hold relative ones.
        let path = stored
            .path
            .map(PathBuf::from)
            .map(|path| std::path::absolute(&path).unwrap_or(path));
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
        self.page = Page::Code;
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
        self.tab_scroll.scroll_to_item(self.active);
        let editor = self.active().editor.read(cx).focus_handle(cx);
        focus_after_command(&editor, window, cx);
    }

    fn compact(window: &Window) -> bool {
        window.viewport_size().width < u(800.).to_pixels(window.rem_size())
    }

    fn focus_visible_page(&self, window: &mut Window, cx: &mut App) {
        if Self::compact(window) && self.page != Page::Code {
            focus_after_command(&self.workspace_focus, window, cx);
        } else {
            self.focus_active(window, cx);
        }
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
        // The marked line may not be that line any more.
        self.docs[index].set_marker(None, cx);
        self.docs[index].names_changed();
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
            let (text, structure, problems) = cx
                .background_spawn(async move {
                    let (structure, problems) =
                        Structure::from_check(pyde_core::analysis::check(&text));
                    (text, structure, problems)
                })
                .await;
            this.update_in(cx, |this, window, cx| {
                if let Some(doc) = this.doc_mut(id) {
                    doc.set_structure(structure, cx);
                }
                this.apply_check(id, &text, &problems, window, cx)
            })
            .ok();
        });
    }

    fn apply_check(
        &mut self,
        id: u64,
        text: &str,
        problems: &[CodeProblem],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let live = appearance::settings(cx).live_check;
        let Some(doc) = self.doc_mut(id) else {
            return;
        };
        doc.dirty = text != doc.saved_text;
        doc.first_problem = problems
            .first()
            .filter(|_| live)
            .map(|problem| problem.line);
        doc.editor.update(cx, |state, cx| {
            let rope = state.text().clone();
            if let Some(set) = state.diagnostics_mut() {
                set.reset(&rope);
                if live {
                    // The first problem is the one to fix; the rest are
                    // underlined quietly, so they do not all shout at once.
                    for (index, problem) in problems.iter().enumerate() {
                        set.push(diagnostic(&rope, text, problem, index == 0));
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
        if appearance::settings(cx).python_path != self.python_path {
            self.python_path = appearance::settings(cx).python_path.clone();
            self.python = PythonState::Looking;
            // The Mac's Settings applies each letter, so wait for typing to
            // pause before starting anything.
            self.find_python(Duration::from_millis(600), cx);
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
        self.run.stop_everything();
        self.remember_window(window, cx);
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
                this.run.stop_everything();
                this.remember_window(window, cx);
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
    fn find_python(&mut self, delay: Duration, cx: &mut Context<Self>) {
        let preferred = appearance::settings(cx).python_path.clone();
        let executor = cx.background_executor().clone();
        let search = async move {
            if !delay.is_zero() {
                executor.timer(delay).await;
            }
            let preferred = (!preferred.trim().is_empty()).then_some(preferred);
            let found = pyde_core::python::find_python(preferred.as_deref());
            let tools = found
                .as_ref()
                .ok()
                .and_then(|info| pyde_core::runner::ToolsServer::start(info).ok());
            (found, tools)
        };
        self.python_search = cx.spawn(async move |this, cx| {
            // Started only after the wait, so a dropped search starts nothing.
            let (found, tools) = cx.background_spawn(search).await;
            this.update(cx, |this, cx| {
                this.python = match found {
                    Ok(info) => PythonState::Found(info.version),
                    Err(_) => PythonState::Missing,
                };
                code_help::set_tools(tools.map(Arc::new), cx);
                cx.notify();
            })
            .ok();
        });
    }

    /// Keeps the Run menu in step with this window's runs while the window is
    /// in front, so a command that cannot act now is greyed out.
    fn sync_run_menu(&self, window: &mut Window, cx: &mut Context<Self>) {
        let now = self.run.menu();
        let shown = cx.try_global::<RunMenu>().copied().unwrap_or_default();
        if now == shown || !window.is_window_active() {
            return;
        }
        // The menus are rebuilt after this frame, not while it is drawn.
        cx.defer_in(window, move |this, _, cx| {
            cx.set_global(now);
            menus::install(cx);
            this.reload_menus(cx);
        });
    }

    /// The drawn menu bar keeps its own copy of the menus, so it is told when
    /// a tick or the recent files change.
    fn reload_menus(&self, cx: &mut Context<Self>) {
        if let Some(bar) = &self.menu_bar {
            // After this change is done, so the new menus are in place.
            let bar = bar.clone();
            cx.defer(move |cx| bar.update(cx, |bar, cx| bar.reload(cx)));
        }
    }

    /// Everything right of the editor column: the views, or Output when the
    /// two have changed places.
    fn side_width(&self, window: &Window, cx: &App) -> Pixels {
        let layout = panels::layout(cx);
        let preferred = if layout.swapped {
            if layout.output_open { OUTPUT_WIDTH } else { 0. }
        } else if panels::open_views(layout).is_empty() {
            0.
        } else if panels::active(layout).is_some() {
            if panels::needs_rail(layout) {
                RAIL_WIDTH + PANEL_WIDTH
            } else {
                PANEL_WIDTH
            }
        } else {
            RAIL_WIDTH
        };
        let expanded = if layout.swapped {
            layout.output_open
        } else {
            panels::active(layout).is_some()
        };
        let width = if expanded {
            self.side_width_override
                .map(f32::from)
                .unwrap_or(preferred)
                .max(180.)
        } else {
            preferred
        };
        u(width)
            .to_pixels(window.rem_size())
            .min(window.viewport_size().width * 0.55)
    }

    fn title_bar(&self, window: &Window, cx: &App) -> AnyElement {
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
            .when_some(self.menu_bar.clone(), |this, bar| {
                this.pl(u(12.))
                    .gap(u(8.))
                    // Windows title bars show a 16 px app icon.
                    .child(img(dialogs::app_icon()).size(u(16.)).flex_shrink_0())
                    .child(bar)
            });
        let content = h_flex()
            .flex_1()
            .h_full()
            .items_center()
            .child(left)
            .child(div().flex_1());

        if platform::IS_WINDOWS {
            return platform::caption::title_band(content, window, cx)
                .h(u(TITLE_HEIGHT))
                .into_any_element();
        }
        // Linux draws its own close button; it must ask about unsaved work
        // like the system's close does on Windows and macOS.
        TitleBar::new()
            .h(u(if platform::IS_MAC {
                BAR_HEIGHT
            } else {
                TITLE_HEIGHT
            }))
            .on_close_window(|_, window, cx| window.dispatch_action(Box::new(CloseWindow), cx))
            .child(content)
            .into_any_element()
    }

    fn file_tab(
        &self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let doc = &self.docs[index];
        let active = index == self.active;
        let id = doc.id;
        let tip: SharedString = doc
            .path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| format!("{} (not saved yet)", doc.name))
            .into();
        let close = Motion::new(("close-tab", id))
            .ghost()
            .xsmall()
            .size(u(24.))
            .p_0()
            .child(crate::components::glyph(IconName::X, SMALL_ICON))
            .accessibility_label(SharedString::from(format!("Close {}", doc.name)))
            .tooltip("Close File")
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.close_document(id, window, cx);
            }));
        // The tab's own hover listener serves its tooltip, so the pointer is
        // watched from a wrapper, as `Motion` does.
        let hovered = window.use_keyed_state(("tab-hover", id), cx, |_, _| false);
        let policy = Transition::new(crate::motion::FAST)
            .easing(cx.theme().motion_tokens().easing_enter.clone());
        let lift = transition(
            (ElementId::from(("tab", id)), "selected"),
            if active { 1. } else { 0. },
            policy.clone(),
            window,
            cx,
        );
        let hover = transition(
            (ElementId::from(("tab", id)), "hovered"),
            if *hovered.read(cx) { 1. } else { 0. },
            policy,
            window,
            cx,
        );
        let theme = cx.theme();
        let clear = theme.transparent;
        let fill = mix(
            mix(clear, theme.secondary_hover, hover),
            theme.tab_active,
            lift,
        );
        let edge = mix(clear, theme.border, lift);
        let ink = mix(
            theme.muted_foreground,
            theme.tab_active_foreground,
            lift.max(hover * 0.7),
        );
        let watch = hovered.clone();
        let tab = Tab::new(("tab", id))
            .accessibility_label(doc.name.clone())
            .selected(active)
            .set_position(index + 1, self.docs.len())
            .when(doc.dirty, |this| this.aria_description("Unsaved changes"))
            .h(u(BAR_HIT))
            .flex_shrink_0()
            .pl(u(8.))
            .pr(u(2.))
            .gap(u(6.))
            .items_center()
            .rounded(u(7.))
            .text_size(u(LABEL))
            .cursor_pointer()
            .bg(fill)
            .border_1()
            .border_color(edge)
            .text_color(ink)
            .when(active, |this| this.shadow_xs())
            .focus_visible(|style| style.border_color(theme.ring))
            .child(
                Icon::new(IconName::FileCode)
                    .size(u(ICON))
                    .text_color(theme.muted_foreground),
            )
            .child(div().max_w(u(194.)).truncate().child(doc.name.clone()))
            .when(doc.dirty, |this| {
                this.child(div().size(u(7.)).rounded_full().bg(theme.muted_foreground))
            })
            .child(close)
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .on_click(cx.listener(move |this, _, window, cx| this.activate_id(id, window, cx)))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, _, window, cx| this.close_document(id, window, cx)),
            );
        div()
            .id(("tab-hit", id))
            .flex_shrink_0()
            .on_hover(move |on, _, cx| {
                watch.update(cx, |hovered, cx| {
                    *hovered = *on;
                    cx.notify();
                });
            })
            .child(tab)
    }

    fn file_tabs(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let tabs: Vec<_> = (0..self.docs.len())
            .map(|index| self.file_tab(index, window, cx))
            .collect();
        let new_file = icon_button("new-file", IconName::Plus, "New File")
            .on_click(|_, window, cx| window.dispatch_action(Box::new(NewFile), cx));
        let theme = cx.theme();
        h_flex()
            .h(u(BAR_HEIGHT))
            .flex_shrink_0()
            .px(u(10.))
            .gap(u(4.))
            .items_center()
            .bg(theme.tab_bar)
            .border_b_1()
            .border_color(theme.border)
            .child(
                Tabs::new("tabs")
                    .aria_label("Open files")
                    .flex()
                    .flex_row()
                    .min_w_0()
                    .gap(u(4.))
                    .items_center()
                    .overflow_x_scroll()
                    .track_scroll(&self.tab_scroll)
                    .children(tabs),
            )
            .child(new_file)
            .child(div().flex_1())
            .when(!self.program_running(), |bar| bar.child(debug_button()))
            .child(run_button(self.program_running()))
    }

    /// Whether a program is running or waiting in the debugger.
    pub fn program_running(&self) -> bool {
        self.run
            .program
            .as_ref()
            .is_some_and(|program| program.is_running())
    }

    /// What the program printed so far, for tests and copying.
    pub fn output_text(&self) -> String {
        self.output.text()
    }

    /// Whether the running program runs in the debugger.
    pub fn debugging(&self) -> bool {
        self.run
            .program
            .as_ref()
            .is_some_and(|program| program.is_stepping())
    }

    /// Where the last program got to, if one ran.
    pub fn program_status(&self) -> Option<&Status> {
        self.run.program.as_ref().map(|program| &program.status)
    }

    /// Whether the running program seems to wait for the learner's answer:
    /// it has printed a question and not ended the line.
    pub fn waiting_for_answer(&self) -> bool {
        matches!(self.program_status(), Some(Status::Running)) && self.output.asks()
    }

    /// What the Assistant shows.
    pub fn advice(&self) -> &Advice {
        &self.advice
    }

    /// The line where the learner answers the program or types Python.
    pub fn answer_input(&self) -> &Entity<InputState> {
        &self.output.input
    }

    /// The Shell: what the program printed, and the `>>>` lines after it.
    pub fn console(&self) -> &Console {
        &self.output
    }

    /// Keys for the answer field, wherever it sits in the log: Up and Down
    /// bring back earlier answers, and Ctrl+D ends the input.
    fn answer_keys(&self, body: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let entity = cx.entity().downgrade();
        let body = body
            .key_context("ConsoleInput")
            .on_action(cx.listener(|this, _: &EndInput, _, cx| this.end_input(cx)));
        Console::history_keys(body, move |older, window, cx| {
            entity
                .update(cx, |this, cx| this.output.recall(older, window, cx))
                .ok();
        })
    }

    fn output_panel(&self, area: DockArea, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let clear = icon_button("clear", IconName::Eraser, "Clear").on_click(cx.listener(
            move |this, _, _, cx| {
                this.output.clear();
                cx.notify();
            },
        ));
        let console = self.console();
        let typing = console.typing();
        let empty = console.log.borrow().is_empty();
        let font_size =
            u(appearance::settings(cx).font_size as f32 - 1.).to_pixels(cx.theme().font_size);
        let log = console.log_view(LogFont {
            family: cx.theme().mono_font_family.clone(),
            size: font_size,
            line_height: (font_size * 1.55).round(),
        });
        let answer = console.input.read(cx).focus_handle(cx);
        let hint = "Press F5 or Run to start your program. What it prints appears here, \
                    and you type your answers right in it. When it ends, type a name from \
                    your program to see its value. Click here to try a line of Python.";
        let theme = cx.theme();
        // Below the editor the header has a line above it as well, so it
        // is one pixel taller and keeps the same room inside.
        let below = matches!(area, DockArea::Bottom);
        let header = h_flex()
            .h(u(if below { BAR_HEIGHT + 1. } else { BAR_HEIGHT }))
            .flex_shrink_0()
            // The header's glyph starts on the same edge as the output text.
            .pl(u(OUTPUT_INSET))
            .pr(u(6.))
            .gap(u(8.))
            .items_center()
            .justify_between()
            .bg(theme.title_bar)
            .border_b_1()
            .when(below, |this| this.border_t_1())
            .border_color(theme.border)
            .child(
                h_flex()
                    .gap(u(8.))
                    .items_center()
                    .child(glyph(IconName::SquareTerminal, ICON).text_color(theme.muted_foreground))
                    .child(
                        div()
                            .text_size(u(BODY))
                            .text_color(theme.foreground)
                            .child("Shell"),
                    ),
            )
            .child(clear.disabled(empty));

        let body = if empty && !typing {
            div()
                .px(u(OUTPUT_INSET))
                .py(u(8.))
                .text_size(u(BODY))
                .text_color(theme.muted_foreground)
                .child(hint)
                .into_any_element()
        } else {
            log.size_full()
                .px(u(OUTPUT_INSET))
                .py(u(if matches!(area, DockArea::Full) {
                    2.
                } else {
                    8.
                }))
                .into_any_element()
        };
        v_flex()
            .flex_shrink_0()
            .when(matches!(area, DockArea::Bottom), |this| {
                this.h(u(self
                    .bottom_height_override
                    .map(f32::from)
                    .unwrap_or(OUTPUT_HEIGHT)
                    .max(100.)))
                    .max_h(relative(0.52))
            })
            .map(|this| match area {
                DockArea::Side(width) => this
                    .w(width)
                    .h_full()
                    .border_l_1()
                    .border_color(theme.border),
                DockArea::Full => this.size_full().min_h_0(),
                DockArea::Bottom => this,
            })
            .child(header)
            .child(
                self.answer_keys(
                    div()
                        .id("output")
                        .flex_1()
                        .min_h_0()
                        .bg(theme.background)
                        // A click anywhere in the log is how the learner gets
                        // back to typing, as in PyDE 0.3.3. With nothing
                        // alive, the click starts a bare shell.
                        .cursor_text()
                        .when(typing, |this| {
                            this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                answer.focus(window, cx);
                            })
                        })
                        .when(!typing, |this| {
                            this.on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    this.show_shell(true, window, cx)
                                }),
                            )
                        })
                        .child(reveal("console", body).fill()),
                    cx,
                ),
            )
            .relative()
            .map(|this| match area {
                DockArea::Side(_) => this.child(self.divider(Axis::Horizontal, OUTPUT_WIDTH, cx)),
                DockArea::Bottom => this.child(self.divider(Axis::Vertical, OUTPUT_HEIGHT, cx)),
                DockArea::Full => this,
            })
    }

    /// The debugger's buttons, over the code while a program is debugged.
    fn debug_bar(&self, narrow: bool, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let program = self.run.program.as_ref()?;
        if !program.is_stepping() {
            return None;
        }
        let theme = cx.theme();
        if let Some(message) = &program.debug_error {
            return Some(
                h_flex()
                    .id("debug-bar")
                    .flex_shrink_0()
                    .h(u(32.))
                    .px(u(12.))
                    .items_center()
                    .bg(theme.title_bar)
                    .border_b_1()
                    .border_color(theme.border)
                    .text_size(u(LABEL))
                    .text_color(theme.muted_foreground)
                    .child(format!("The Debugger did not join the program: {message}"))
                    .into_any_element(),
            );
        }
        let (title, inside, values, steps) = match &program.status {
            Status::Paused {
                line,
                inside,
                values,
                steps,
            } => (
                format!("Waiting at line {line}"),
                inside.as_ref().map(|name| format!(", inside {name}")),
                values.clone(),
                steps.clone(),
            ),
            _ => ("Running…".to_string(), None, Vec::new(), Vec::new()),
        };
        let paused = matches!(program.status, Status::Paused { .. });
        let mono = theme.mono_font_family.clone();
        let chip = |(name, value): (String, String)| {
            div()
                .flex_shrink_0()
                .px(u(6.))
                .rounded(u(4.))
                .bg(theme.muted)
                .font_family(mono.clone())
                .text_size(u(SMALL))
                .child(format!("{name} = {value}"))
        };
        let chips: Vec<_> = values.into_iter().map(chip).collect();
        // Like Thonny: how Python works the line out, innermost part first.
        let steps_row = (steps.len() > 1).then(|| {
            let last = steps.len() - 1;
            h_flex()
                .flex_wrap()
                .gap_x(u(4.))
                .px(u(12.))
                .pb(u(6.))
                .font_family(mono.clone())
                .text_size(u(SMALL))
                .children(steps.into_iter().enumerate().map(|(index, step)| {
                    h_flex()
                        .gap(u(4.))
                        .when(index > 0, |this| {
                            this.child(div().text_color(theme.muted_foreground).child("→"))
                        })
                        .child(
                            div()
                                .when(index == last, |this| this.text_color(theme.primary))
                                .child(step),
                        )
                }))
        });
        let button =
            |id: &'static str, icon: IconName, label: &'static str, action: Box<dyn Action>| {
                Motion::new(id)
                    .ghost()
                    .xsmall()
                    .h(u(28.))
                    .accessibility_label(label)
                    .child(crate::components::glyph(icon, ICON))
                    .when(!narrow, |button| button.label(label))
                    .disabled(!paused)
                    .tooltip_with_action(label, action.as_ref(), None)
                    .on_click(move |_, window, cx| window.dispatch_action(action.boxed_clone(), cx))
            };
        let row = h_flex()
            .min_h(u(32.))
            .flex_wrap()
            .px(u(8.))
            .gap(u(4.))
            .items_center()
            .child(
                Icon::new(IconName::Bug)
                    .size(u(ICON))
                    .text_color(theme.primary),
            )
            .child(
                h_flex()
                    .min_w_0()
                    .max_w_full()
                    .truncate()
                    .text_size(u(LABEL))
                    .pr(u(6.))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                    .children(
                        inside.map(|inside| div().text_color(theme.muted_foreground).child(inside)),
                    ),
            )
            .child(
                h_flex()
                    .id("debug-values")
                    .flex_1()
                    .min_w_0()
                    .gap(u(4.))
                    .overflow_x_scroll()
                    .children(chips),
            )
            .child(button(
                "step-over",
                IconName::CornerDownRight,
                "Step Over",
                Box::new(StepOver),
            ))
            .child(button(
                "step-into",
                IconName::ArrowDownToLine,
                "Step Into",
                Box::new(StepInto),
            ))
            .child(button(
                "step-out",
                IconName::ArrowUpFromLine,
                "Step Out",
                Box::new(StepOut),
            ))
            .child(button(
                "run-to-line",
                IconName::ArrowDownToDot,
                "Run to Line",
                Box::new(RunToLine),
            ))
            .child(button(
                "continue",
                IconName::Play,
                "Continue",
                Box::new(Continue),
            ));
        Some(
            v_flex()
                .id("debug-bar")
                .flex_shrink_0()
                .bg(theme.title_bar)
                .border_b_1()
                .border_color(theme.border)
                .child(row)
                .children(steps_row)
                .into_any_element(),
        )
    }

    fn status_bar(&self, window: &Window, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let settings = appearance::settings(cx);
        let wide = window.viewport_size().width >= u(860.).to_pixels(window.rem_size());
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
        let (ready_dot, python) = match &self.python {
            PythonState::Looking => (theme.muted_foreground, t("Looking for Python…").to_string()),
            PythonState::Found(version) => (
                theme.success,
                fill(t("Python {version}"), &[("version", version)]),
            ),
            PythonState::Missing => (theme.danger, t("Python not found").to_string()),
        };
        let (dot, state) = match self.run.program.as_ref().map(|program| &program.status) {
            None => (ready_dot, t("Ready").to_string()),
            Some(Status::Running) if self.waiting_for_answer() => {
                (theme.warning, t("Waiting for your answer").to_string())
            }
            Some(Status::Running) => (theme.primary, t("Running").to_string()),
            Some(Status::Paused { line, .. }) => (
                theme.warning,
                fill(t("Waiting at line {line}"), &[("line", &line.to_string())]),
            ),
            Some(Status::Finished) => (theme.success, t("Finished").to_string()),
            Some(Status::Failed) => (theme.danger, t("Error").to_string()),
            Some(Status::Stopped) => (theme.muted_foreground, t("Stopped").to_string()),
        };
        let check = problem_summary(problems, self.active().first_problem);
        let spoken_cursor = fill(
            t("Line {line}, column {column}"),
            &[
                ("line", &(cursor.line + 1).to_string()),
                ("column", &(column + 1).to_string()),
            ],
        );
        let step =
            |id: &'static str, icon: IconName, tip: &'static str, action: Box<dyn Action>| {
                Motion::new(id)
                    .ghost()
                    .xsmall()
                    .size(u(24.))
                    .p_0()
                    .child(crate::components::glyph(icon, SMALL_ICON))
                    .accessibility_label(tip)
                    .tooltip(tip)
                    .on_click(move |_, window, cx| window.dispatch_action(action.boxed_clone(), cx))
            };
        h_flex()
            .h(u(30.))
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
                            .child(readable("status-state", state)),
                    )
                    .when(
                        wide || matches!(self.python, PythonState::Missing),
                        |this| this.child(readable("status-python", python)),
                    )
                    .when(settings.live_check && (wide || problems > 0), |this| {
                        this.child(readable("status-check", check))
                    }),
            )
            .child(
                h_flex()
                    .gap(u(14.))
                    .items_center()
                    .child(
                        // Shown short, read out in words.
                        div()
                            .id("status-cursor")
                            .role(Role::Label)
                            .aria_label(spoken_cursor.clone())
                            .aria_value(spoken_cursor)
                            .child(format!("Ln {}, Col {}", cursor.line + 1, column + 1)),
                    )
                    .when(wide, |bar| {
                        bar.child(format!("Spaces: {}", settings.tab_size))
                    })
                    .when(wide, |bar| bar.child("UTF-8"))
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
                            .child(format!("{} px", settings.font_size))
                            .child(step(
                                "text-bigger",
                                IconName::Plus,
                                "Increase Text Size",
                                Box::new(IncreaseTextSize),
                            )),
                    ),
            )
    }

    fn focus_editor(&mut self, _: &FocusEditor, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Code;
        self.focus_active(window, cx);
        cx.notify();
    }

    fn compact_navigation(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let entity = cx.entity().downgrade();
        let choices = segmented(
            "workspace-page",
            &["Code", "Console", "Views"],
            self.page as usize,
            move |index, window, cx| {
                entity
                    .update(cx, |this, cx| {
                        match index {
                            0 => this.focus_editor(&FocusEditor, window, cx),
                            1 => {
                                this.page = Page::Console;
                                panels::change(cx, |layout| layout.output_open = true);
                                this.show_output(window, cx);
                            }
                            _ => {
                                this.page = Page::Views;
                                if panels::open_views(panels::layout(cx)).is_empty() {
                                    panels::show(ViewId::Assistant, cx);
                                }
                            }
                        }
                        cx.notify();
                    })
                    .ok();
            },
            cx,
        );
        h_flex()
            .px(u(8.))
            .py(u(3.))
            .flex_shrink_0()
            .justify_between()
            .bg(cx.theme().title_bar)
            .child(choices)
            .when(self.page != Page::Code && self.program_running(), |bar| {
                bar.child(run_button(true))
            })
    }

    fn on_close_window(&mut self, _: &CloseWindow, window: &mut Window, cx: &mut Context<Self>) {
        self.close_window(false, window, cx);
    }

    fn on_quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        self.close_window(true, window, cx);
    }
}

/// What the status bar says about the live check: the line to fix first.
pub fn problem_summary(count: usize, first_line: Option<u32>) -> String {
    match (count, first_line) {
        (0, _) => "No problems found".to_string(),
        (1, Some(line)) => format!("1 problem, on line {line}"),
        (count, Some(line)) => format!("Fix line {line} first ({count} problems)"),
        (1, None) => "1 problem".to_string(),
        (count, None) => format!("{count} problems"),
    }
}

/// One problem of the live check, as the editor underlines it. Only the
/// first problem gets its full colour.
fn diagnostic(rope: &Rope, text: &str, problem: &CodeProblem, first: bool) -> Diagnostic {
    let span = document::problem_span(text, problem);
    let severity = if !first {
        DiagnosticSeverity::Hint
    } else if problem.severity == "error" {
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
        self.sync_views(cx);
        // The cursor may have moved onto another name.
        let active = self.active;
        self.docs[active].paint_names(cx);
        self.sync_run_menu(window, cx);
        // The learner types for a running program, and for its shell after it.
        let typing = self.shell_takes_lines();
        self.output.set_typing(typing);
        let layout = panels::layout(cx).clone();
        let side_width = self.side_width(window, cx);
        let compact = Self::compact(window);
        let find_bar = self.find.open.then(|| self.find_bar(cx));
        let editor_width = window.viewport_size().width - if compact { px(0.) } else { side_width };
        // A narrower strip or larger type can push the current file out of sight.
        // Leave manual tab scrolling alone while the geometry stays the same.
        let tab_layout = (!compact || self.page == Page::Code).then_some(TabLayout {
            width: editor_width,
            rem: window.rem_size(),
            dirty: self.active().dirty,
            running: self.program_running(),
        });
        if self.tab_layout != tab_layout {
            self.tab_scroll.scroll_to_item(self.active);
            self.tab_layout = tab_layout;
        }
        let debug_bar = self.debug_bar(editor_width < u(800.).to_pixels(window.rem_size()), cx);
        let editor_column = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.file_tabs(window, cx))
            .children(debug_bar)
            .children(find_bar.map(|bar| reveal("find-bar", bar)))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    // A click beside a line number sets or takes away a
                    // breakpoint, as in most editors.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            let hit = this.active().editor.read(cx).hit_test(event.position);
                            if let Some(InputHit {
                                area: InputHitArea::Gutter { .. },
                                row: Some(row),
                                ..
                            }) = hit
                            {
                                let index = this.active;
                                this.docs[index].toggle_breakpoint(row, cx);
                                cx.notify();
                            }
                        }),
                    )
                    .child(
                        Editor::new(&self.active().editor)
                            // A screen reader names the field, not only "edit".
                            .aria_label(format!("Code, {}", self.active().name))
                            .h_full()
                            .bordered(false),
                    ),
            )
            // Below the editor: Output, or the views when they have changed
            // places.
            .children(
                (!compact && !layout.swapped && layout.output_open)
                    .then(|| self.output_panel(DockArea::Bottom, cx).into_any_element()),
            )
            .children(
                (!compact && layout.swapped)
                    .then(|| self.views_dock(DockArea::Bottom, cx))
                    .flatten()
                    .map(IntoElement::into_any_element),
            );
        let side_panel = if compact {
            match self.page {
                Page::Code => None,
                Page::Console => Some(
                    reveal("page-console", self.output_panel(DockArea::Full, cx))
                        .fill()
                        .into_any_element(),
                ),
                Page::Views => self
                    .views_dock(DockArea::Full, cx)
                    .map(|dock| reveal("page-views", dock).fill().into_any_element()),
            }
        } else if layout.swapped {
            layout.output_open.then(|| {
                self.output_panel(DockArea::Side(side_width), cx)
                    .into_any_element()
            })
        } else {
            self.views_dock(DockArea::Side(side_width), cx)
                .map(IntoElement::into_any_element)
        };
        let title_bar = self.title_bar(window, cx);
        let status_bar = self.status_bar(window, cx);

        let theme = cx.theme();
        let mut root = v_flex();
        // Learners must see `!=` and `<=` as typed, never as joined symbols.
        root.text_style().font_features = Some(FontFeatures::disable_ligatures());
        root.id("workspace")
            .track_focus(&self.workspace_focus)
            .key_context("Workspace")
            .on_drag_move(cx.listener(Self::drag_divider))
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .on_action(cx.listener(Self::focus_editor))
            .on_action(cx.listener(Self::on_close_window))
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(|this, _: &About, window, cx| {
                let python = match &this.python {
                    PythonState::Found(version) => Some(version.clone()),
                    PythonState::Looking | PythonState::Missing => None,
                };
                after_command(window, cx, move |window, cx| {
                    dialogs::about(python, window, cx)
                })
            }))
            .on_action(|_: &OpenSettings, window, cx| after_command(window, cx, dialogs::settings))
            .on_action(|_: &ToggleFullScreen, window, _| window.toggle_fullscreen())
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .map(|this| self.file_actions(this, cx))
            .map(|this| self.edit_actions(this, cx))
            .map(|this| self.find_actions(this, cx))
            .map(|this| self.run_actions(this, cx))
            .map(|this| tools::actions(this, cx))
            .child(title_bar)
            .when(compact, |this| this.child(self.compact_navigation(cx)))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .map(|this| match (compact, self.page) {
                        (true, Page::Code) => this.child(reveal("page-code", editor_column).fill()),
                        (true, _) => this,
                        (false, _) => this.child(editor_column),
                    })
                    .children(side_panel),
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

    #[test]
    fn the_status_bar_names_the_line_to_fix_first() {
        use super::problem_summary;
        assert_eq!(problem_summary(0, None), "No problems found");
        assert_eq!(problem_summary(1, Some(4)), "1 problem, on line 4");
        assert_eq!(problem_summary(3, Some(2)), "Fix line 2 first (3 problems)");
    }
}
