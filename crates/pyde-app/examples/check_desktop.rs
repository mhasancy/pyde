//! Exercise a real desktop window. CI runs this on each native renderer.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::*;
use pyde_app::actions::{NewFile, UseDark};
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
    if let Some(dir) = std::env::args_os().nth(1) {
        window
            .render_to_image()
            .expect("capture the window")
            .save(std::path::Path::new(&dir).join(format!("{name}.png")))
            .expect("save the screenshot");
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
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
            window
                .update(cx, |_, window, _cx| {
                    window.activate_window();
                    window.on_next_frame(|window, cx| {
                        assert!(!cx.theme().is_dark());
                        check_frame(window, cx, "light");
                        window.dispatch_action(Box::new(UseDark), cx);
                        window.on_next_frame(|window, cx| {
                            assert!(cx.theme().is_dark());
                            check_frame(window, cx, "dark");
                            window.dispatch_action(Box::new(NewFile), cx);
                            window.on_next_frame(|window, cx| {
                                assert!(
                                    window
                                        .find_all_by_role(Role::Tab)
                                        .iter()
                                        .any(|tab| tab.label() == Some("untitled 2.py"))
                                );
                                cx.quit();
                            });
                        });
                    });
                })
                .expect("access the workspace");
        });
}
