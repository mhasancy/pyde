//! The colours of the app, as egui knows them.

use egui::{Color32, Stroke};

use pyde_core::theme::{Color, Palette};

use crate::editor::EditorTheme;

/// Turn one of the app's colours into an egui colour.
pub fn to_color32(color: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

/// The colours the editor paints with.
pub fn editor_theme(palette: &Palette) -> EditorTheme {
    let color = |name: &str| to_color32(palette.color(name));
    EditorTheme {
        background: to_color32(palette.background),
        gutter: to_color32(palette.chrome),
        gutter_text: color("overlay1"),
        gutter_text_current: color("lavender"),
        current_line: to_color32(palette.foreground.with_alpha(26)),
        selection: to_color32(palette.primary.with_alpha(70)),
        caret: color("rosewater"),
        text: to_color32(palette.foreground),
        comment: color("overlay1"),
        string: color("green"),
        number: color("peach"),
        keyword: color("mauve"),
        function: color("blue"),
        class: color("yellow"),
        attribute: color("blue"),
        parameter: color("maroon"),
        builtin: color("red"),
        decorator: color("yellow"),
        type_name: color("yellow"),
        operator: color("sky"),
        punctuation: color("overlay2"),
        error: to_color32(palette.destructive),
        warning: color("yellow"),
        error_line: to_color32(palette.destructive.with_alpha(38)),
        debug_line: to_color32(palette.color("blue").with_alpha(38)),
    }
}

/// Give egui the colours of the app.
///
/// egui keeps one style for the light theme and one for the dark theme, so
/// both are set. Otherwise half the window would keep the colours of the other
/// one.
///
/// The window's own area is set too: its style was made before the theme was
/// known, so the panels would keep the colours of the last frame.
pub fn apply(ctx: &egui::Context, ui: &mut egui::Ui, palette: &Palette, dark: bool) {
    let theme = if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);
    ctx.set_visuals_of(egui::Theme::Dark, build(palette, true));
    ctx.set_visuals_of(egui::Theme::Light, build(palette, false));
    *ui.visuals_mut() = build(palette, dark);
}

/// The colours of the app, as egui knows them.
fn build(palette: &Palette, dark: bool) -> egui::Visuals {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = to_color32(palette.background);
    visuals.window_fill = to_color32(palette.background);
    visuals.extreme_bg_color = to_color32(palette.background);
    visuals.faint_bg_color = to_color32(palette.chrome);
    visuals.override_text_color = Some(to_color32(palette.foreground));
    visuals.hyperlink_color = to_color32(palette.primary);
    visuals.selection.bg_fill = to_color32(palette.primary.with_alpha(70));
    visuals.selection.stroke = Stroke::new(1.0, to_color32(palette.primary));
    visuals.widgets.active.bg_fill = to_color32(palette.primary);
    visuals.widgets.active.weak_bg_fill = to_color32(palette.primary.with_alpha(120));
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, to_color32(palette.primary_foreground));
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, to_color32(palette.primary));
    visuals.widgets.inactive.bg_fill = to_color32(palette.control);
    visuals.widgets.inactive.weak_bg_fill = to_color32(palette.accent_surface);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, to_color32(palette.foreground));
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, to_color32(palette.control_border));
    visuals.widgets.hovered.bg_fill = to_color32(palette.accent_surface);
    visuals.widgets.hovered.weak_bg_fill = to_color32(palette.accent_surface);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, to_color32(palette.foreground));
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, to_color32(palette.primary));
    visuals.widgets.open.bg_fill = to_color32(palette.accent_surface);
    visuals.widgets.open.weak_bg_fill = to_color32(palette.accent_surface);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, to_color32(palette.foreground));
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, to_color32(palette.primary));
    visuals.error_fg_color = to_color32(palette.destructive);
    visuals.warn_fg_color = to_color32(palette.warning);
    visuals.weak_text_color = Some(to_color32(palette.muted_foreground));
    visuals.weak_text_alpha = 0.75;
    visuals
}

/// The frame of a panel.
///
/// The panel frames are set here, so the chrome colour is the same everywhere:
/// the menu bar, the file tabs, the status bar, the output panel and the dock.
pub fn panel_frame(_palette: &Palette, fill: Color) -> egui::Frame {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(8, 2))
        .fill(to_color32(fill))
}

/// The scale of the whole interface.
pub fn ui_scale(percent: u32) -> f32 {
    percent as f32 / 100.0
}
