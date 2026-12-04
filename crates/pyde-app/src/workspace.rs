//! The main window: the title band, the file tabs, the editor with Output and
//! Shell below it, the views on the right, and the status bar.
//!
//! The layout is the one in `docs/DESIGN.md`. Panels that later phases fill
//! in (running, the Assistant's explanations) show a calm empty state now.

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Editor, EditorState, TabSize};
use gpui_kit::component::menu::{AppMenuBar, DropdownMenu as _};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _, TitleBar, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use pyde_core::theme::Mode;

use crate::actions::*;
use crate::components::{
    BODY, LABEL, SMALL, empty_state, icon_button, rail_button, run_button, segmented, u,
};
use crate::{appearance, dialogs, platform};

/// The program a new learner sees first, as on `main`.
pub const WELCOME: &str = "\
# Welcome to PyDE!
# Press F5 (or the Run button) to run this program.

name = input(\"What is your name? \")
print(f\"Hello, {name}! 👋\")

age = input(\"How old are you? \")
print(\"Next year you will be\", int(age) + 1)
";

/// The views' icon rail and the open view to its right.
const RAIL_WIDTH: f32 = 40.;
const PANEL_WIDTH: f32 = 272.;
const OUTPUT_HEIGHT: f32 = 190.;

/// What the status bar says about Python.
#[derive(Clone, Debug, PartialEq)]
enum PythonState {
    Looking,
    Found(String),
    Missing,
}

pub struct Workspace {
    editor: Entity<EditorState>,
    menu_bar: Option<Entity<AppMenuBar>>,
    assistant_open: bool,
    shell_selected: bool,
    python: PythonState,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tab_size = appearance::settings(cx).tab_size as usize;
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("python")
                .line_number(true)
                .indent_guides(false)
                .tab_size(TabSize {
                    tab_size,
                    hard_tabs: false,
                })
                .searchable(true)
                .default_value(WELCOME)
        });
        editor.read(cx).focus_handle(cx).focus(window, cx);
        window.set_window_title("untitled.py — PyDE");

        let subscriptions = vec![
            // The status bar shows the cursor, so it follows the editor.
            cx.observe(&editor, |_, _, cx| cx.notify()),
            // "Same as my computer" switches the moment the computer does.
            cx.observe_window_appearance(window, |_, _, cx| appearance::follow_system(cx)),
        ];

        let mut workspace = Self {
            editor,
            menu_bar: platform::menus_in_title_bar().then(|| AppMenuBar::new(cx)),
            assistant_open: true,
            shell_selected: false,
            python: PythonState::Looking,
            _subscriptions: subscriptions,
        };
        workspace.find_python(cx);
        workspace
    }

    /// Whether the Assistant is open beside the editor.
    pub fn assistant_open(&self) -> bool {
        self.assistant_open
    }

    /// The editor of the open file.
    pub fn editor(&self) -> &Entity<EditorState> {
        &self.editor
    }

    /// Looks for Python away from the interface, because it starts a process.
    fn find_python(&mut self, cx: &mut Context<Self>) {
        let preferred = appearance::settings(cx).python_path.clone();
        let search = cx.background_spawn(async move {
            let preferred = (!preferred.trim().is_empty()).then_some(preferred);
            pyde_core::python::find_python(preferred.as_deref())
        });
        cx.spawn(async move |this, cx| {
            let found = search.await;
            this.update(cx, |this, cx| {
                this.python = match found {
                    Ok(info) => PythonState::Found(info.version),
                    Err(_) => PythonState::Missing,
                };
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
        let left = h_flex()
            .h_full()
            .items_center()
            // macOS: the traffic lights sit here and the menus are in the
            // system menu bar, so the band shows the file name instead.
            .when(!platform::menus_in_title_bar(), |this| {
                this.pl(platform::title_bar_leading_inset())
                    .text_size(u(BODY))
                    .text_color(theme.muted_foreground)
                    .child("untitled.py")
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

    fn file_tabs(&self, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let tab = h_flex()
            .id("tab-untitled")
            .h(u(24.))
            .px(u(8.))
            .gap(u(6.))
            .items_center()
            .rounded(u(7.))
            .bg(theme.tab_active)
            .shadow_xs()
            .border_1()
            .border_color(theme.border)
            .text_size(u(LABEL))
            .text_color(theme.tab_active_foreground)
            .child(
                Icon::new(IconName::FileCode)
                    .size(u(13.))
                    .text_color(theme.muted_foreground),
            )
            .child("untitled.py")
            .child(
                Button::new("close-untitled")
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(IconName::X).size(u(12.)))
                    .tooltip("Close File")
                    .disabled(true),
            );
        h_flex()
            .h(u(34.))
            .flex_shrink_0()
            .px(u(6.))
            .items_center()
            .bg(theme.tab_bar)
            .border_b_1()
            .border_color(theme.border)
            .child(tab)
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
        let cursor = self.editor.read(cx).cursor_position();
        let (dot, python) = match &self.python {
            PythonState::Looking => (theme.muted_foreground, "Looking for Python…".to_string()),
            PythonState::Found(version) => (theme.success, format!("Python {version}")),
            PythonState::Missing => (theme.danger, "Python not found".to_string()),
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
                    .child(python),
            )
            .child(
                h_flex()
                    .gap(u(14.))
                    .items_center()
                    .child(format!(
                        "Ln {}, Col {}",
                        cursor.line + 1,
                        cursor.character + 1
                    ))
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
        self.editor.read(cx).focus_handle(cx).focus(window, cx);
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .on_action(|_: &About, window, cx| dialogs::about(window, cx))
            .on_action(|_: &OpenSettings, window, cx| dialogs::settings(window, cx))
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .on_action(|_: &ToggleFullScreen, window, _| window.toggle_fullscreen())
            .on_action(|_: &Minimize, window, _| window.minimize_window())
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
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn the_welcome_program_is_valid_python() {
        let parsed = pyde_core::syntax::Parsed::parse(WELCOME).expect("parses");
        assert!(parsed.syntax_diagnostics().is_empty());
        assert!(parsed.name_diagnostics().is_empty());
    }
}
