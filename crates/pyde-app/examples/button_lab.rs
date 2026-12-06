//! Drives PyDE's buttons the way a learner does and measures what they show:
//! where each label sits, how the fill eases under the pointer, how far a
//! pressed button sinks, and whether the focus ring waits for the keyboard.
//!
//! `button_lab <folder>` saves a screenshot of each step beside a report,
//! `buttons.txt`, and prints the report. Set `LAB_REM` to try another
//! interface size; 14 is 100 %.

use std::time::Duration;

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::*;
use pyde_app::components::{icon_button, label_button, u};
use pyde_core::{settings::Settings, theme::Mode};

#[path = "support/centring.rs"]
mod centring;

struct Lab;

impl Render for Lab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rem: f32 = std::env::var("LAB_REM")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(14.);
        window.set_rem_size(px(rem));
        v_flex()
            .size_full()
            .p(u(24.))
            .gap(u(16.))
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .text_size(cx.theme().font_size)
            .child(
                h_flex()
                    .gap(u(16.))
                    .child(label_button("lab-ok", "OK").primary().min_w(u(80.)))
                    .child(label_button("lab-close", "Close").min_w(u(80.)))
                    .child(label_button("lab-cancel", "Cancel").ghost().min_w(u(80.)))
                    .child(label_button("lab-stop", "Stop").danger().min_w(u(80.))),
            )
            .child(
                h_flex()
                    .gap(u(16.))
                    .child(icon_button(
                        "lab-files",
                        gpui_kit::assets::IconName::Folder,
                        "Files",
                    ))
                    .child(label_button("lab-save", "Save my program").primary()),
            )
    }
}

/// A captured frame, kept apart from the `image` crate's types.
struct Frame {
    width: u32,
    height: u32,
    pixels: Vec<[u8; 4]>,
}

impl Frame {
    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let (x, y) = (x.min(self.width - 1), y.min(self.height - 1));
        self.pixels[(y * self.width + x) as usize]
    }

    /// The colour at a point given in window pixels.
    fn at(&self, at: Point<Pixels>, scale: f32) -> [u8; 4] {
        self.pixel(
            (at.x.as_f32() * scale) as u32,
            (at.y.as_f32() * scale) as u32,
        )
    }

    /// How wide `fill` runs along the button's middle row, in screen pixels.
    fn fill_width(&self, bounds: Bounds<Pixels>, scale: f32, fill: [u8; 4]) -> u32 {
        let y = ((bounds.origin.y + bounds.size.height / 2.).as_f32() * scale) as u32;
        let x0 = ((bounds.origin.x.as_f32() - 4.) * scale).max(0.) as u32;
        let x1 = (((bounds.origin.x + bounds.size.width).as_f32() + 4.) * scale) as u32;
        (x0..x1)
            .filter(|&x| {
                let p = self.pixel(x, y);
                (0..3)
                    .map(|c| (p[c] as i32 - fill[c] as i32).abs())
                    .sum::<i32>()
                    < 24
            })
            .count() as u32
    }
}

fn capture(window: &mut Window, dir: &std::path::Path, name: &str) -> Frame {
    let image = window.render_to_image().expect("capture");
    image.save(dir.join(format!("{name}.png"))).expect("save");
    Frame {
        width: image.width(),
        height: image.height(),
        pixels: image.pixels().map(|p| p.0).collect(),
    }
}

fn mouse_move(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position,
        pressed_button: None,
        modifiers: Modifiers::default(),
    })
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
            let bounds = Bounds::centered(None, size(px(640.), px(200.)), cx);
            let handle: AnyWindowHandle = cx
                .open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    },
                    |_, cx| cx.new(|_| Lab),
                )
                .expect("open the lab")
                .into();
            cx.spawn(async move |cx| {
                let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("a folder"));
                let executor = cx.background_executor().clone();
                let wait = |ms| executor.timer(Duration::from_millis(ms));
                let mut report = String::new();
                wait(400).await;

                // At rest, and where each label sits.
                let (ok, scale) = handle
                    .update(cx, |_, window, _| {
                        (window.find_by_label("OK").bounds(), window.scale_factor())
                    })
                    .unwrap();
                let side = point(ok.origin.x + px(5.), ok.origin.y + ok.size.height / 2.);
                let centre = point(
                    ok.origin.x + ok.size.width / 2.,
                    ok.origin.y + ok.size.height / 2.,
                );
                let rest = handle
                    .update(cx, |_, window, _| {
                        let frame = capture(window, &dir, "1-rest");
                        let size = (frame.width, frame.height);
                        report.push_str(&centring::centring(window, size, |x, y| {
                            frame.pixel(x, y)
                        }));
                        frame.at(side, scale)
                    })
                    .unwrap();
                report.push_str(&format!("rest fill {rest:?}\n"));

                // The pointer arrives on OK: the fill eases toward hover.
                handle
                    .update(cx, |_, window, cx| window.dispatch_event(mouse_move(centre), cx))
                    .unwrap();
                let mut hovered = rest;
                for (ms, name) in [(30, "2-hover-30ms"), (300, "3-hover-done")] {
                    wait(ms).await;
                    hovered = handle
                        .update(cx, |_, window, _| capture(window, &dir, name).at(side, scale))
                        .unwrap();
                    report.push_str(&format!("{name} fill {hovered:?}\n"));
                }
                let wide = handle
                    .update(cx, |_, window, _| {
                        capture(window, &dir, "3-hover-done").fill_width(ok, scale, hovered)
                    })
                    .unwrap();

                // Pressed: the fill sinks to 97 %.
                handle
                    .update(cx, |_, window, cx| {
                        window.dispatch_event(
                            PlatformInput::MouseDown(MouseDownEvent {
                                button: MouseButton::Left,
                                position: centre,
                                modifiers: Modifiers::default(),
                                click_count: 1,
                                first_mouse: false,
                            }),
                            cx,
                        )
                    })
                    .unwrap();
                wait(300).await;
                let (pressed, narrow) = handle
                    .update(cx, |_, window, _| {
                        let frame = capture(window, &dir, "4-pressed");
                        let probe = point(centre.x, ok.origin.y + px(5.));
                        let fill = frame.at(probe, scale);
                        (fill, frame.fill_width(ok, scale, fill))
                    })
                    .unwrap();
                report.push_str(&format!(
                    "pressed fill {pressed:?}; fill {wide} px wide under the pointer, {narrow} px pressed\n"
                ));
                handle
                    .update(cx, |_, window, cx| {
                        window.dispatch_event(
                            PlatformInput::MouseUp(MouseUpEvent {
                                button: MouseButton::Left,
                                position: centre,
                                modifiers: Modifiers::default(),
                                click_count: 1,
                            }),
                            cx,
                        );
                        window.dispatch_event(mouse_move(point(px(600.), px(190.))), cx);
                    })
                    .unwrap();
                wait(300).await;

                // A click leaves no ring; Tab brings one.
                let before = handle
                    .update(cx, |_, window, _| {
                        let frame = capture(window, &dir, "5-after-click");
                        frame.at(point(ok.origin.x - px(3.), centre.y), scale)
                    })
                    .unwrap();
                handle
                    .update(cx, |_, window, cx| {
                        // A key press makes the keyboard the last input; the lab
                        // has no workspace to move focus on Tab, so move it here.
                        window.dispatch_keystroke(Keystroke::parse("shift").unwrap(), cx);
                        window.focus_next(cx);
                    })
                    .unwrap();
                wait(300).await;
                let (after, focused) = handle
                    .update(cx, |_, window, _| {
                        let frame = capture(window, &dir, "6-after-tab");
                        let focused: Vec<String> = window
                            .elements()
                            .iter()
                            .filter(|element| element.focused() == Some(true))
                            .filter_map(|element| element.label().map(str::to_string))
                            .collect();
                        (frame.at(point(ok.origin.x - px(3.), centre.y), scale), focused)
                    })
                    .unwrap();
                report.push_str(&format!(
                    "left of OK after a click {before:?}, after Tab {after:?}; focused {focused:?}\n"
                ));

                print!("{report}");
                std::fs::write(dir.join("buttons.txt"), report).expect("save");
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
}
