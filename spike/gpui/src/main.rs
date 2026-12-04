//! Phase 1 spike: one window that tries every GPUI Kit piece the real app
//! depends on, so the risky parts are known before phase 3 starts.
//!
//! It checks: native window chrome on each system, the menu in the right
//! place, light and dark switching that follows the system, and a Python
//! editor with an underlined mistake and a highlighted debugger line.
//!
//! With `--scene finished` or `--scene error` it opens `mock.rs` instead: a
//! still picture of the workspace in the PyDE themes, to judge the design.

mod mock;

use std::rc::Rc;

use gpui_kit::base::input::{Diagnostic, DiagnosticSeverity};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{
    Editor, EditorState, LineDecoration, LineDecorationProvider, Position, TabSize,
};
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::theme::{Theme, ThemeMode, ThemeRegistry};
use gpui_kit::component::{ActiveTheme as _, GlobalState, Sizable as _, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

actions!(
    pyde,
    [
        About, NewFile, Open, Save, Quit, RunProgram, Settings, UseLight, UseDark, UseSystem,
    ]
);

const SAMPLE: &str = "\
# A small program with one mistake.
name = input(\"What is your name? \")
print(\"Hello,\", nme)

for number in range(3):
    print(number * 2)
";

/// Which theme the learner picked. `System` follows the computer.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Choice {
    Light,
    Dark,
    System,
}

/// Paints the line the debugger is paused on.
struct PausedLine {
    row: usize,
}

impl LineDecorationProvider for PausedLine {
    fn line_decorations(&self, rows: std::ops::Range<usize>, cx: &App) -> Vec<LineDecoration> {
        if !rows.contains(&self.row) {
            return Vec::new();
        }
        let accent = cx.theme().primary;
        vec![
            LineDecoration::new(self.row)
                .with_background(accent.opacity(0.18))
                .with_gutter_icon(gpui_kit::assets::IconName::ArrowRight.path(), accent),
        ]
    }

    fn has_gutter_icons(&self) -> bool {
        true
    }
}

struct Spike {
    editor: Entity<EditorState>,
    _paused: gpui_kit::component::input::LineDecorationCollection,
    menu_bar: Option<Entity<AppMenuBar>>,
    choice: Choice,
    last_action: SharedString,
    _subscriptions: Vec<Subscription>,
}

impl Spike {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("python")
                .line_number(true)
                .tab_size(TabSize {
                    tab_size: 4,
                    hard_tabs: false,
                })
                .searchable(true)
                .default_value(SAMPLE)
        });

        // The live check would come from `pyde_core::analysis`; here it is fixed.
        editor.update(cx, |state, cx| {
            if let Some(set) = state.diagnostics_mut() {
                set.push(
                    Diagnostic::new(
                        Position::new(2, 17)..Position::new(2, 20),
                        "nme is not defined yet. Did you mean name?",
                    )
                    .with_severity(DiagnosticSeverity::Error),
                );
            }
            cx.notify();
        });
        let paused = editor.update(cx, |state, cx| {
            state.create_line_decorations_collection(Rc::new(PausedLine { row: 4 }), cx)
        });

        // macOS has a global menu bar; everywhere else the menu sits in the title bar.
        let menu_bar = (!cfg!(target_os = "macos")).then(|| AppMenuBar::new(cx));

        let follow_system = cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
            if this.choice == Choice::System {
                Theme::sync_system_appearance(Some(window), cx);
            }
        });

        Self {
            editor,
            _paused: paused,
            menu_bar,
            choice: Choice::System,
            last_action: "Nothing yet".into(),
            _subscriptions: vec![follow_system],
        }
    }

    fn set_choice(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        self.choice = choice;
        apply_choice(choice, window, cx);
        cx.notify();
    }

    fn note(&mut self, what: &str, cx: &mut Context<Self>) {
        self.last_action = what.to_string().into();
        cx.notify();
    }
}

impl Render for Spike {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let system = if cfg!(target_os = "macos") {
            "macOS"
        } else if cfg!(target_os = "windows") {
            "Windows"
        } else {
            "Linux"
        };
        let mode = if theme.is_dark() { "Dark" } else { "Light" };

        let title_bar = TitleBar::new()
            .child(
                h_flex()
                    .gap_2()
                    .when_some(self.menu_bar.clone(), |this, bar| this.child(bar))
                    .when(cfg!(target_os = "macos"), |this| this.pl_16()),
            )
            .child(
                h_flex()
                    .gap_1()
                    .pr_2()
                    .child(
                        Button::new("run")
                            .primary()
                            .small()
                            .label("Run")
                            .on_click(cx.listener(|this, _, _, cx| this.note("Run", cx))),
                    )
                    .child(
                        Button::new("theme")
                            .ghost()
                            .small()
                            .label(format!("{:?}", self.choice))
                            .on_click(cx.listener(|this, _, window, cx| {
                                let next = match this.choice {
                                    Choice::System => Choice::Light,
                                    Choice::Light => Choice::Dark,
                                    Choice::Dark => Choice::System,
                                };
                                this.set_choice(next, window, cx);
                            })),
                    ),
            );

        v_flex()
            .id("spike")
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .on_action(cx.listener(|this, _: &RunProgram, _, cx| this.note("Run (F5)", cx)))
            .on_action(cx.listener(|this, _: &NewFile, _, cx| this.note("New File", cx)))
            .on_action(cx.listener(|this, _: &Open, _, cx| this.note("Open", cx)))
            .on_action(cx.listener(|this, _: &Save, _, cx| this.note("Save", cx)))
            .on_action(cx.listener(|this, _: &Settings, _, cx| this.note("Settings", cx)))
            .on_action(cx.listener(|this, _: &About, _, cx| this.note("About", cx)))
            .on_action(
                cx.listener(|this, _: &UseLight, w, cx| this.set_choice(Choice::Light, w, cx)),
            )
            .on_action(cx.listener(|this, _: &UseDark, w, cx| this.set_choice(Choice::Dark, w, cx)))
            .on_action(
                cx.listener(|this, _: &UseSystem, w, cx| this.set_choice(Choice::System, w, cx)),
            )
            .child(title_bar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(Editor::new(&self.editor).h_full().bordered(false)),
            )
            .child(
                h_flex()
                    .h_7()
                    .px_3()
                    .gap_4()
                    .border_t_1()
                    .border_color(theme.border)
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("{system} · {mode} · {:?}", window.appearance()))
                    .child(format!("Last action: {}", self.last_action)),
            )
    }
}

fn menus() -> Vec<Menu> {
    let mut file_items = vec![
        MenuItem::action("New File", NewFile),
        MenuItem::action("Open…", Open),
        MenuItem::separator(),
        MenuItem::action("Save", Save),
    ];
    // Windows and Linux close the app from the File menu.
    if !cfg!(target_os = "macos") {
        file_items.extend([MenuItem::separator(), MenuItem::action("Exit", Quit)]);
    }
    let file = Menu {
        name: "File".into(),
        items: file_items,
        disabled: false,
    };
    let view = Menu {
        name: "View".into(),
        items: vec![
            MenuItem::action("Light", UseLight),
            MenuItem::action("Dark", UseDark),
            MenuItem::action("Same as My Computer", UseSystem),
        ],
        disabled: false,
    };
    let run = Menu {
        name: "Run".into(),
        items: vec![MenuItem::action("Run Current Script", RunProgram)],
        disabled: false,
    };
    if cfg!(target_os = "macos") {
        // The Mac app menu carries About, Settings and Quit.
        let app = Menu {
            name: "PyDE".into(),
            items: vec![
                MenuItem::action("About PyDE", About),
                MenuItem::separator(),
                MenuItem::action("Settings…", Settings),
                MenuItem::separator(),
                MenuItem::action("Quit PyDE", Quit),
            ],
            disabled: false,
        };
        vec![app, file, view, run]
    } else {
        let tools = Menu {
            name: "Tools".into(),
            items: vec![MenuItem::action("Options…", Settings)],
            disabled: false,
        };
        let help = Menu {
            name: "Help".into(),
            items: vec![MenuItem::action("About PyDE", About)],
            disabled: false,
        };
        vec![file, view, run, tools, help]
    }
}

fn main() {
    // `--theme light|dark` lets a script capture both looks without clicking.
    let start = match std::env::args()
        .skip_while(|a| a != "--theme")
        .nth(1)
        .as_deref()
    {
        Some("light") => Choice::Light,
        Some("dark") => Choice::Dark,
        _ => Choice::System,
    };
    // `--scene finished|error` opens the still picture of the workspace instead.
    let scene = match std::env::args()
        .skip_while(|a| a != "--scene")
        .nth(1)
        .as_deref()
    {
        Some("finished") => Some(mock::Scene::Finished),
        Some("error") => Some(mock::Scene::Error),
        _ => None,
    };
    // Without the asset source, every icon (the window buttons too) is blank.
    // `AllAssets` carries the whole Lucide set; the real app picks only what it uses.
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            use_pyde_themes(cx);

            // `secondary-` only parses when GPUI is told the system, so name the key.
            let primary = if cfg!(target_os = "macos") {
                "cmd"
            } else {
                "ctrl"
            };
            // Key bindings keep `&'static str`; a handful of leaked strings is fine here.
            let key = |rest: &str| -> &'static str {
                Box::leak(format!("{primary}-{rest}").into_boxed_str())
            };
            cx.bind_keys([
                KeyBinding::new(key("n"), NewFile, None),
                KeyBinding::new(key("o"), Open, None),
                KeyBinding::new(key("s"), Save, None),
                KeyBinding::new(key(","), Settings, None),
                KeyBinding::new("f5", RunProgram, None),
                #[cfg(target_os = "macos")]
                KeyBinding::new("cmd-q", Quit, None),
                #[cfg(not(target_os = "macos"))]
                KeyBinding::new("alt-f4", Quit, None),
            ]);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.set_menus(menus());
            // The drawn menu bar reads the same menus as the system one.
            let owned = cx.get_menus().unwrap_or_default();
            GlobalState::global_mut(cx).set_app_menus(owned);

            // The same size as main's screenshots, so the two compare directly.
            let window_size = if scene.is_some() {
                size(px(1282.), px(697.))
            } else {
                size(px(1000.), px(680.))
            };
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, window_size, cx)),
                window_min_size: Some(size(px(640.), px(420.))),
                window_background: if cfg!(target_os = "windows") {
                    WindowBackgroundAppearance::MicaBackdrop
                } else {
                    WindowBackgroundAppearance::Opaque
                },
                ..TitleBar::window_options()
            };
            match scene {
                Some(scene) => {
                    gpui_kit::open_window(options, cx, |window, cx| {
                        apply_choice(start, window, cx);
                        cx.new(|cx| mock::Workspace::new(scene, window, cx))
                    })
                    .expect("the mock window opens");
                }
                None => {
                    gpui_kit::open_window(options, cx, |window, cx| {
                        cx.new(|cx| {
                            let mut spike = Spike::new(window, cx);
                            spike.set_choice(start, window, cx);
                            spike
                        })
                    })
                    .expect("the spike window opens");
                }
            }
            cx.activate(true);
        });
}

/// Registers PyDE Light and PyDE Dark, ported from `main`'s DESIGN.md, as the
/// two themes the app switches between.
fn use_pyde_themes(cx: &mut App) {
    let registry = ThemeRegistry::global_mut(cx);
    registry
        .load_themes_from_str(include_str!("../../../crates/pyde-app/themes/pyde.json"))
        .expect("the PyDE themes parse");
    let light = registry.themes()["PyDE Light"].clone();
    let dark = registry.themes()["PyDE Dark"].clone();
    let theme = Theme::global_mut(cx);
    theme.light_theme = light;
    theme.dark_theme = dark;
}

/// Each system's own interface font, and a monospace font for code.
fn apply_fonts(cx: &mut App) {
    let (ui, mono) = if cfg!(target_os = "macos") {
        (".SystemUIFont", "SF Mono")
    } else if cfg!(target_os = "windows") {
        ("Segoe UI Variable Text", "JetBrains Mono")
    } else {
        (".SystemUIFont", "DejaVu Sans Mono")
    };
    Theme::update(cx, |theme| {
        theme.font_family = ui.into();
        theme.mono_font_family = mono.into();
    });
}

fn apply_choice(choice: Choice, window: &mut Window, cx: &mut App) {
    match choice {
        Choice::Light => Theme::change(ThemeMode::Light, Some(window), cx),
        Choice::Dark => Theme::change(ThemeMode::Dark, Some(window), cx),
        Choice::System => Theme::sync_system_appearance(Some(window), cx),
    }
    apply_fonts(cx);
}
