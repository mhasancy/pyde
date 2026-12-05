//! Exercise a real desktop window. CI runs this on each native renderer.

use std::time::{Duration, Instant};

use gpui_kit::component::{ActiveTheme as _, WindowExt as _};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::*;
use pyde_app::actions::*;
use pyde_app::panels::{self, ViewId};
use pyde_core::{settings::Settings, theme::Mode};

fn check_frame(window: &mut Window, cx: &mut App, name: &str) {
    window.render_frame(cx);
    let run = window.find("run");
    assert_eq!(run.label(), Some("Run"));
    assert!(run.visible());
    assert!(!window.painted_quads().is_empty());
    // GPUI cannot capture a window on Linux, so only the checks above run there.
    if cfg!(target_os = "linux") {
        return;
    }
    if let Some(dir) = std::env::args_os().nth(1).filter(|arg| arg != "--inspect") {
        window
            .render_to_image()
            .expect("capture the window")
            .save(std::path::Path::new(&dir).join(format!("{name}.png")))
            .expect("save the screenshot");
    }
}

/// Walk the production window with a fresh in-memory session. Give deferred
/// menu actions and modal focus restoration an event-loop turn before capture.
async fn gallery(handle: AnyWindowHandle, cx: &mut AsyncApp) {
    for (theme, action) in [
        ("light", Box::new(UseLight) as Box<dyn Action>),
        ("dark", Box::new(UseDark) as Box<dyn Action>),
    ] {
        handle.update(cx, |_, window, cx| window.dispatch_action(action, cx)).unwrap();
        for view in ViewId::ALL {
            handle.update(cx, |_, _, cx| panels::show(view, cx)).unwrap();
            cx.background_executor().timer(Duration::from_millis(50)).await;
            handle.update(cx, |_, window, cx| {
                check_frame(window, cx, &format!("{theme}-{}", view.key()));
                assert!(window.find(SharedString::from(format!("view-{}", view.key()))).visible());
            }).unwrap();
        }
        handle.update(cx, |_, _, cx| panels::show(ViewId::Assistant, cx)).unwrap();
        let dialogs: &[(&str, Box<dyn Action>)] = &[
            ("about", Box::new(About)), ("help", Box::new(ShowHelp)),
            ("history", Box::new(VersionHistory)), ("feedback", Box::new(SendFeedback)),
            ("interpreter", Box::new(ConfigureInterpreter)), ("visualize", Box::new(VisualizeProgram)),
            ("line", Box::new(GoToLine)),
        ];
        for (name, action) in dialogs.iter().map(|(name, action)| (*name, action.boxed_clone()))
            .chain((!pyde_app::platform::IS_MAC).then_some(("settings", Box::new(OpenSettings) as Box<dyn Action>))) {
            handle.update(cx, |_, window, cx| window.dispatch_action(action, cx)).unwrap();
            cx.background_executor().timer(Duration::from_millis(80)).await;
            handle.update(cx, |_, window, cx| {
                assert!(window.has_active_dialog(cx), "{name} opens");
                check_frame(window, cx, &format!("{theme}-{name}"));
                window.press("escape", cx);
            }).unwrap();
            cx.background_executor().timer(Duration::from_millis(40)).await;
            handle.update(cx, |_, window, cx| assert!(!window.has_active_dialog(cx), "{name} closes")).unwrap();
        }
    }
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
                                if std::env::args().any(|arg| arg == "--gallery") {
                                    cx.spawn(async move |cx| {
                                        gallery(handle, cx).await;
                                        cx.update(|cx| cx.quit());
                                    }).detach();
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
