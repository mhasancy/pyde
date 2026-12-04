//! A still picture of the PyDE workspace, built to match the design of `main`
//! v0.3.3 (its DESIGN.md and screenshots). Nothing here runs a program: the
//! output and the Assistant's words are fixed, so the look can be judged alone.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{
    Editor, EditorState, LineDecoration, LineDecorationCollection, LineDecorationProvider, TabSize,
};
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::{ActiveTheme as _, Icon, TITLE_BAR_HEIGHT, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Which moment of a learner's session the picture shows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene {
    /// The welcome program has run and asked two questions.
    Finished,
    /// `print(10 / 0)` has stopped with an error.
    Error,
}

const WELCOME: &str = "\
# Welcome to PyDE!
# Press F5 (or the Run button) to run this program.

name = input(\"What is your name? \")
print(f\"Hello, {name}! 👋\")

age = input(\"How old are you? \")
print(\"Next year you will be\", int(age) + 1)
";

const DIVIDE: &str = "print(10 / 0)\n";

// Sizes from DESIGN.md: body 13 px, label 12 px, title 16 px.
const BODY: f32 = 13.;
const LABEL: f32 = 12.;
const TITLE: f32 = 16.;

/// The views' icon rail and the open view to its right.
const RAIL_WIDTH: f32 = 40.;
const PANEL_WIDTH: f32 = 272.;

/// Everything right of the editor column: rail, panel and their two borders.
fn side_panel_width() -> Pixels {
    px(RAIL_WIDTH + 1. + PANEL_WIDTH + 1.)
}

/// Marks the line a program stopped on.
struct ErrorLine;

impl LineDecorationProvider for ErrorLine {
    fn line_decorations(&self, rows: std::ops::Range<usize>, cx: &App) -> Vec<LineDecoration> {
        if !rows.contains(&0) {
            return Vec::new();
        }
        let red = cx.theme().danger;
        vec![LineDecoration::new(0).with_background(red.opacity(0.14))]
    }
}

pub struct Workspace {
    scene: Scene,
    editor: Entity<EditorState>,
    _error_line: Option<LineDecorationCollection>,
    menu_bar: Option<Entity<AppMenuBar>>,
    shell_selected: bool,
}

impl Workspace {
    pub fn new(scene: Scene, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let code = match scene {
            Scene::Finished => WELCOME,
            Scene::Error => DIVIDE,
        };
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("python")
                .line_number(true)
                .indent_guides(false)
                .tab_size(TabSize {
                    tab_size: 4,
                    hard_tabs: false,
                })
                .default_value(code)
        });
        let error_line = (scene == Scene::Error).then(|| {
            editor.update(cx, |state, cx| {
                state.create_line_decorations_collection(Rc::new(ErrorLine), cx)
            })
        });
        Self {
            scene,
            editor,
            _error_line: error_line,
            menu_bar: (!cfg!(target_os = "macos")).then(|| AppMenuBar::new(cx)),
            shell_selected: false,
        }
    }

    fn title_bar(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let left = h_flex()
            .h_full()
            .items_center()
            // macOS: the traffic lights sit here, and the menus live in the
            // global menu bar, so the band shows the file name instead.
            .when(cfg!(target_os = "macos"), |this| {
                this.pl(px(72.))
                    .text_size(px(BODY))
                    .text_color(theme.muted_foreground)
                    .child("untitled.py")
            })
            .when_some(self.menu_bar.clone(), |this, bar| this.child(bar));

        // Run and the theme button belong to the code, so they end where the
        // editor column ends, not at the window's edge.
        let actions = h_flex()
            .h_full()
            .items_center()
            .gap(px(6.))
            .pr(px(8.))
            .child(icon_button("theme", IconName::Palette, false, cx))
            .child(run_button(cx));

        // The window buttons (Windows, Linux) already fill part of the band over
        // the side panel; the rest stays empty so the actions line up.
        let controls = if cfg!(target_os = "macos") {
            px(0.)
        } else {
            TITLE_BAR_HEIGHT * 3.
        };
        let over_side_panel = (side_panel_width() - controls).max(px(0.));

        TitleBar::new().child(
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

    fn file_tabs(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let tab = h_flex()
            .id("tab-untitled")
            .h(px(24.))
            .px(px(8.))
            .gap(px(6.))
            .items_center()
            .rounded(px(7.))
            .bg(theme.tab_active)
            .shadow_xs()
            .border_1()
            .border_color(theme.border)
            .text_size(px(LABEL))
            .text_color(theme.tab_active_foreground)
            .child(
                Icon::new(IconName::FileCode)
                    .size(px(13.))
                    .text_color(theme.muted_foreground),
            )
            .child("untitled.py")
            .child(
                Icon::new(IconName::X)
                    .size(px(12.))
                    .text_color(theme.muted_foreground),
            );
        h_flex()
            .h(px(34.))
            .flex_shrink_0()
            .px(px(6.))
            .items_center()
            .bg(theme.tab_bar)
            .border_b_1()
            .border_color(theme.border)
            .child(tab)
    }

    fn output_panel(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let header = h_flex()
            .h(px(32.))
            .flex_shrink_0()
            .px(px(8.))
            .gap(px(8.))
            .items_center()
            .justify_between()
            .bg(theme.title_bar)
            .border_y_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .gap(px(8.))
                    .items_center()
                    .child(
                        Icon::new(IconName::SquareTerminal)
                            .size(px(14.))
                            .text_color(theme.muted_foreground),
                    )
                    .child(segmented(
                        ["Output", "Shell"],
                        usize::from(self.shell_selected),
                        cx,
                    )),
            )
            .child(icon_button("clear", IconName::Eraser, false, cx));

        let mono = theme.mono_font_family.clone();
        let muted = theme.muted_foreground;
        let answer = theme.success;
        let error = theme.danger;
        let line = |parts: Vec<(SharedString, Option<Hsla>)>| {
            h_flex().children(parts.into_iter().map(|(text, color)| {
                div()
                    .whitespace_nowrap()
                    .when_some(color, |this, color| this.text_color(color))
                    .child(text)
            }))
        };
        let body = match self.scene {
            Scene::Finished => v_flex()
                .child(line(vec![("Hello, Alex! 👋".into(), None)]))
                .child(line(vec![
                    ("How old are you? ".into(), None),
                    ("13".into(), Some(answer)),
                ]))
                .child(line(vec![("Next year you will be 14".into(), None)]))
                .child(div().h(px(10.)))
                .child(line(vec![("✓ Finished in 53.87 s".into(), Some(muted))])),
            Scene::Error => v_flex()
                .child(line(vec![("    print(10 / 0)".into(), Some(error))]))
                .child(line(vec![("          ~~~^~~".into(), Some(error))]))
                .child(line(vec![(
                    "ZeroDivisionError: division by zero".into(),
                    Some(error),
                )]))
                .child(div().h(px(10.)))
                .child(line(vec![(
                    "✗ Exited with code 1 after 0.05 s".into(),
                    Some(muted),
                )])),
        };

        v_flex().h(px(190.)).flex_shrink_0().child(header).child(
            div()
                .flex_1()
                .px(px(12.))
                .py(px(8.))
                .bg(theme.background)
                .font_family(mono)
                .text_size(px(14.))
                .line_height(px(22.))
                .child(body),
        )
    }

    fn assistant(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let rail = v_flex()
            .w(px(RAIL_WIDTH))
            .h_full()
            .flex_shrink_0()
            .justify_start()
            .pt(px(6.))
            .items_center()
            .bg(theme.title_bar)
            .border_l_1()
            .border_color(theme.border)
            .child(icon_button("assistant", IconName::Lightbulb, true, cx));

        let header = h_flex()
            .h(px(34.))
            .px(px(12.))
            .gap(px(8.))
            .items_center()
            .border_b_1()
            .border_color(theme.border)
            .text_size(px(BODY))
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                Icon::new(IconName::Lightbulb)
                    .size(px(14.))
                    .text_color(theme.muted_foreground),
            )
            .child("Assistant");

        let content = match self.scene {
            Scene::Finished => self.all_good(cx).into_any_element(),
            Scene::Error => self.explanation(cx).into_any_element(),
        };

        h_flex().h_full().flex_shrink_0().child(rail).child(
            v_flex()
                .w(px(PANEL_WIDTH))
                .h_full()
                .bg(theme.sidebar)
                .border_l_1()
                .border_color(theme.border)
                .child(header)
                .child(div().flex_1().p(px(14.)).child(content)),
        )
    }

    fn all_good(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        h_flex()
            .gap(px(10.))
            .items_start()
            .child(
                Icon::new(IconName::CircleCheck)
                    .size(px(18.))
                    .text_color(theme.success),
            )
            .child(
                v_flex()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("No errors. Nice work!"),
                    )
                    .child(
                        div()
                            .text_size(px(LABEL))
                            .text_color(theme.muted_foreground)
                            .child("Change something and run it again to experiment."),
                    ),
            )
    }

    fn explanation(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let step = |n: usize, body: AnyElement| {
            h_flex()
                .gap(px(8.))
                .items_start()
                .child(
                    div()
                        .size(px(18.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(theme.primary.opacity(0.14))
                        .text_color(theme.primary)
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(n.to_string()),
                )
                .child(div().flex_1().text_size(px(LABEL)).child(body))
        };
        let code = |text: &'static str| {
            div()
                .px(px(4.))
                .rounded(px(4.))
                .bg(theme.muted)
                .font_family(theme.mono_font_family.clone())
                .text_size(px(11.5))
                .child(text)
        };

        v_flex()
            .gap(px(12.))
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(chip(
                        "ZeroDivisionError",
                        theme.danger,
                        theme.danger_foreground,
                    ))
                    .child(
                        div()
                            .px(px(8.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .rounded_full()
                            .border_1()
                            .border_color(theme.input)
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .child("Line 1"),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(TITLE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Dividing by zero"),
                    )
                    .child(
                        div()
                            .text_size(px(LABEL))
                            .text_color(muted)
                            .child("Maths doesn't allow dividing by 0, so Python stops."),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("How to fix it"),
                    )
                    .child(step(
                        1,
                        h_flex()
                            .flex_wrap()
                            .gap(px(3.))
                            .child("Check the value after")
                            .child(code("/"))
                            .child("or")
                            .child(code("//"))
                            .child("before dividing:")
                            .child(code("if count != 0:"))
                            .into_any_element(),
                    ))
                    .child(step(
                        2,
                        h_flex()
                            .flex_wrap()
                            .gap(px(3.))
                            .child("An average of an empty list divides by")
                            .child(code("len([])"))
                            .child(", which is 0.")
                            .into_any_element(),
                    )),
            )
            .child(
                div()
                    .text_size(px(LABEL))
                    .text_color(theme.link)
                    .child("Learn more: ZeroDivisionError in the Python documentation ↗"),
            )
            .child(
                h_flex()
                    .h(px(30.))
                    .px(px(10.))
                    .gap(px(6.))
                    .items_center()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(theme.border)
                    .text_size(px(LABEL))
                    .text_color(muted)
                    .child(Icon::new(IconName::ChevronRight).size(px(12.)))
                    .child("Python's original message"),
            )
            .child(div().h(px(1.)).bg(theme.border))
            .child(
                v_flex()
                    .gap(px(6.))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .items_center()
                                    .text_size(px(BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(Icon::new(IconName::GraduationCap).size(px(14.)))
                                    .child("Local tutor"),
                            )
                            .child(
                                Icon::new(IconName::RefreshCw)
                                    .size(px(13.))
                                    .text_color(muted),
                            ),
                    )
                    .child(div().text_size(px(LABEL)).text_color(muted).child(
                        "Want a longer explanation? Install Ollama and download a small \
                         coding model. It runs on your computer, and your code never leaves it.",
                    )),
            )
    }

    fn status_bar(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let (dot, state, position) = match self.scene {
            Scene::Finished => (theme.success, "Finished", "1:1"),
            Scene::Error => (theme.danger, "Error", "2:1"),
        };
        let item = |text: &'static str| div().child(text);
        h_flex()
            .h(px(26.))
            .flex_shrink_0()
            .px(px(10.))
            .justify_between()
            .items_center()
            .bg(theme.status_bar)
            .border_t_1()
            .border_color(theme.border)
            .text_size(px(11.5))
            .text_color(theme.muted_foreground)
            .child(
                h_flex()
                    .gap(px(14.))
                    .items_center()
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .items_center()
                            .child(div().size(px(7.)).rounded_full().bg(dot))
                            .child(state),
                    )
                    .child(item("Python 3.14.6")),
            )
            .child(
                h_flex()
                    .gap(px(14.))
                    .items_center()
                    .child(position)
                    .child(item("Spaces: 4"))
                    .child(item("UTF-8"))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(Icon::new(IconName::Minus).size(px(12.)))
                            .child("15px")
                            .child(Icon::new(IconName::Plus).size(px(12.))),
                    ),
            )
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let editor_column = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.file_tabs(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(Editor::new(&self.editor).h_full().bordered(false)),
            )
            .child(self.output_panel(cx));

        let mut root = v_flex();
        // Learners must see `!=` and `<=` as typed, never as joined symbols.
        root.text_style().font_features = Some(FontFeatures::disable_ligatures());
        root.size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .child(self.title_bar(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(editor_column)
                    .child(self.assistant(cx)),
            )
            .child(self.status_bar(cx))
    }
}

/// The blue capsule that runs the program: the one primary action on screen.
fn run_button(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    h_flex()
        .id("run")
        .h(px(26.))
        .px(px(12.))
        .gap(px(5.))
        .items_center()
        .rounded_full()
        .bg(theme.primary)
        .hover(|this| this.bg(theme.primary_hover))
        .text_color(theme.primary_foreground)
        .text_size(px(BODY))
        .font_weight(FontWeight::SEMIBOLD)
        .shadow_xs()
        .cursor_pointer()
        .child(Icon::new(IconName::Play).size(px(11.)))
        .child("Run")
}

/// A quiet square icon button; `selected` tints it with the accent.
fn icon_button(id: &'static str, icon: IconName, selected: bool, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .id(id)
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.))
        .cursor_pointer()
        .when(selected, |this| this.bg(theme.primary.opacity(0.16)))
        .when(!selected, |this| {
            this.hover(|this| this.bg(theme.secondary_hover))
        })
        .child(Icon::new(icon).size(px(15.)).text_color(if selected {
            theme.primary
        } else {
            theme.muted_foreground
        }))
}

/// Two or more choices in one rounded track, the chosen one raised.
fn segmented<const N: usize>(
    labels: [&'static str; N],
    selected: usize,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    h_flex()
        .p(px(2.))
        .gap(px(2.))
        .rounded(px(8.))
        .bg(theme.tab_bar_segmented)
        .children(labels.into_iter().enumerate().map(|(index, label)| {
            let chosen = index == selected;
            div()
                .h(px(22.))
                .px(px(10.))
                .flex()
                .items_center()
                .rounded(px(6.))
                .text_size(px(LABEL))
                .font_weight(FontWeight::MEDIUM)
                .when(chosen, |this| {
                    this.bg(theme.background)
                        .shadow_xs()
                        .text_color(theme.foreground)
                })
                .when(!chosen, |this| this.text_color(theme.muted_foreground))
                .child(label)
        }))
}

fn chip(text: &'static str, background: Hsla, foreground: Hsla) -> impl IntoElement {
    div()
        .h(px(20.))
        .px(px(8.))
        .flex()
        .items_center()
        .rounded_full()
        .bg(background)
        .text_color(foreground)
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}
