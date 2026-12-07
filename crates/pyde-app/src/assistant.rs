//! The Assistant panel: what went wrong, in plain words, and what to do next.
//!
//! The explanation itself comes from `pyde_core::explain`. The local tutor is
//! optional: it is asked only when the learner presses its button, and only
//! a model on the learner's own computer is used.

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use pyde_core::ai::LocalModelStatus;
use pyde_core::explain::Explanation;

use crate::components::{
    BODY, ICON, LABEL, Motion, SMALL_ICON, TITLE, chip, empty_state, readable, u,
};
use crate::motion::reveal;
use crate::platform;
use crate::workspace::Workspace;

/// What the Assistant shows.
pub enum Advice {
    /// Nothing has run yet, or the last run was stopped.
    Idle,
    Running,
    /// The last run finished without an error.
    AllGood,
    Explained(Box<Explained>),
}

/// An explained error, and the tutor's part in it.
pub struct Explained {
    pub explanation: Explanation,
    /// The program as it was run, for the tutor.
    source: String,
    pub show_original: bool,
    pub tutor: Tutor,
}

/// Where the local tutor is.
#[derive(Clone, Debug, PartialEq)]
pub enum Tutor {
    /// Looking for Ollama.
    Checking,
    /// Ollama is not running on this computer.
    NotInstalled,
    /// Ollama runs, but no model of it is chosen in the settings.
    NoModel,
    Ready,
    Asking,
    Answer(String),
    Failed(String),
}

impl Explained {
    pub fn new(explanation: Explanation, source: String) -> Self {
        Self {
            explanation,
            source,
            show_original: false,
            tutor: Tutor::Checking,
        }
    }

    /// Takes in what the search for the tutor found.
    pub fn tutor_status(&mut self, status: LocalModelStatus, model: &str) {
        if matches!(self.tutor, Tutor::Asking | Tutor::Answer(_)) {
            return;
        }
        self.tutor = if !status.available {
            Tutor::NotInstalled
        } else if model.is_empty() || !status.models.iter().any(|name| name == model) {
            Tutor::NoModel
        } else {
            Tutor::Ready
        };
    }

    /// The question for the tutor, when it can be asked now.
    pub fn start_asking(&mut self) -> Option<String> {
        if !matches!(
            self.tutor,
            Tutor::Ready | Tutor::Failed(_) | Tutor::Answer(_)
        ) {
            return None;
        }
        self.tutor = Tutor::Asking;
        let explanation = &self.explanation;
        Some(pyde_core::ai::prompt(
            &self.source,
            &explanation.error_type,
            &explanation.message,
            explanation.line,
        ))
    }

    pub fn tutor_answered(&mut self, answer: Result<String, String>) {
        self.tutor = match answer {
            Ok(text) if !text.trim().is_empty() => Tutor::Answer(text),
            Ok(_) => Tutor::Failed("The tutor gave no answer. Try again.".into()),
            Err(error) => Tutor::Failed(error),
        };
    }
}

/// The panel's content for what the Assistant has to say. `asks` is true
/// while the running program waits for an answer.
pub fn content(advice: &Advice, asks: bool, cx: &mut Context<Workspace>) -> AnyElement {
    // Each new state eases in: a run starting, an error explained.
    let key: SharedString = match advice {
        Advice::Idle => "assistant-idle".into(),
        Advice::Running if asks => "assistant-asks".into(),
        Advice::Running => "assistant-running".into(),
        Advice::AllGood => "assistant-good".into(),
        Advice::Explained(explained) => format!(
            "assistant-{}-{:?}",
            explained.explanation.error_type, explained.explanation.line
        )
        .into(),
    };
    let state = match advice {
        Advice::Idle => empty_state(
            "Run your program",
            "If Python finds a problem, you’ll see what happened and how to fix it here.",
            cx,
        )
        .into_any_element(),
        Advice::Running if asks => running(
            "Your program needs an answer",
            "Type in the answer box under Output, then press Enter.",
            cx,
        )
        .into_any_element(),
        Advice::Running => running(
            "Your program is running",
            "If it stops with an error, you will see here what went wrong and how to fix it.",
            cx,
        )
        .into_any_element(),
        Advice::AllGood => all_good(cx).into_any_element(),
        Advice::Explained(explained) => explanation(explained, cx).into_any_element(),
    };
    reveal(key, state).into_any_element()
}

/// The running state. The spinner turns, so it never looks stuck, and stands
/// still when the system asks for less motion.
fn running(title: &'static str, hint: &'static str, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    h_flex()
        .gap(u(10.))
        .items_start()
        .child(
            // The same box as the other states' icons, so the words line up.
            div()
                .size(u(ICON))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Spinner::new()
                        .icon(Icon::new(IconName::LoaderCircle))
                        .color(theme.primary),
                ),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(u(2.))
                .child(
                    readable("running-title", title)
                        .text_size(u(BODY))
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    readable("running-hint", hint)
                        .text_size(u(LABEL))
                        .text_color(theme.muted_foreground),
                ),
        )
}

fn all_good(cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    h_flex()
        .gap(u(10.))
        .items_start()
        .child(
            Icon::new(IconName::CircleCheck)
                .size(u(ICON))
                .text_color(theme.success),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(u(2.))
                .child(
                    readable("finished-title", "Your program finished")
                        .text_size(u(BODY))
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    readable(
                        "finished-hint",
                        "Change something and run it again to experiment.",
                    )
                    .text_size(u(LABEL))
                    .text_color(theme.muted_foreground),
                ),
        )
}

/// Text with `code` in it, as the explanations write it.
fn prose(id: impl Into<ElementId>, text: &str) -> TextView {
    TextView::markdown(id, text.to_string())
        .selectable(true)
        .text_size(u(BODY))
        .line_height(u(21.))
}

fn explanation(explained: &Explained, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    let toggle_original = cx.listener(|this, _, _, cx| {
        if let crate::assistant::Advice::Explained(explained) = &mut this.advice {
            explained.show_original = !explained.show_original;
            cx.notify();
        }
    });
    let tutor = tutor_section(&explained.tutor, cx);
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let found = &explained.explanation;

    let step = |number: usize, text: &str| {
        h_flex()
            .gap(u(8.))
            .items_start()
            .child(
                div()
                    .size(u(18.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(theme.primary.opacity(0.14))
                    .text_color(theme.primary)
                    .text_size(u(crate::components::SMALL))
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(number.to_string()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(prose(("step", number), text)),
            )
    };
    let code_block = |text: &str| {
        div()
            .px(u(8.))
            .py(u(6.))
            .rounded(u(6.))
            .bg(theme.muted)
            .font_family(theme.mono_font_family.clone())
            .text_size(u(LABEL))
            .whitespace_normal()
            .child(text.to_string())
    };

    let header = h_flex()
        .gap(u(6.))
        .flex_wrap()
        .child(chip(
            found.error_type.clone(),
            theme.danger,
            theme.danger_foreground,
        ))
        .when_some(found.line, |this, line| {
            this.child(
                div()
                    .px(u(8.))
                    .h(u(20.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .border_1()
                    .border_color(theme.input)
                    .text_size(u(crate::components::SMALL))
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!("Line {line}")),
            )
        });

    let headline = v_flex()
        .gap(u(4.))
        .child(
            // The titles name code too, such as `print`, so they are read as
            // markdown like the rest; plain text would show the backticks.
            div().font_weight(FontWeight::SEMIBOLD).child(
                TextView::markdown("title", found.title.to_string())
                    .selectable(true)
                    .text_size(u(TITLE)),
            ),
        )
        .child(
            div()
                .text_color(muted)
                .child(prose("summary", &found.summary)),
        );

    let steps = (!found.steps.is_empty()).then(|| {
        v_flex()
            .gap(u(8.))
            .child(
                div()
                    .text_size(u(BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("How to fix it"),
            )
            .children(
                found
                    .steps
                    .iter()
                    .enumerate()
                    .map(|(index, text)| step(index + 1, text)),
            )
    });

    let example = found.example.as_ref().map(|example| {
        v_flex()
            .gap(u(4.))
            .text_size(u(LABEL))
            .child(div().text_color(muted).child("Instead of this:"))
            .child(code_block(&example.wrong))
            .child(div().text_color(muted).child("write this:"))
            .child(code_block(&example.right))
    });

    let learn_more = found.learn_more.as_ref().map(|link| {
        let url = link.url.clone();
        let label: SharedString = format!("Learn more: {}", link.label).into();
        // A label on a button stays on one line and is cut off in the narrow
        // panel, so the words are a child that wraps.
        Button::new("learn-more")
            .link()
            .small()
            .w_full()
            .h_auto()
            .justify_start()
            .accessibility_label(label.clone())
            .child(
                // The icon follows the words, not the panel's far edge.
                h_flex()
                    .max_w_full()
                    .gap(u(4.))
                    .items_start()
                    .child(div().min_w_0().whitespace_normal().text_left().child(label))
                    .child(
                        Icon::new(IconName::ExternalLink)
                            .size(u(SMALL_ICON))
                            .flex_shrink_0()
                            .mt(u(2.)),
                    ),
            )
            .on_click(move |_, _, cx| cx.open_url(&url))
    });

    let original = v_flex()
        .gap(u(6.))
        // The disclosure lines up with the text above it, at the left.
        .items_start()
        .child(
            Motion::new("original-message")
                .ghost()
                .small()
                .icon(
                    Icon::new(if explained.show_original {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .size(u(SMALL_ICON)),
                )
                .label("Python's original message")
                .text_color(muted)
                .on_click(toggle_original),
        )
        .when(explained.show_original, |this| {
            this.child(code_block(&format!(
                "{}: {}",
                found.error_type, found.message
            )))
        });

    v_flex()
        .gap(u(16.))
        .child(header)
        .child(headline)
        .children(steps)
        .children(example)
        .children(learn_more)
        .child(original)
        .child(div().h(px(1.)).bg(theme.border))
        .child(tutor)
}

fn tutor_section(tutor: &Tutor, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    let ask = Motion::new("ask-tutor")
        .primary()
        .small()
        .label(if matches!(tutor, Tutor::Ready) {
            "Ask the tutor"
        } else {
            "Ask again"
        })
        .on_click(cx.listener(|this, _, _, cx| this.ask_tutor(cx)));
    let refresh = Motion::new("tutor-refresh")
        .ghost()
        .xsmall()
        .icon(Icon::new(IconName::RefreshCw).size(u(SMALL_ICON)))
        .accessibility_label("Look for the tutor again")
        .tooltip("Look for the tutor again")
        .on_click(cx.listener(|this, _, _, cx| this.check_tutor(cx)));
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let note = |text: String| div().text_size(u(LABEL)).text_color(muted).child(text);

    let settings = platform::settings_label().trim_end_matches('…').to_string();
    let body: AnyElement = match tutor {
        Tutor::Checking => note("Looking for the tutor…".into()).into_any_element(),
        Tutor::NotInstalled => note(
            "Want a longer explanation? Install Ollama and download a small coding model. It \
             runs on your computer, and your code never leaves it."
                .into(),
        )
        .into_any_element(),
        Tutor::NoModel => note(format!(
            "Ollama is running. Choose a model in {settings}, under \"Local model for the \
             tutor\", and then ask here."
        ))
        .into_any_element(),
        Tutor::Ready => v_flex()
            .gap(u(8.))
            .items_start()
            .child(note(
                "The tutor explains this error in more words. It runs on your computer, and \
                 your code never leaves it."
                    .into(),
            ))
            .child(ask)
            .into_any_element(),
        // The same spinner as a running program, so waiting looks alike
        // everywhere; it stands still when the system asks for less motion.
        Tutor::Asking => h_flex()
            .gap(u(6.))
            .items_center()
            .child(
                Spinner::new()
                    .icon(Icon::new(IconName::LoaderCircle))
                    .xsmall()
                    .color(muted),
            )
            .child(note(
                "The tutor is thinking. This can take a minute.".into(),
            ))
            .into_any_element(),
        Tutor::Answer(answer) => v_flex()
            .gap(u(8.))
            .items_start()
            .child(prose("tutor-answer", answer))
            .child(ask)
            .into_any_element(),
        Tutor::Failed(error) => v_flex()
            .gap(u(8.))
            .items_start()
            .child(note(error.clone()))
            .child(ask)
            .into_any_element(),
    };

    v_flex()
        .gap(u(6.))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(u(6.))
                        .items_center()
                        .text_size(u(BODY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(Icon::new(IconName::GraduationCap).size(u(SMALL_ICON)))
                        .child("Local tutor"),
                )
                .child(refresh),
        )
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    fn explained() -> Explained {
        Explained::new(
            Explanation {
                error_type: "ZeroDivisionError".into(),
                message: "division by zero".into(),
                line: Some(1),
                ..Explanation::default()
            },
            "print(10 / 0)\n".into(),
        )
    }

    fn status(available: bool, models: &[&str]) -> LocalModelStatus {
        LocalModelStatus {
            available,
            models: models.iter().map(|model| model.to_string()).collect(),
            error: None,
        }
    }

    #[test]
    fn the_tutor_needs_ollama_and_a_chosen_model() {
        let mut found = explained();
        found.tutor_status(status(false, &[]), "qwen");
        assert_eq!(found.tutor, Tutor::NotInstalled);
        found.tutor_status(status(true, &["llama"]), "qwen");
        assert_eq!(found.tutor, Tutor::NoModel);
        found.tutor_status(status(true, &["qwen"]), "qwen");
        assert_eq!(found.tutor, Tutor::Ready);
    }

    #[test]
    fn asking_sends_the_program_and_the_error_once() {
        let mut found = explained();
        assert!(
            found.start_asking().is_none(),
            "not before the tutor is found"
        );
        found.tutor_status(status(true, &["qwen"]), "qwen");
        let prompt = found.start_asking().expect("asks");
        assert!(prompt.contains("print(10 / 0)"));
        assert!(prompt.contains("ZeroDivisionError: division by zero"));
        assert!(found.start_asking().is_none(), "one question at a time");
        found.tutor_answered(Ok("Dividing by zero is not allowed.".into()));
        assert!(matches!(found.tutor, Tutor::Answer(_)));
        // A new search does not throw the answer away.
        found.tutor_status(status(false, &[]), "qwen");
        assert!(matches!(found.tutor, Tutor::Answer(_)));
    }
}
