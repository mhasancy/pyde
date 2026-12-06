//! The settings, grouped the way a learner thinks of them.
//!
//! The same form serves both systems. On macOS it sits in its own Settings
//! window and every change applies at once. On Windows and Linux it sits in
//! the Options dialog, and nothing changes until OK.

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _, TitleBar, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use pyde_core::settings::{FONT_SIZES, Settings, TAB_SIZES, UI_SCALES};
use pyde_core::theme::Mode;

use crate::appearance::{self, step_text_size};
use crate::components::{BODY, LABEL, Motion, SMALL, SMALL_ICON, label_button, segmented, u};
use crate::field::field;
use crate::platform;
use gpui_kit::component::scroll::ScrollableElement as _;

const THEMES: [Mode; 3] = [Mode::Light, Mode::Dark, Mode::System];

/// What the Test button found out about the Python path.
#[derive(Clone, Debug, PartialEq)]
enum PythonCheck {
    Checking,
    Works(String),
    Fails(String),
}

pub struct SettingsForm {
    draft: Settings,
    apply_at_once: bool,
    python_path: Entity<InputState>,
    local_model: Entity<InputState>,
    python_check: Option<PythonCheck>,
    python_request: u64,
    _subscriptions: Vec<Subscription>,
}

impl SettingsForm {
    pub fn new(
        draft: Settings,
        apply_at_once: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let python_path = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Find automatically")
                .default_value(draft.python_path.clone())
        });
        let local_model = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("e.g. qwen2.5-coder")
                .default_value(draft.local_model.clone())
        });
        let subscriptions = vec![
            cx.subscribe(&python_path, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let text = input.read(cx).value().to_string();
                    this.python_check = None;
                    this.python_request += 1;
                    this.edit(cx, |settings| settings.python_path = text);
                }
            }),
            cx.subscribe(&local_model, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let text = input.read(cx).value().to_string();
                    this.edit(cx, |settings| settings.local_model = text);
                }
            }),
        ];
        Self {
            draft,
            apply_at_once,
            python_path,
            local_model,
            python_check: None,
            python_request: 0,
            _subscriptions: subscriptions,
        }
    }

    /// The settings as the form shows them now.
    pub fn draft(&self) -> &Settings {
        &self.draft
    }

    fn edit(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Settings)) {
        change(&mut self.draft);
        self.draft = self.draft.clone().sanitized();
        if self.apply_at_once {
            appearance::replace(self.draft.clone(), cx);
        }
        cx.notify();
    }

    /// Asks the chosen Python for its version, away from the interface.
    fn test_python(&mut self, cx: &mut Context<Self>) {
        let path = self.draft.python_path.trim().to_string();
        self.python_request += 1;
        let request = self.python_request;
        self.python_check = Some(PythonCheck::Checking);
        cx.notify();
        let search = cx.background_spawn(async move {
            let preferred = (!path.is_empty()).then_some(path);
            pyde_core::python::find_python(preferred.as_deref())
        });
        cx.spawn(async move |this, cx| {
            let result = search.await;
            this.update(cx, |this, cx| {
                if this.python_request != request {
                    return;
                }
                this.python_check = Some(match result {
                    Ok(info) => PythonCheck::Works(info.version),
                    Err(problem) => PythonCheck::Fails(problem),
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A setter for one setting, for a control's click handler.
    fn setter<T: 'static>(
        &self,
        cx: &Context<Self>,
        apply: impl Fn(&mut Settings, T) + 'static,
    ) -> impl Fn(T, &mut Window, &mut App) + 'static {
        let this = cx.entity().downgrade();
        let apply = std::rc::Rc::new(apply);
        move |value, _, cx| {
            let apply = apply.clone();
            this.update(cx, |this, cx| this.edit(cx, |s| apply(s, value)))
                .ok();
        }
    }
}

/// One setting: its name and a short note on the left, its control on the right.
fn row<C: IntoElement>(
    title: &'static str,
    note: Option<&'static str>,
    control: C,
    cx: &App,
) -> impl IntoElement + use<C> {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .min_h(u(48.))
        .flex_wrap()
        .gap_y(u(6.))
        .py(u(10.))
        .px(u(14.))
        .gap_x(u(12.))
        .justify_between()
        .items_center()
        .child(
            v_flex()
                .flex_grow(1.)
                .flex_basis(u(154.))
                .min_w_0()
                .gap(u(2.))
                .child(
                    div()
                        .text_size(u(BODY))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .when_some(note, |this, note| {
                    this.child(
                        div()
                            .text_size(u(SMALL))
                            .text_color(theme.muted_foreground)
                            .child(note),
                    )
                }),
        )
        .child(div().min_w_0().max_w(relative(1.)).child(control))
}

/// A titled box of settings, with thin lines between the rows.
fn group(title: &'static str, rows: Vec<AnyElement>, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let count = rows.len();
    v_flex()
        .gap(u(6.))
        .child(
            div()
                .px(u(4.))
                .text_size(u(LABEL))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.muted_foreground)
                .child(title),
        )
        .child(
            v_flex()
                .rounded(u(8.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.group_box)
                .children(rows.into_iter().enumerate().map(|(index, row)| {
                    div()
                        .when(index + 1 < count, |this| {
                            this.border_b_1().border_color(theme.border)
                        })
                        .child(row)
                })),
        )
}

impl Render for SettingsForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draft = self.draft.clone();

        let theme_choice = segmented(
            "setting-theme",
            &["Light", "Dark", "Same as my computer"],
            THEMES
                .iter()
                .position(|mode| *mode == draft.theme)
                .unwrap_or(2),
            self.setter(cx, |s, index: usize| s.theme = THEMES[index]),
            cx,
        );
        let scale_labels: Vec<&'static str> = UI_SCALES
            .iter()
            .map(|scale| match scale {
                100 => "100%",
                125 => "125%",
                150 => "150%",
                175 => "175%",
                _ => "200%",
            })
            .collect();
        let scale_choice = segmented(
            "setting-scale",
            &scale_labels,
            UI_SCALES
                .iter()
                .position(|scale| *scale == draft.ui_scale)
                .unwrap_or(0),
            self.setter(cx, |s, index: usize| s.ui_scale = UI_SCALES[index]),
            cx,
        );
        let tab_labels = ["2", "4", "8"];
        let tab_choice = segmented(
            "setting-tabs",
            &tab_labels,
            TAB_SIZES
                .iter()
                .position(|size| *size == draft.tab_size)
                .unwrap_or(1),
            self.setter(cx, |s, index: usize| s.tab_size = TAB_SIZES[index]),
            cx,
        );

        let smaller = self.setter(cx, |s, (): ()| {
            s.font_size = step_text_size(s.font_size, false)
        });
        let bigger = self.setter(cx, |s, (): ()| {
            s.font_size = step_text_size(s.font_size, true)
        });
        let text_size = h_flex()
            .gap(u(6.))
            .items_center()
            .child(
                Motion::new("setting-text-smaller")
                    .small()
                    .icon(Icon::new(IconName::Minus).size(u(SMALL_ICON)))
                    .accessibility_label("Smaller text")
                    .tooltip("Smaller")
                    .disabled(draft.font_size <= FONT_SIZES.0)
                    .on_click(move |_, window, cx| smaller((), window, cx)),
            )
            .child(
                div()
                    .w(u(44.))
                    .text_center()
                    .text_size(u(BODY))
                    .child(format!("{} px", draft.font_size)),
            )
            .child(
                Motion::new("setting-text-bigger")
                    .small()
                    .icon(Icon::new(IconName::Plus).size(u(SMALL_ICON)))
                    .accessibility_label("Bigger text")
                    .tooltip("Bigger")
                    .disabled(draft.font_size >= FONT_SIZES.1)
                    .on_click(move |_, window, cx| bigger((), window, cx)),
            );

        let live = self.setter(cx, |s, on: bool| s.live_check = on);
        let live_check = Switch::new("setting-live-check")
            .accessibility_label("Underline mistakes while I type")
            .checked(draft.live_check)
            .on_click(move |on, window, cx| live(*on, window, cx));

        let python = h_flex()
            .gap(u(6.))
            .items_center()
            .child(
                div()
                    .w(u(190.))
                    .max_w(relative(0.72))
                    .min_w_0()
                    .child(field(
                        "setting-python-path",
                        &self.python_path,
                        "Path to Python",
                    )),
            )
            .child(
                label_button("setting-python-test", "Test")
                    .loading(self.python_check == Some(PythonCheck::Checking))
                    .on_click(cx.listener(|this, _, _, cx| this.test_python(cx))),
            );
        let theme = cx.theme();
        let python_result = self.python_check.as_ref().and_then(|check| match check {
            PythonCheck::Checking => None,
            PythonCheck::Works(version) => Some((
                theme.success,
                format!("Python {version} answered. PyDE will use it."),
            )),
            PythonCheck::Fails(problem) => Some((theme.danger, problem.clone())),
        });

        let model = div().w(u(190.)).max_w(relative(1.)).child(field(
            "setting-local-model",
            &self.local_model,
            "Local tutor model",
        ));

        v_flex()
            .id("settings-form")
            .gap(u(18.))
            .child(group(
                "Appearance",
                vec![
                    row("Theme", None, theme_choice, cx).into_any_element(),
                    row(
                        "Interface size",
                        Some("Makes the whole window bigger or smaller."),
                        scale_choice,
                        cx,
                    )
                    .into_any_element(),
                    row(
                        "Text size",
                        Some("The code, the output and the shell."),
                        text_size,
                        cx,
                    )
                    .into_any_element(),
                ],
                cx,
            ))
            .child(group(
                "Editor",
                vec![
                    row("Spaces per indent", None, tab_choice, cx).into_any_element(),
                    row(
                        "Underline mistakes while I type",
                        Some("Shows problems before you run the program."),
                        live_check,
                        cx,
                    )
                    .into_any_element(),
                ],
                cx,
            ))
            .child(group(
                "Python",
                vec![row("Path to Python", None, python, cx).into_any_element()]
                    .into_iter()
                    .chain(python_result.map(|(colour, text)| {
                        div()
                            .px(u(14.))
                            .py(u(8.))
                            .text_size(u(SMALL))
                            .text_color(colour)
                            .child(text)
                            .into_any_element()
                    }))
                    .collect(),
                cx,
            ))
            .child(group(
                "Local tutor",
                vec![
                    row(
                        "Model",
                        Some("A model from Ollama for longer explanations. Leave empty for none."),
                        model,
                        cx,
                    )
                    .into_any_element(),
                ],
                cx,
            ))
    }
}

/// The macOS Settings window, which holds the form in its own window.
pub struct SettingsWindow {
    form: Entity<SettingsForm>,
}

impl Render for SettingsWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .child(
                TitleBar::new().child(
                    h_flex()
                        .flex_1()
                        .justify_center()
                        .text_size(u(BODY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(platform::settings_title()),
                ),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .p(u(20.))
                    .child(self.form.clone())
                    .overflow_y_scrollbar(),
            )
    }
}

/// The one open Settings window, so a second click brings it forward.
struct OpenSettingsWindow(WindowHandle<gpui_kit::base::Root>);

impl Global for OpenSettingsWindow {}

/// Opens the Settings window, or brings it forward if it is open.
pub fn open_window(cx: &mut App) {
    if let Some(open) = cx.try_global::<OpenSettingsWindow>() {
        let handle = open.0;
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            return;
        }
    }
    let options = platform::settings_window_options(cx);
    let opened = gpui_kit::open_window(options, cx, |window, cx| {
        let draft = appearance::settings(cx).clone();
        let form = cx.new(|cx| SettingsForm::new(draft, true, window, cx));
        cx.new(|_| SettingsWindow { form })
    });
    match opened {
        Ok((handle, _)) => {
            if let Some(handle) = handle.downcast::<gpui_kit::base::Root>() {
                cx.set_global(OpenSettingsWindow(handle));
            }
        }
        Err(error) => eprintln!("PyDE could not open the Settings window: {error}"),
    }
}
