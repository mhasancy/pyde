//! Exercise a real desktop window. CI runs this on each native renderer.

use std::time::{Duration, Instant};

use gpui_kit::component::{ActiveTheme as _, WindowExt as _};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::*;
use pyde_app::actions::*;
use pyde_app::panels::{self, ViewId};
use pyde_app::workspace::{Status, Workspace};
use pyde_core::{settings::Settings, theme::Mode};

fn check_frame(window: &mut Window, cx: &mut App, name: &str) {
    window.render_frame(cx);
    let run = window.find("run");
    assert_eq!(run.label(), Some("Run"));
    assert!(run.visible());
    capture_frame(window, name);
}

#[path = "support/centring.rs"]
mod centring;
use centring::centring;

fn capture_frame(window: &Window, name: &str) {
    assert!(!window.painted_quads().is_empty());
    // GPUI cannot capture a window on Linux, so only the checks above run there.
    if cfg!(target_os = "linux") {
        return;
    }
    if let Some(dir) = std::env::args_os()
        .skip(1)
        .find(|arg| !arg.to_string_lossy().starts_with("--"))
    {
        let dir = std::path::Path::new(&dir);
        let image = window.render_to_image().expect("capture the window");
        image
            .save(dir.join(format!("{name}.png")))
            .expect("save the screenshot");
        let size = (image.width(), image.height());
        let report = centring(window, size, |x, y| image.get_pixel(x, y).0);
        check_centring(name, &report, window.scale_factor());
        std::fs::write(dir.join(format!("{name}.centring.tsv")), report)
            .expect("save the centring report");
    }
}

/// Buttons whose face is words alone. Their words sit within a pixel of the
/// middle: the most a baseline rounded to a whole pixel can leave.
const WORDS_ONLY: [&str; 6] = ["OK", "Cancel", "Close", "Go", "Save", "Not now"];

fn check_centring(frame: &str, report: &str, scale: f32) {
    for line in report.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [role, label, dx, dy, _] = fields[..] else {
            continue;
        };
        if role != "Button" || !WORDS_ONLY.contains(&label) {
            continue;
        }
        let (dx, dy): (f32, f32) = (dx.parse().unwrap(), dy.parse().unwrap());
        let limit = scale.max(1.);
        assert!(
            dx.abs() <= limit && dy.abs() <= limit,
            "{frame}: {label} sits {dx} px across and {dy} px down from its middle"
        );
    }
}

/// The interface font is Inter, in its own weights, not a stand-in. Asked for
/// a family it cannot find, the text system quietly uses the system font.
fn check_interface_font(cx: &App) {
    if pyde_app::platform::IS_MAC {
        return;
    }
    let family = pyde_app::platform::UI_FAMILY;
    let system = cx.text_system();
    let measure = |weight: FontWeight| {
        let mut font = font(family);
        font.weight = weight;
        let id = system.resolve_font(&font);
        let wide = system.advance(id, px(100.), 'W').expect("a W").width;
        (system.ascent(id, px(100.)), wide)
    };
    let (ascent, regular) = measure(FontWeight::NORMAL);
    let (_, bold) = measure(FontWeight::BOLD);
    // Inter rises 1984 units of 2048 above the baseline; Segoe UI rises 2210.
    assert!(
        (ascent.as_f32() - 96.875).abs() < 0.5,
        "{family} is not Inter: ascent {ascent:?}"
    );
    assert!(
        bold > regular,
        "{family} has no bold: {regular:?} and {bold:?}"
    );
}

/// Walk the production window with a fresh in-memory session. Give deferred
/// menu actions and modal focus restoration an event-loop turn before capture.
async fn gallery(handle: AnyWindowHandle, cx: &mut AsyncApp) {
    cx.update(|cx| cx.set_reduce_motion(true));
    handle
        .update(cx, |_, window, cx| {
            window.dispatch_action(Box::new(PreviousFile), cx)
        })
        .unwrap();
    for (theme, action) in [
        ("light", Box::new(UseLight) as Box<dyn Action>),
        ("dark", Box::new(UseDark) as Box<dyn Action>),
    ] {
        handle
            .update(cx, |_, window, cx| window.dispatch_action(action, cx))
            .unwrap();
        for view in ViewId::ALL {
            handle
                .update(cx, |_, _, cx| panels::show(view, cx))
                .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            handle
                .update(cx, |_, window, cx| {
                    check_frame(window, cx, &format!("{theme}-{}", view.key()));
                    assert_eq!(panels::active(panels::layout(cx)), Some(view));
                    assert!(window.find("hide-view").visible());
                })
                .unwrap();
        }
        handle
            .update(cx, |_, window, cx| {
                // Theme, the last menu in the bar on Windows and Linux.
                window
                    .within("app-menu-bar")
                    .within(ElementId::Integer(6))
                    .click("menu", cx);
                window.render_frame(cx);
                assert!(!window.find_all_by_role(Role::MenuItem).is_empty());
                capture_frame(window, &format!("{theme}-menu"));
                window.press("escape", cx);
            })
            .unwrap();
        handle
            .update(cx, |_, _, cx| panels::show(ViewId::Assistant, cx))
            .unwrap();
        let dialogs: &[(&str, Box<dyn Action>)] = &[
            ("about", Box::new(About)),
            ("help", Box::new(ShowHelp)),
            ("features", Box::new(ShowFeatures)),
            ("feedback", Box::new(SendFeedback)),
            ("interpreter", Box::new(ConfigureInterpreter)),
            ("packages", Box::new(ManagePackages)),
            ("visualize", Box::new(VisualizeProgram)),
            ("line", Box::new(GoToLine)),
        ];
        for (name, action) in dialogs
            .iter()
            .map(|(name, action)| (*name, action.boxed_clone()))
            .chain(
                (!pyde_app::platform::IS_MAC)
                    .then_some(("settings", Box::new(OpenSettings) as Box<dyn Action>)),
            )
        {
            handle
                .update(cx, |_, window, cx| window.dispatch_action(action, cx))
                .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            handle
                .update(cx, |_, window, cx| {
                    assert!(window.has_active_dialog(cx), "{name} opens");
                    check_frame(window, cx, &format!("{theme}-{name}"));
                    window.press("escape", cx);
                })
                .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(350))
                .await;
            handle
                .update(cx, |_, window, cx| {
                    assert!(!window.has_active_dialog(cx), "{name} closes")
                })
                .unwrap();
        }
    }
}

async fn matrix(handle: AnyWindowHandle, cx: &mut AsyncApp) {
    let workspace = handle
        .update(cx, |_, window, cx| {
            gpui_kit::base::Root::read(window, cx)
                .view()
                .clone()
                .downcast::<Workspace>()
                .ok()
                .unwrap()
        })
        .unwrap();
    handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            for (id, offset, key) in [
                ("side-divider", point(px(48.), px(0.)), "right"),
                ("bottom-divider", point(px(0.), px(36.)), "down"),
            ] {
                let start = window.find(id).bounds().center();
                window.drag(start, start - offset, cx);
                window.render_frame(cx);
                let dragged = window.find(id).bounds().center();
                assert!(
                    dragged.x < start.x || dragged.y < start.y,
                    "{id} follows a drag: {start:?} to {dragged:?}"
                );
                window.click(id, cx);
                window.press(key, cx);
                window.render_frame(cx);
                let moved = window.find(id).bounds().center();
                assert!(
                    moved.x > dragged.x || moved.y > dragged.y,
                    "{id} responds to its arrow key: {dragged:?} to {moved:?}"
                );
            }
            window.dispatch_action(Box::new(FocusEditor), cx);
            window.resize(size(px(720.), px(460.)));
        })
        .unwrap();
    for scale in [100, 125, 150, 175, 200] {
        cx.update(|cx| pyde_app::appearance::change(cx, |settings| settings.ui_scale = scale));
        cx.background_executor()
            .timer(Duration::from_millis(150))
            .await;
        handle
            .update(cx, |_, window, cx| {
                check_frame(window, cx, &format!("compact-{scale}"));
                let bounds = window.find("run").bounds();
                assert!(bounds.left() >= px(0.) && bounds.right() <= window.viewport_size().width);
                let tab = window.find_by_label(&workspace.read(cx).active().name);
                let tab_center = tab.bounds().center().x;
                assert!(
                    tab_center >= px(0.) && tab_center < window.find("new-file").bounds().left(),
                    "current file is visible at {scale}%"
                );
                window.click("workspace-page-1", cx);
                window.render_frame(cx);
                assert!(window.find("output-switch-1").visible());
                if scale == 200 {
                    capture_frame(window, "compact-console");
                }
                window.click("workspace-page-2", cx);
                window.render_frame(cx);
                assert!(window.find("hide-view").visible());
                if scale == 200 {
                    capture_frame(window, "compact-views");
                }
                window.click("workspace-page-0", cx);
            })
            .unwrap();
    }
    // Start from the file strip, answer with the keyboard, then stop without
    // leaving the console that opened for the running program.
    handle
        .update(cx, |_, window, cx| {
            window.dispatch_action(Box::new(NewFile), cx)
        })
        .unwrap();
    handle
        .update(cx, |_, window, cx| {
            workspace
                .read(cx)
                .editor()
                .clone()
                .update(cx, |editor, cx| {
                    editor.replace_all(
                        "print(input('Your name? '))\ninput('Again? ')\n",
                        window,
                        cx,
                    )
                });
            window.render_frame(cx);
            window.click("run", cx);
        })
        .unwrap();
    program_frame(
        handle,
        &workspace,
        "compact-input",
        Workspace::waiting_for_answer,
        cx,
    )
    .await;
    handle
        .update(cx, |_, window, cx| {
            // The answer goes right after the question, on its line.
            let output = workspace.read(cx).console(false);
            assert!(output.typing());
            assert_eq!(output.rows(), output.log.borrow().len());
            assert_eq!(window.find("run").label(), Some("Stop"));
            window.input("Ada", cx);
            window.press("enter", cx);
        })
        .unwrap();
    program_frame(
        handle,
        &workspace,
        "compact-answer",
        |this| {
            let output = this.output_text();
            output.contains("Ada") && output.contains("Again?")
        },
        cx,
    )
    .await;
    handle
        .update(cx, |_, window, cx| window.click("run", cx))
        .unwrap();
    program_frame(
        handle,
        &workspace,
        "compact-stopped",
        |this| this.program_status() == Some(&Status::Stopped),
        cx,
    )
    .await;
    handle
        .update(cx, |_, window, cx| {
            workspace.update(cx, |this, cx| this.run_program(None, window, cx));
            window.render_frame(cx);
            assert_eq!(window.find("run").label(), Some("Stop"));
            window.click("run", cx);
        })
        .unwrap();
    program_frame(
        handle,
        &workspace,
        "compact-cancel-launch",
        |this| this.program_status() == Some(&Status::Stopped),
        cx,
    )
    .await;
    if !pyde_app::platform::IS_MAC {
        handle
            .update(cx, |_, window, cx| {
                window.dispatch_action(Box::new(OpenSettings), cx)
            })
            .unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(400))
            .await;
        handle
            .update(cx, |_, window, cx| {
                window.render_frame(cx);
                for id in ["settings-ok", "settings-cancel"] {
                    let button = window.find(id).bounds();
                    assert!(
                        button.top() >= px(0.) && button.bottom() <= window.viewport_size().height
                    );
                }
                capture_frame(window, "compact-settings");
                window.press("escape", cx);
            })
            .unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(350))
            .await;
        handle
            .update(cx, |_, window, cx| assert!(!window.has_active_dialog(cx)))
            .unwrap();
    }
    handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window.click("workspace-page-2", cx);
            window.render_frame(cx);
            panels::change(cx, |layout| {
                layout.views.clear();
                layout.active = None;
            });
        })
        .unwrap();
    handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                window.find("run").visible(),
                "closing the last view returns to code"
            );
        })
        .unwrap();
}

/// Close a fresh workspace and open its saved layout through the normal window entry point.
async fn check_window_restore(original: AnyWindowHandle, cx: &mut AsyncApp) {
    let open = |cx: &mut App| {
        pyde_app::open_main_window(Vec::new(), cx);
        cx.windows()
            .into_iter()
            .find(|handle| *handle != original)
            .unwrap()
    };
    let probe = cx.update(|cx| {
        pyde_app::appearance::change(cx, |settings| settings.ui_scale = 100);
        panels::change(cx, |layout| *layout = Default::default());
        open(cx)
    });
    probe
        .update(cx, |_, window, _| window.resize(size(px(920.), px(600.))))
        .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(250))
        .await;
    let (placement, divider) = probe
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            let start = window.find("side-divider").bounds().center();
            window.drag(start, start - point(px(36.), px(0.)), cx);
            window.render_frame(cx);
            let divider = window.find("side-divider").bounds().center().x;
            assert!(divider < start.x);
            let placement = pyde_app::platform::placement(window);
            window.dispatch_action(Box::new(CloseWindow), cx);
            (placement, divider)
        })
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while cx.update(|cx| cx.windows().contains(&probe)) {
        assert!(Instant::now() < deadline, "workspace did not close");
        cx.background_executor()
            .timer(Duration::from_millis(25))
            .await;
    }
    let restored = cx.update(|cx| {
        assert_eq!(panels::layout(cx).window, Some(placement));
        open(cx)
    });
    cx.background_executor()
        .timer(Duration::from_millis(250))
        .await;
    restored
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            let actual = pyde_app::platform::placement(window);
            assert_eq!(actual, placement, "restored window geometry");
            assert_eq!(
                window.find("side-divider").bounds().center().x,
                divider,
                "restored divider"
            );
        })
        .unwrap();
}

/// Wait on the state reported by the real child process before recording it.
async fn program_frame(
    handle: AnyWindowHandle,
    workspace: &Entity<Workspace>,
    name: &str,
    ready: impl Fn(&Workspace) -> bool,
    cx: &mut AsyncApp,
) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if workspace.read_with(cx, |this, _| ready(this)) {
            handle
                .update(cx, |_, window, cx| {
                    window.render_frame(cx);
                    capture_frame(window, name);
                })
                .unwrap();
            return;
        }
        assert!(
            Instant::now() < deadline,
            "Timed out waiting for {name}: {:?}",
            workspace.read_with(cx, |this, _| (
                this.program_status().cloned(),
                this.output_text(),
                this.shell_text()
            ))
        );
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
    }
}

async fn workflows(handle: AnyWindowHandle, cx: &mut AsyncApp) {
    let workspace = handle
        .update(cx, |_, window, cx| {
            gpui_kit::base::Root::read(window, cx)
                .view()
                .clone()
                .downcast::<Workspace>()
                .ok()
                .unwrap()
        })
        .unwrap();
    for (theme, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        cx.update(|cx| pyde_app::appearance::change(cx, |settings| settings.theme = mode));
        for (scene, file, action) in [
            (
                "error",
                "error_demo.py",
                Box::new(RunProgram) as Box<dyn Action>,
            ),
            (
                "debug",
                "debug_demo.py",
                Box::new(DebugSlowly) as Box<dyn Action>,
            ),
        ] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples")
                .join(file);
            handle
                .update(cx, |_, window, cx| {
                    workspace.update(cx, |this, cx| this.open_path(path, window, cx));
                    // Action routing follows the focused editor in the last painted frame.
                    window.render_frame(cx);
                    window.dispatch_action(action, cx);
                })
                .unwrap();
            program_frame(
                handle,
                &workspace,
                &format!("{theme}-{scene}"),
                |this| {
                    matches!(
                        (scene, this.program_status()),
                        ("error", Some(Status::Failed)) | ("debug", Some(Status::Paused { .. }))
                    )
                },
                cx,
            )
            .await;
        }
        handle
            .update(cx, |_, window, cx| {
                window.dispatch_action(Box::new(Continue), cx)
            })
            .unwrap();
        program_frame(
            handle,
            &workspace,
            &format!("{theme}-finished"),
            |this| this.program_status() == Some(&Status::Finished),
            cx,
        )
        .await;
        input_and_shell(theme, handle, &workspace, cx).await;
    }
}

async fn input_and_shell(
    theme: &str,
    handle: AnyWindowHandle,
    workspace: &Entity<Workspace>,
    cx: &mut AsyncApp,
) {
    handle
        .update(cx, |_, window, cx| {
            window.dispatch_action(Box::new(NewFile), cx);
        })
        .unwrap();
    handle
        .update(cx, |_, window, cx| {
            let editor = workspace.read(cx).editor().clone();
            editor.update(cx, |editor, cx| {
                editor.replace_all(
                    "name = input('Your name? ')\nprint('Hello,', name)\n".to_owned(),
                    window,
                    cx,
                )
            });
            window.render_frame(cx);
            window.click("run", cx);
        })
        .unwrap();
    program_frame(
        handle,
        workspace,
        &format!("{theme}-input"),
        Workspace::waiting_for_answer,
        cx,
    )
    .await;
    handle
        .update(cx, |_, window, cx| {
            window.dispatch_action(Box::new(StopProgram), cx);
            window.dispatch_action(Box::new(ClearShell), cx);
            window.dispatch_action(Box::new(FocusShell), cx);
        })
        .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(150))
        .await;
    handle
        .update(cx, |_, window, cx| {
            window.input("6 * 7", cx);
            window.press("enter", cx);
        })
        .unwrap();
    program_frame(
        handle,
        workspace,
        &format!("{theme}-shell"),
        |this| this.shell_text().contains("42"),
        cx,
    )
    .await;
    handle
        .update(cx, |_, window, cx| {
            window.dispatch_action(Box::new(StopShell), cx);
            window.dispatch_action(Box::new(FocusEditor), cx);
        })
        .unwrap();
}

fn main() {
    let start = Instant::now();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            let settings = Settings {
                theme: Mode::Light,
                ..Settings::default()
            };
            pyde_app::init(settings, false, cx);
            check_interface_font(cx);
            pyde_app::open_main_window(Vec::new(), cx);
            let window = cx
                .windows()
                .into_iter()
                .next()
                .expect("PyDE opened a window");
            if std::env::args().any(|arg| arg == "--inspect") {
                cx.activate(true);
                return;
            }
            let handle = window;
            window
                .update(cx, move |_, window, _cx| {
                    window.activate_window();
                    window.on_next_frame(move |window, cx| {
                        println!("First workspace frame: {} ms", start.elapsed().as_millis());
                        assert!(!cx.theme().is_dark());
                        check_frame(window, cx, "light");
                        window.dispatch_action(Box::new(UseDark), cx);
                        window.on_next_frame(move |window, cx| {
                            assert!(cx.theme().is_dark());
                            check_frame(window, cx, "dark");
                            window.dispatch_action(Box::new(NewFile), cx);
                            window.on_next_frame(move |window, cx| {
                                assert!(
                                    window
                                        .find_all_by_role(Role::Tab)
                                        .iter()
                                        .any(|tab| tab.label() == Some("untitled 2.py"))
                                );
                                if std::env::args()
                                    .any(|arg| arg == "--gallery" || arg == "--matrix")
                                {
                                    cx.spawn(async move |cx| {
                                        if std::env::args().any(|arg| arg == "--gallery") {
                                            gallery(handle, cx).await;
                                            workflows(handle, cx).await;
                                        }
                                        matrix(handle, cx).await;
                                        if cfg!(windows) {
                                            check_window_restore(handle, cx).await;
                                        }
                                        cx.update(|cx| cx.quit());
                                    })
                                    .detach();
                                } else {
                                    cx.quit();
                                }
                            });
                        });
                    });
                })
                .expect("access the workspace");
        });
}
