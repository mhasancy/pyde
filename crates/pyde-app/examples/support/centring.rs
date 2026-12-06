//! Measures how far the contents of each button, tab and menu item in a
//! captured frame sit from its middle. Shared by the desktop checks.

use gpui_kit::test::TestQueryExt as _;
use gpui_kit::*;

/// How far the contents of each button, tab and menu item sit from its
/// middle, in screen pixels: one line per control, right and down positive.
/// Text is measured from the top of its tallest letter to its baseline, the
/// part a reader sees as the word, so a `p` or `y` does not pull it down.
pub fn centring(
    window: &Window,
    (width, height): (u32, u32),
    pixel: impl Fn(u32, u32) -> [u8; 4],
) -> String {
    let scale = window.scale_factor();
    let mut report = String::new();
    for element in window.elements() {
        let Some(role) = element.role() else { continue };
        if !matches!(
            role,
            Role::Button | Role::Tab | Role::MenuItem | Role::RadioButton
        ) || !element.visible()
        {
            continue;
        }
        let bounds = element.bounds();
        let x0 = (bounds.origin.x.as_f32() * scale).round() as i64;
        let y0 = (bounds.origin.y.as_f32() * scale).round() as i64;
        let x1 = ((bounds.origin.x + bounds.size.width).as_f32() * scale).round() as i64;
        let y1 = ((bounds.origin.y + bounds.size.height).as_f32() * scale).round() as i64;
        let (w, h) = (x1 - x0, y1 - y0);
        if w < 12 || h < 12 || h as f32 > 60. * scale || x0 < 0 || y0 < 0 {
            continue;
        }
        if x1 > width as i64 || y1 > height as i64 {
            continue;
        }
        let inset = (2. * scale).round() as i64;
        // The fill is the colour most of the control's inner edge has.
        let mut counts = std::collections::HashMap::new();
        for x in x0 + inset..x1 - inset {
            for y in [y0 + inset, y1 - 1 - inset] {
                *counts.entry(pixel(x as u32, y as u32)).or_insert(0) += 1;
            }
        }
        for y in y0 + inset..y1 - inset {
            for x in [x0 + inset, x1 - 1 - inset] {
                *counts.entry(pixel(x as u32, y as u32)).or_insert(0) += 1;
            }
        }
        let Some((fill, _)) = counts.into_iter().max_by_key(|(_, count)| *count) else {
            continue;
        };
        let inner = inset + 1;
        let mut rows = vec![0u32; h as usize];
        let (mut left, mut right) = (i64::MAX, i64::MIN);
        for y in y0 + inner..y1 - inner {
            for x in x0 + inner..x1 - inner {
                let p = pixel(x as u32, y as u32);
                let distance: i32 = (0..3).map(|c| (p[c] as i32 - fill[c] as i32).abs()).sum();
                if distance > 45 {
                    rows[(y - y0) as usize] += 1;
                    left = left.min(x);
                    right = right.max(x);
                }
            }
        }
        let busiest = rows.iter().copied().max().unwrap_or(0);
        if busiest == 0 {
            continue;
        }
        let top = rows.iter().position(|&count| count > 0).unwrap() as i64;
        let base = rows
            .iter()
            .rposition(|&count| count * 5 >= busiest)
            .unwrap() as i64;
        let dx = (left + right + 1) as f32 / 2. - (x0 + x1) as f32 / 2.;
        let dy = (y0 + top + y0 + base + 1) as f32 / 2. - (y0 + y1) as f32 / 2.;
        report.push_str(&format!(
            "{role:?}\t{}\t{dx:.1}\t{dy:.1}\t{w}x{h}\n",
            element.label().unwrap_or("")
        ));
    }
    report
}
