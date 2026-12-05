//! The views dock: the rail of icons, the one view on show beside it, and
//! what the views remember. The views about the files are in `code`, those
//! about the last run in `results`.

mod code;
mod results;

use std::collections::HashMap;
use std::path::PathBuf;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState, Position};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use pyde_core::report::{ErrorReport, FrameInfo, TraceSnapshot, ValueInfo};

use super::Workspace;
use crate::components::{BAR_HEIGHT, BODY, LABEL, SMALL, icon_button, rail_button, u};
use crate::panels::{self, ViewId};

/// How many runs the Plotter remembers.
const HISTORY: usize = 12;
/// The most rows a list draws, so a huge file or folder stays quick.
const MAX_ROWS: usize = 500;

/// The views' icon rail and the open view beside it.
pub(super) const RAIL_WIDTH: f32 = 48.;
pub(super) const PANEL_WIDTH: f32 = 320.;
/// The views' height when they sit below the editor.
const BOTTOM_HEIGHT: f32 = 240.;

/// What the last run found. A new run starts it afresh.
#[derive(Default)]
pub(super) struct Findings {
    pub report: Option<ErrorReport>,
    /// The top-level names when the program ended.
    pub variables: Option<Vec<ValueInfo>>,
    pub trace: Option<TraceSnapshot>,
    /// The calls and the names while the debugger waits.
    pub paused: Option<(Vec<FrameInfo>, Vec<ValueInfo>)>,
}

pub(super) struct ViewsState {
    pub findings: Findings,
    /// The final values of the latest runs, oldest first.
    history: Vec<Vec<ValueInfo>>,
    inspected: Option<ValueInfo>,
    pub args: Entity<InputState>,
    folder: code::Folder,
    notes: HashMap<PathBuf, code::Note>,
}

impl ViewsState {
    pub fn new(window: &mut Window, cx: &mut Context<Workspace>) -> (Self, Subscription) {
        let line = panels::layout(cx).args.clone();
        let args = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("5 --fast \"my file.txt\"")
                .default_value(line)
        });
        let events = cx.subscribe_in(
            &args,
            window,
            |this, input, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    let line = input.read(cx).value().to_string();
                    panels::change(cx, |layout| layout.args = line);
                }
                InputEvent::PressEnter { .. } => this.run_program(None, window, cx),
                _ => {}
            },
        );
        let state = Self {
            findings: Findings::default(),
            history: Vec::new(),
            inspected: None,
            args,
            folder: code::Folder::default(),
            notes: HashMap::new(),
        };
        (state, events)
    }

    /// Keeps the final values of a run for the Variables view and the Plotter.
    pub fn ran(&mut self, variables: Option<Vec<ValueInfo>>) {
        if let Some(values) = variables.as_ref().filter(|values| !values.is_empty()) {
            self.history.push(values.clone());
            if self.history.len() > HISTORY {
                self.history.remove(0);
            }
        }
        self.findings.variables = variables;
    }
}

/// The quiet note a view shows when it has nothing yet.
fn hint(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .px(u(12.))
        .py(u(10.))
        .text_size(u(LABEL))
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
        .into_any_element()
}

/// A line of a list that does something when chosen. It is a button, so the
/// keyboard reaches it and shows where it is.
fn row(id: impl Into<ElementId>, depth: u32, content: impl IntoElement) -> Button {
    Button::new(id)
        .ghost()
        .compact()
        .w_full()
        .h_auto()
        .flex_shrink_0()
        .py(u(3.))
        .pl(u(8. + 14. * depth as f32))
        .pr(u(8.))
        .child(
            div()
                .w_full()
                .min_w_0()
                .overflow_hidden()
                .text_size(u(LABEL))
                .child(content),
        )
}

impl Workspace {
    /// Whether the Assistant is on show beside the editor.
    pub fn assistant_open(&self, cx: &App) -> bool {
        panels::active(panels::layout(cx)) == Some(ViewId::Assistant)
    }

    /// The names the Variables view lists now.
    pub fn variable_names(&self) -> Vec<String> {
        let findings = &self.views.findings;
        findings
            .paused
            .as_ref()
            .map(|(_, locals)| locals)
            .or(findings.variables.as_ref())
            .map(|values| values.iter().map(|value| value.name.clone()).collect())
            .unwrap_or_default()
    }

    /// Each name the Plotter draws, with how many runs it has a point for.
    pub fn plotted(&self) -> Vec<(String, usize)> {
        pyde_core::plot::series(&self.views.history)
            .into_iter()
            .map(|series| (series.name, series.values.len()))
            .collect()
    }

    /// The lines the Bird's eye trace lists now.
    pub fn traced_lines(&self) -> Vec<u32> {
        let trace = self.views.findings.trace.as_ref();
        trace
            .map(|trace| trace.lines.iter().map(|record| record.line).collect())
            .unwrap_or_default()
    }

    /// The error the Exception view shows now.
    pub fn exception_type(&self) -> Option<&str> {
        let report = self.views.findings.report.as_ref();
        report.map(|report| report.error_type.as_str())
    }

    /// Moves the cursor to a line of the file on show.
    pub fn jump_to_line(&mut self, line: u32, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor().clone();
        editor.update(cx, |state, cx| {
            state.set_cursor_position(Position::new(line.saturating_sub(1), 0), window, cx);
            state.focus(window, cx);
        });
    }

    /// Whether the file on show is the one that ran, unchanged, so the run's
    /// line numbers still point at the right lines.
    fn showing_the_run(&self, cx: &App) -> bool {
        self.run.program.as_ref().is_some_and(|program| {
            program.doc == self.active().id && self.active().text(cx) == self.last_source
        })
    }

    /// Brings what a view remembers up to date with the file on show.
    pub(super) fn sync_views(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match panels::active(panels::layout(cx)) {
            Some(ViewId::Files) => self.sync_folder(cx),
            Some(ViewId::Notes) => self.sync_note(window, cx),
            _ => {}
        }
    }

    fn view_content(&self, view: ViewId, cx: &mut Context<Self>) -> AnyElement {
        match view {
            ViewId::Assistant => div()
                .p(u(20.))
                .child(crate::assistant::content(
                    &self.advice,
                    self.waiting_for_answer(),
                    cx,
                ))
                .into_any_element(),
            ViewId::Birdseye => self.birdseye_view(cx),
            ViewId::Files => self.files_view(cx),
            ViewId::Outline => self.outline_view(cx),
            ViewId::ProgramTree => self.tree_view(cx),
            ViewId::Todo => self.todo_view(cx),
            ViewId::Notes => self.notes_view(cx),
            ViewId::Exception => self.exception_view(cx),
            ViewId::Stack => self.stack_view(cx),
            ViewId::Variables => self.values_view(false, cx),
            ViewId::Heap => self.values_view(true, cx),
            ViewId::Inspector => self.inspector_view(cx),
            ViewId::Arguments => self.args_view(cx),
            ViewId::Plotter => self.plotter_view(cx),
        }
    }

    /// The icons of the open views, down the side or, at the bottom, across.
    fn rail(&self, bottom: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let layout = panels::layout(cx);
        let active = panels::active(layout);
        let buttons: Vec<_> = panels::open_views(layout)
            .into_iter()
            .map(|view| {
                rail_button(
                    SharedString::from(format!("rail-{}", view.key())),
                    view.icon(),
                    view.label(),
                    active == Some(view),
                    cx,
                )
                .on_click(move |_, _, cx| {
                    // Choosing the view on show puts it away, leaving the rail.
                    if active == Some(view) {
                        panels::change(cx, |layout| layout.active = None);
                    } else {
                        panels::show(view, cx);
                    }
                })
            })
            .collect();
        let theme = cx.theme();
        let rail = div()
            .id("rail")
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(u(4.))
            .bg(theme.title_bar)
            .border_color(theme.border)
            .children(buttons);
        if bottom {
            rail.flex_row()
                .h(u(BAR_HEIGHT))
                .px(u(6.))
                .overflow_x_scroll()
                .border_t_1()
                .border_b_1()
        } else {
            rail.flex_col()
                .w(u(RAIL_WIDTH))
                .h_full()
                .pt(u(6.))
                .overflow_y_scroll()
                .border_l_1()
        }
    }

    /// The view on show, under its name.
    fn view_panel(&self, view: ViewId, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let content = self.view_content(view, cx);
        let hide = icon_button("hide-view", IconName::X, "Hide this view")
            .on_click(|_, _, cx| panels::change(cx, |layout| layout.active = None));
        let theme = cx.theme();
        let header = h_flex()
            .h(u(BAR_HEIGHT))
            .flex_shrink_0()
            .pl(u(12.))
            .pr(u(4.))
            .gap(u(8.))
            .items_center()
            .border_b_1()
            .border_color(theme.border)
            .text_size(u(BODY))
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                Icon::new(view.icon())
                    .size(u(14.))
                    .text_color(theme.muted_foreground),
            )
            .child(div().flex_1().child(view.label()))
            .child(hide);
        v_flex()
            .h_full()
            .min_w_0()
            .bg(theme.sidebar)
            .child(header)
            .child(
                div()
                    .id(SharedString::from(format!("view-{}", view.key())))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(content),
            )
    }

    /// The dock to the right of the editor column, or below it. Nothing at
    /// all when no view is ticked.
    pub(super) fn views_dock(
        &self,
        width: Option<Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let layout = panels::layout(cx);
        if panels::open_views(layout).is_empty() {
            return None;
        }
        let panel = panels::active(layout).map(|view| self.view_panel(view, cx));
        let rail = self.rail(width.is_none(), cx);
        let border = cx.theme().border;
        Some(if let Some(width) = width {
            h_flex()
                .w(width)
                .h_full()
                .flex_shrink_0()
                .child(rail)
                .children(panel.map(|panel| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .border_l_1()
                        .border_color(border)
                        .child(panel)
                }))
                .into_any_element()
        } else {
            let open = panel.is_some();
            v_flex()
                .w_full()
                .flex_shrink_0()
                .when(open, |this| this.h(u(BOTTOM_HEIGHT)).max_h(relative(0.44)))
                .child(rail)
                .children(panel.map(|panel| div().flex_1().min_h_0().child(panel)))
                .into_any_element()
        })
    }
}
