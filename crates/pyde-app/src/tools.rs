//! The dialogs and commands of the Run, Tools and Help menus: Visualize,
//! Configure Interpreter, Manage Packages, the system shell, the program's
//! folder, Help, Features, Send Feedback and Check for Updates.

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _, h_flex, v_flex,
};
use gpui_kit::*;
use pyde_core::python::{PackageInfo, PythonCache};
use pyde_core::{feedback, terminal, update};

use crate::actions::*;
use crate::appearance;
use crate::components::{BODY, LABEL, Motion, SMALL, label_button, u};
use crate::dialogs::{self, button_row, footer};
use crate::field::field;
use crate::focus::after_command;
use crate::panels::{self, ViewId};
use crate::platform::{self, IS_MAC};
use gpui_kit::component::scroll::ScrollableElement as _;

/// How many packages the list draws; the search box finds the rest.
const MAX_PACKAGES: usize = 300;

/// Adds these commands to the workspace. The dialogs open once the menu they
/// were chosen from has closed, so they take the keys.
pub fn actions(root: Stateful<Div>, _: &mut App) -> Stateful<Div> {
    root.on_action(|_: &VisualizeProgram, window, cx| after_command(window, cx, visualize))
        .on_action(|_: &ConfigureInterpreter, window, cx| after_command(window, cx, interpreter))
        .on_action(|_: &ManagePackages, window, cx| after_command(window, cx, packages))
        .on_action(|_: &OpenSystemShell, window, cx| open_system_shell(window, cx))
        .on_action(|_: &OpenProgramFolder, window, cx| open_program_folder(window, cx))
        .on_action(|_: &ShowHelp, window, cx| after_command(window, cx, help))
        .on_action(|_: &ShowFeatures, window, cx| after_command(window, cx, features))
        .on_action(|_: &SendFeedback, window, cx| after_command(window, cx, send_feedback))
        .on_action(|_: &CheckForUpdates, window, cx| check_for_updates(window, cx))
}

/// Help > Check for Updates. Nothing is looked for until the learner asks.
fn check_for_updates(window: &mut Window, cx: &mut App) {
    let found = cx.background_spawn(async { update::check(env!("CARGO_PKG_VERSION")) });
    window
        .spawn(cx, async move |cx| {
            let found = found.await;
            cx.update(|window, cx| match found {
                Ok(Some(newer)) => offer_update(newer, window, cx),
                Ok(None) => window.push_notification(
                    Notification::info("You have the newest version of PyDE."),
                    cx,
                ),
                Err(error) => window.push_notification(Notification::error(error), cx),
            })
            .ok();
        })
        .detach();
}

fn offer_update(newer: update::Update, window: &mut Window, cx: &mut App) {
    // Windows installs by itself, a Mac opens the disk image to drag from,
    // and Linux users choose a package on the release page.
    let (explanation, answer) = if cfg!(windows) {
        (
            "PyDE closes, installs it and opens again. Save your files first.",
            "Install",
        )
    } else if IS_MAC {
        (
            "PyDE downloads it and opens it. Then drag PyDE into Applications.",
            "Download",
        )
    } else {
        ("The download page opens in your browser.", "Open page")
    };
    window.open_dialog(cx, move |dialog, window, _| {
        let dialog = dialogs::calm(dialog);
        let title = format!("PyDE {} is ready", newer.version);
        let newer = newer.clone();
        let install = label_button("update-install", answer).on_click(move |_, window, cx| {
            window.close_dialog(cx);
            install_update(newer.clone(), window, cx);
        });
        let later = label_button("update-later", "Not now")
            .on_click(|_, window, cx| window.close_dialog(cx));
        dialog
            .title(title)
            .w(dialogs::width(window, 420.))
            .child(div().text_size(u(LABEL)).child(explanation))
            .footer(button_row(install, Some(later)))
    });
}

fn install_update(newer: update::Update, window: &mut Window, cx: &mut App) {
    if !cfg!(windows) && !IS_MAC {
        cx.open_url(update::RELEASES_PAGE);
        return;
    }
    window.push_notification(Notification::info("Downloading the update."), cx);
    let file = cx.background_spawn(async move { update::download(&newer) });
    window
        .spawn(cx, async move |cx| {
            let file = file.await;
            cx.update(|window, cx| match file {
                Ok(file) if IS_MAC => cx.open_with_system(&file),
                Ok(file) => {
                    // The installer closes nothing by itself. Quitting asks
                    // about unsaved files, so no work is lost.
                    let started = std::process::Command::new(file)
                        .args(["/SILENT", "/NORESTART"])
                        .spawn();
                    match started {
                        Ok(_) => window.dispatch_action(Box::new(Quit), cx),
                        Err(_) => window.push_notification(
                            Notification::error("PyDE could not start the installer."),
                            cx,
                        ),
                    }
                }
                Err(error) => window.push_notification(Notification::error(error), cx),
            })
            .ok();
        })
        .detach();
}

/// The Python the learner chose, or none to let PyDE find one.
fn preferred(cx: &App) -> Option<String> {
    let path = appearance::settings(cx).python_path.trim().to_string();
    (!path.is_empty()).then_some(path)
}

/// Does something with the system away from the interface, and says so when
/// it did not work.
fn in_background(
    window: &mut Window,
    cx: &mut App,
    work: impl FnOnce() -> Result<(), String> + Send + 'static,
) {
    let done = cx.background_spawn(async move { work() });
    window
        .spawn(cx, async move |cx| {
            if let Err(error) = done.await {
                cx.update(|window, cx| {
                    window.push_notification(Notification::error(error), cx);
                })
                .ok();
            }
        })
        .detach();
}

fn open_system_shell(window: &mut Window, cx: &mut App) {
    in_background(window, cx, || {
        terminal::open_system_terminal(&pyde_core::files::home_folder())
            .map_err(|error| format!("PyDE could not open a terminal window. {error}"))
    });
}

fn open_program_folder(window: &mut Window, cx: &mut App) {
    in_background(window, cx, || {
        std::env::current_exe()
            .map_err(|error| error.to_string())
            .and_then(|program| terminal::reveal_path(&program))
            .map_err(|error| format!("PyDE could not open its folder. {error}"))
    });
}

/// A dialog's text, scrolling when it is taller than most screens allow.
fn scrolling(id: &'static str, content: impl IntoElement) -> impl IntoElement {
    div()
        .id(id)
        .max_h(u(420.))
        // Room for the scroll bar, so it never sits on the words.
        .pr(u(12.))
        .child(content)
        .overflow_y_scrollbar()
}

fn close_button(id: &'static str) -> Motion {
    label_button(id, "Close").on_click(|_, window, cx| window.close_dialog(cx))
}

/// Run > Visualize Program. Python Tutor would send the code away, so PyDE
/// points at its own views, which keep it on this computer.
fn visualize(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, window, _| {
        let dialog = dialogs::calm(dialog);
        let text = v_flex()
            .gap(u(8.))
            .text_size(u(BODY))
            .child("Your code stays on this computer. Two views show how it runs.")
            .child("Bird's eye trace runs your program and shows the values on every line it ran.")
            .child("Stack and Variables show the calls and values while the debugger waits.");
        dialog
            .title("Visualize the program")
            .w(dialogs::width(window, 440.))
            .child(text)
            .footer(footer(
                None,
                vec![
                    label_button("visualize-trace", "Trace my program").on_click(
                        |_, window, cx| {
                            window.close_dialog(cx);
                            window.dispatch_action(Box::new(RecordValues), cx);
                        },
                    ),
                    label_button("visualize-stack", "Open Stack view").on_click(|_, window, cx| {
                        window.close_dialog(cx);
                        panels::show(ViewId::Stack, cx);
                    }),
                ],
                Some(close_button("visualize-close")),
            ))
    });
}

/// Help > PyDE Help. The topics, in plain English.
fn help_topics() -> [(&'static str, String); 8] {
    let key = |mac: &'static str, other: &'static str| if IS_MAC { mac } else { other };
    let save = key("⌘S", "Ctrl+S");
    let go_on = key("⌘F12", "Ctrl+F12");
    let settings = key("⌘,", "Ctrl+,");
    [
        (
            "Write and run a program",
            format!(
                "Type Python code in the editor. Press {save} to save, then F5 to run. What the \
                 program prints appears in Output. When it asks a question, type your answer \
                 below Output and press Enter."
            ),
        ),
        (
            "Understand an error",
            "When a program stops with an error, the Assistant says in plain English what went \
             wrong and what to try next. Every mistake teaches a rule."
                .into(),
        ),
        (
            "Watch a program run",
            format!(
                "Run > Debug Slowly makes the program wait at every line. The marked line is \
                 where it waits, and the bar above the editor shows the values. F6 goes to the \
                 next line, F7 follows a call, F8 finishes the function and {go_on} runs on."
            ),
        ),
        (
            "Record values",
            "Run > Record Values on Every Line runs your program and notes the values as each \
             line runs. It stops taking notes after 500 steps. The Bird's eye trace view shows \
             them; choose a line to go to it."
                .into(),
        ),
        (
            "Stop things",
            "The Stop button ends your program and any programs it started. Run > Stop Shell \
             ends the Shell. Ctrl+D tells a program there is no more input; if it is waiting in \
             input(), it may then show EOFError."
                .into(),
        ),
        (
            "Views",
            format!(
                "View > Views adds views such as Files, Outline, Variables and Notes. View > \
                 Swap Output and Views changes where they sit. {settings} opens {}.",
                platform::settings_title()
            ),
        ),
        (
            "Extra libraries",
            "Tools > Manage Packages lists the libraries installed for your Python. Install one \
             by its name; pip works in its own window and says what it did."
                .into(),
        ),
        (
            "Your privacy",
            "PyDE never sends your code, files or error messages to the internet. The optional \
             tutor runs on this computer only."
                .into(),
        ),
    ]
}

fn help(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, window, cx| {
        let dialog = dialogs::calm(dialog);
        let muted = cx.theme().muted_foreground;
        let topics =
            v_flex()
                .gap(u(12.))
                .children(help_topics().into_iter().map(|(title, text)| {
                    v_flex()
                        .gap(u(2.))
                        .child(
                            div()
                                .text_size(u(BODY))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(div().text_size(u(LABEL)).text_color(muted).child(text))
                }));
        dialog
            .title("PyDE Help")
            .w(dialogs::width(window, 520.))
            .child(scrolling("help", topics))
            .footer(button_row(close_button("help-close"), None))
    });
}

/// Help > PyDE Features: what PyDE can do, in groups, in plain English.
fn features_list() -> [(&'static str, &'static [&'static str]); 5] {
    [
        (
            "Write and run",
            &[
                "An editor that colours Python as you type, with Find, Replace and Go to Line.",
                "Run with one button. Answer a program's questions right in Output.",
                "A Python Shell to try a line at a time.",
                "Program arguments, for programs that read sys.argv.",
            ],
        ),
        (
            "Learn from mistakes",
            &[
                "The Assistant explains every error in plain English and says what to try next.",
                "Python's own message is one click away.",
                "An optional tutor that runs on this computer only.",
            ],
        ),
        (
            "See how a program runs",
            &[
                "Debug Slowly stops at every line. Step into a call, step out or run on.",
                "Variables, Stack and Heap show the values while the program waits.",
                "Bird's Eye Trace records the values on every line it ran.",
                "Object Inspector, Program Tree and Plotter look deeper.",
            ],
        ),
        (
            "Organise your work",
            &[
                "Several files open at once in tabs.",
                "Files, Outline, TODO and Notes views beside the editor.",
                "Manage Packages installs extra libraries for your Python.",
            ],
        ),
        (
            "Make it yours",
            &[
                "Light and dark themes, or the system's choice.",
                "Separate sizes for the code and for the interface.",
                "Panels you can resize, swap and hide. PyDE remembers them.",
                "Your code never leaves this computer.",
            ],
        ),
    ]
}

fn features(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, window, cx| {
        let dialog = dialogs::calm(dialog);
        let muted = cx.theme().muted_foreground;
        let groups = v_flex()
            .gap(u(16.))
            .children(features_list().into_iter().map(|(title, items)| {
                v_flex()
                    .gap(u(4.))
                    .child(
                        div()
                            .text_size(u(BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .children(items.iter().map(|item| {
                        h_flex()
                            .gap(u(8.))
                            .items_start()
                            .text_size(u(LABEL))
                            .line_height(u(20.))
                            .child(div().text_color(muted).child("•"))
                            .child(div().flex_1().min_w_0().child(*item))
                    }))
            }));
        dialog
            .title("PyDE Features")
            .w(dialogs::width(window, 520.))
            .child(scrolling("features", groups))
            .footer(button_row(close_button("features-close"), None))
    });
}

/// Help > Send Feedback: written here, sent from the learner's own email
/// app.
struct Feedback {
    text: Entity<TextareaState>,
}

impl Feedback {
    fn message(&self, cx: &App) -> Option<String> {
        let text = self.text.read(cx).value();
        (!text.trim().is_empty()).then(|| feedback::message(&text, env!("CARGO_PKG_VERSION")))
    }
}

impl Render for Feedback {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        v_flex()
            .gap(u(8.))
            .child(
                div()
                    .text_size(u(LABEL))
                    .child("What did you try to do, and what happened instead?"),
            )
            .child(Textarea::new(&self.text).h(u(130.)))
            .child(div().text_size(u(SMALL)).text_color(muted).child(
                "The PyDE version is added for you. Nothing is sent until you send it from \
                 your email app.",
            ))
    }
}

fn send_feedback(window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| {
        let text = cx.new(|cx| TextareaState::new(window, cx));
        cx.subscribe(&text, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        Feedback { text }
    });
    window.open_dialog(cx, move |dialog, window, cx| {
        let dialog = dialogs::calm(dialog);
        let empty = form.read(cx).message(cx).is_none();
        // Each way of sending opens the learner's own app with the message.
        let send = |id: &'static str, label: &'static str, link: fn(&str) -> String| {
            let form = form.clone();
            label_button(id, label)
                .disabled(empty)
                .on_click(move |_, _, cx| {
                    if let Some(message) = form.read(cx).message(cx) {
                        cx.open_url(&link(&message));
                    }
                })
        };
        let copy = {
            let form = form.clone();
            label_button("feedback-copy", "Copy")
                .disabled(empty)
                .on_click(move |_, window, cx| {
                    if let Some(message) = form.read(cx).message(cx) {
                        cx.write_to_clipboard(ClipboardItem::new_string(message));
                        window.push_notification(Notification::success("Copied."), cx);
                    }
                })
        };
        dialog
            .title("Send feedback")
            .w(dialogs::width(window, 480.))
            .child(form.clone())
            .footer(footer(
                Some(copy),
                vec![send("feedback-email", "Email", |message| {
                    feedback::email_link(message)
                })],
                Some(close_button("feedback-close")),
            ))
    });
}

/// What Test found out about a Python path.
#[derive(Clone, Debug, PartialEq)]
enum PythonTest {
    Checking,
    Works(String),
    Fails(String),
}

/// Run > Configure Interpreter.
struct Interpreter {
    path: Entity<InputState>,
    check: Option<PythonTest>,
}

impl Interpreter {
    fn typed(&self, cx: &App) -> String {
        self.path.read(cx).value().trim().to_string()
    }

    fn testing(&self) -> bool {
        self.check == Some(PythonTest::Checking)
    }

    fn test(&mut self, cx: &mut Context<Self>) {
        let path = self.typed(cx);
        self.check = Some(PythonTest::Checking);
        cx.notify();
        let search = cx.background_spawn(async move {
            let preferred = (!path.is_empty()).then_some(path);
            pyde_core::python::find_python(preferred.as_deref())
        });
        cx.spawn(async move |this, cx| {
            let result = search.await;
            this.update(cx, |this, cx| {
                this.check = Some(match result {
                    Ok(info) => PythonTest::Works(pyde_core::python::describe(&info)),
                    Err(problem) => PythonTest::Fails(problem),
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn browse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose".into()),
        });
        let path = self.path.clone();
        cx.spawn_in(window, async move |_, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(chosen) = paths.first() else {
                return;
            };
            let text = chosen.display().to_string();
            path.update_in(cx, |input, window, cx| input.set_value(text, window, cx))
                .ok();
        })
        .detach();
    }
}

impl Render for Interpreter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let status = self.check.as_ref().and_then(|check| match check {
            // The Test button shows that it is working.
            PythonTest::Checking => None,
            PythonTest::Works(words) => Some((theme.success, words.clone())),
            PythonTest::Fails(words) => Some((theme.danger, words.clone())),
        });
        v_flex()
            .gap(u(8.))
            .child(div().text_size(u(LABEL)).child(
                "Which Python runs your programs? Leave the path empty to let PyDE find one.",
            ))
            .child(
                h_flex()
                    .gap(u(8.))
                    .child(
                        div()
                            .flex_1()
                            .child(field("python-path", &self.path, "Path to Python")),
                    )
                    .child(
                        label_button("python-browse", "Browse…")
                            .on_click(cx.listener(|this, _, window, cx| this.browse(window, cx))),
                    ),
            )
            .children(
                status.map(|(colour, words)| {
                    div().text_size(u(SMALL)).text_color(colour).child(words)
                }),
            )
    }
}

fn interpreter(window: &mut Window, cx: &mut App) {
    let current = appearance::settings(cx).python_path.clone();
    let form = cx.new(|cx| {
        let path = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(if pyde_core::bundled::is_available() {
                    "Leave empty to use the Python that came with PyDE"
                } else if cfg!(windows) {
                    "C:\\Python312\\python.exe"
                } else {
                    "/usr/bin/python3"
                })
                .default_value(current)
        });
        // An edited path has not been tested yet.
        cx.subscribe(
            &path,
            |this: &mut Interpreter, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.check = None;
                    cx.notify();
                }
            },
        )
        .detach();
        Interpreter { path, check: None }
    });
    window.open_dialog(cx, move |dialog, window, cx| {
        let dialog = dialogs::calm(dialog);
        let test = {
            let form = form.clone();
            label_button("python-test", "Test")
                .loading(form.read(cx).testing())
                .on_click(move |_, _, cx| form.update(cx, |this, cx| this.test(cx)))
        };
        let save = {
            let form = form.clone();
            label_button("python-save", "Save").on_click(move |_, window, cx| {
                let path = form.read(cx).typed(cx);
                appearance::change(cx, |settings| settings.python_path = path);
                window.close_dialog(cx);
            })
        };
        dialog
            .title("Choose Python")
            .w(dialogs::width(window, 520.))
            .child(form.clone())
            .footer(footer(
                Some(test),
                vec![save],
                Some(
                    label_button("python-cancel", "Cancel")
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                ),
            ))
    });
}

/// Tools > Manage Packages: what pip says is installed, and pip in its own
/// window to change it.
struct Packages {
    /// `None` while pip is asked.
    list: Option<Result<Vec<PackageInfo>, String>>,
    search: Entity<InputState>,
    wanted: Entity<InputState>,
    note: Option<String>,
}

impl Packages {
    fn load(&mut self, cx: &mut Context<Self>) {
        self.list = None;
        cx.notify();
        let preferred = preferred(cx);
        let listing = cx.background_spawn(async move {
            let python = pyde_core::python::find_python(preferred.as_deref())?;
            pyde_core::python::pip_list(&python)
        });
        cx.spawn(async move |this, cx| {
            let list = listing.await;
            this.update(cx, |this, cx| {
                this.list = Some(list);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Runs pip in a terminal window, so the learner sees what it does.
    fn change(&mut self, action: &'static str, package: String, cx: &mut Context<Self>) {
        self.note = Some(
            "pip is working in the window that opened. When it has finished, press Reload list."
                .into(),
        );
        cx.notify();
        let preferred = preferred(cx);
        let running = cx.background_spawn(async move {
            terminal::pip_change(
                &PythonCache::default(),
                preferred.as_deref(),
                action,
                &package,
                &pyde_core::files::home_folder(),
            )
        });
        cx.spawn(async move |this, cx| {
            if let Err(error) = running.await {
                this.update(cx, |this, cx| {
                    this.note = Some(error);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn install(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let package = self.wanted.read(cx).value().trim().to_string();
        match terminal::check_package_name(&package) {
            Ok(()) => {
                self.wanted
                    .update(cx, |input, cx| input.set_value("", window, cx));
                self.change("install", package, cx);
            }
            Err(problem) => {
                self.note = Some(problem);
                cx.notify();
            }
        }
    }

    fn uninstall(&mut self, package: String, window: &mut Window, cx: &mut Context<Self>) {
        let answer = window.prompt(
            PromptLevel::Warning,
            &format!("Remove {package}?"),
            Some("Programs that use this package will stop working. You can install it again."),
            &["Uninstall", "Cancel"],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                this.update(cx, |this, cx| this.change("uninstall", package, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn rows(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = cx.theme().muted_foreground;
        let words = |text: String| {
            div()
                .py(u(8.))
                .text_size(u(LABEL))
                .text_color(muted)
                .child(text)
                .into_any_element()
        };
        let list = match &self.list {
            None => {
                return h_flex()
                    .gap(u(8.))
                    .items_center()
                    .child(Spinner::new().small().color(muted))
                    .child(words("Asking pip which packages are here…".into()))
                    .into_any_element();
            }
            Some(Err(problem)) => return words(problem.clone()),
            Some(Ok(list)) => list,
        };
        let needle = self.search.read(cx).value().trim().to_lowercase();
        let shown: Vec<PackageInfo> = list
            .iter()
            .filter(|package| package.name.to_lowercase().contains(&needle))
            .take(MAX_PACKAGES)
            .cloned()
            .collect();
        if shown.is_empty() {
            return words(if list.is_empty() {
                "Nothing is installed yet. Type a name below to install a package.".into()
            } else {
                "No package name matches.".into()
            });
        }
        v_flex()
            .children(shown.into_iter().enumerate().map(|(index, package)| {
                let name = package.name.clone();
                h_flex()
                    .py(u(2.))
                    .gap(u(8.))
                    .items_center()
                    .text_size(u(LABEL))
                    .child(div().flex_1().min_w_0().truncate().child(package.name))
                    .child(div().text_color(muted).child(package.version))
                    .child(
                        Motion::new(("uninstall", index))
                            .ghost()
                            .xsmall()
                            .label("Uninstall")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.uninstall(name.clone(), window, cx)
                            })),
                    )
            }))
            .into_any_element()
    }
}

impl Render for Packages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows(cx);
        let muted = cx.theme().muted_foreground;
        let nothing_wanted = self.wanted.read(cx).value().trim().is_empty();
        v_flex()
            .gap(u(8.))
            .child(div().text_size(u(LABEL)).child(
                "Packages are extra libraries your programs can use. These are installed for \
                 the Python PyDE runs.",
            ))
            .child(field(
                "package-search",
                &self.search,
                "Find an installed package",
            ))
            .child(
                div()
                    .id("package-list")
                    .h(u(220.))
                    .pr(u(12.))
                    .child(rows)
                    .overflow_y_scrollbar(),
            )
            .child(
                h_flex()
                    .gap(u(8.))
                    .child(div().flex_1().child(field(
                        "package-wanted",
                        &self.wanted,
                        "Package to install",
                    )))
                    .child(
                        label_button("install", "Install")
                            .disabled(nothing_wanted)
                            .on_click(cx.listener(|this, _, window, cx| this.install(window, cx))),
                    ),
            )
            .children(
                self.note
                    .clone()
                    .map(|note| div().text_size(u(SMALL)).text_color(muted).child(note)),
            )
    }
}

fn packages(window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Find a package in the list"));
        let wanted = cx.new(|cx| {
            InputState::new(window, cx).placeholder("A package to install, such as pygame")
        });
        cx.subscribe(&search, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        cx.subscribe_in(
            &wanted,
            window,
            |this: &mut Packages, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => this.install(window, cx),
                _ => cx.notify(),
            },
        )
        .detach();
        let mut this = Packages {
            list: None,
            search,
            wanted,
            note: None,
        };
        this.load(cx);
        this
    });
    window.open_dialog(cx, move |dialog, window, cx| {
        let dialog = dialogs::calm(dialog);
        let reload = {
            let form = form.clone();
            label_button("reload", "Reload list")
                .loading(form.read(cx).list.is_none())
                .on_click(move |_, _, cx| form.update(cx, |this, cx| this.load(cx)))
        };
        dialog
            .title("Manage packages")
            .w(dialogs::width(window, 520.))
            .child(form.clone())
            .footer(footer(
                Some(reload),
                vec![close_button("packages-close")],
                None,
            ))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn help_speaks_calmly() {
        for (title, text) in help_topics() {
            assert!(!title.contains('!') && !text.contains('!'), "{title}");
        }
    }

    /// Features lists what PyDE does, calmly, with no release numbers.
    #[test]
    fn features_say_what_pyde_does() {
        let groups = features_list();
        assert!(groups.iter().all(|(_, items)| !items.is_empty()));
        for (title, items) in groups {
            for item in items {
                assert!(!item.contains('!'), "{title}: {item}");
                assert!(item.ends_with('.'), "{title}: {item}");
                assert!(!item.contains("Version"), "{title}: {item}");
            }
        }
    }
}
