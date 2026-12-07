//! Which views are on the rail, which one is on show, and where Output and
//! the views sit. The menus tick the same state the window draws.

use gpui_kit::assets::IconName;
use gpui_kit::*;
use pyde_core::layout::{self, Layout};

use crate::actions::*;
use crate::{appearance, menus};

/// One view of the dock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewId {
    Assistant,
    Birdseye,
    Files,
    Outline,
    ProgramTree,
    Todo,
    Exception,
    Stack,
    Variables,
    Heap,
    Inspector,
    Arguments,
    Plotter,
}

impl ViewId {
    /// Every view, in the order the menu and the rail show them.
    pub const ALL: [ViewId; 13] = [
        ViewId::Assistant,
        ViewId::Birdseye,
        ViewId::Files,
        ViewId::Outline,
        ViewId::ProgramTree,
        ViewId::Todo,
        ViewId::Exception,
        ViewId::Stack,
        ViewId::Variables,
        ViewId::Heap,
        ViewId::Inspector,
        ViewId::Arguments,
        ViewId::Plotter,
    ];

    /// The name the layout file stores.
    pub fn key(self) -> &'static str {
        match self {
            ViewId::Assistant => "assistant",
            ViewId::Birdseye => "birdseye",
            ViewId::Files => "files",
            ViewId::Outline => "outline",
            ViewId::ProgramTree => "tree",
            ViewId::Todo => "todo",
            ViewId::Exception => "exception",
            ViewId::Stack => "stack",
            ViewId::Variables => "variables",
            ViewId::Heap => "heap",
            ViewId::Inspector => "inspector",
            ViewId::Arguments => "args",
            ViewId::Plotter => "plotter",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.key() == key)
    }

    /// The name the learner reads.
    pub fn label(self) -> &'static str {
        match self {
            ViewId::Assistant => "Assistant",
            ViewId::Birdseye => "Bird's Eye Trace",
            ViewId::Files => "Files",
            ViewId::Outline => "Outline",
            ViewId::ProgramTree => "Program Tree",
            ViewId::Todo => "TODO",
            ViewId::Exception => "Exception",
            ViewId::Stack => "Stack",
            ViewId::Variables => "Variables",
            ViewId::Heap => "Heap",
            ViewId::Inspector => "Object Inspector",
            ViewId::Arguments => "Program Arguments",
            ViewId::Plotter => "Plotter",
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            ViewId::Assistant => IconName::Lightbulb,
            ViewId::Birdseye => IconName::Bird,
            ViewId::Files => IconName::Folder,
            ViewId::Outline => IconName::ListTree,
            ViewId::ProgramTree => IconName::Workflow,
            ViewId::Todo => IconName::ListTodo,
            ViewId::Exception => IconName::OctagonAlert,
            ViewId::Stack => IconName::Layers,
            ViewId::Variables => IconName::Variable,
            ViewId::Heap => IconName::Database,
            ViewId::Inspector => IconName::Search,
            ViewId::Arguments => IconName::Keyboard,
            ViewId::Plotter => IconName::ChartNoAxesColumn,
        }
    }

    /// Views for teachers and curious learners, kept under View > Views >
    /// More Views so the first list stays short.
    pub fn is_more(self) -> bool {
        matches!(
            self,
            ViewId::ProgramTree
                | ViewId::Todo
                | ViewId::Exception
                | ViewId::Heap
                | ViewId::Inspector
        )
    }

    /// The menu command that ticks or unticks the view.
    pub fn toggle_action(self) -> Box<dyn Action> {
        match self {
            ViewId::Assistant => Box::new(ToggleAssistant),
            ViewId::Birdseye => Box::new(ShowBirdseye),
            ViewId::Files => Box::new(ShowFiles),
            ViewId::Outline => Box::new(ShowOutline),
            ViewId::ProgramTree => Box::new(ShowProgramTree),
            ViewId::Todo => Box::new(ShowTodo),
            ViewId::Exception => Box::new(ShowException),
            ViewId::Stack => Box::new(ShowStack),
            ViewId::Variables => Box::new(ShowVariables),
            ViewId::Heap => Box::new(ShowHeap),
            ViewId::Inspector => Box::new(ShowInspector),
            ViewId::Arguments => Box::new(ShowArguments),
            ViewId::Plotter => Box::new(ShowPlotter),
        }
    }
}

/// The layout, shared by the window and the menus.
pub struct Panels(pub Layout);

impl Global for Panels {}

/// Reads the layout from disk, unless the app runs without saving (tests).
pub fn install(cx: &mut App) {
    let layout = if appearance::persist(cx) {
        layout::load()
    } else {
        Layout::default()
    };
    cx.set_global(Panels(layout));
}

pub fn layout(cx: &App) -> &Layout {
    &cx.global::<Panels>().0
}

/// The views on the rail, in their fixed order.
pub fn open_views(layout: &Layout) -> Vec<ViewId> {
    ViewId::ALL
        .into_iter()
        .filter(|view| layout.views.iter().any(|key| key == view.key()))
        .collect()
}

/// A single open view already has its name and hide control in its header.
pub fn needs_rail(layout: &Layout) -> bool {
    active(layout).is_none() || open_views(layout).len() > 1
}

/// The view on show beside the rail, if one is.
pub fn active(layout: &Layout) -> Option<ViewId> {
    layout
        .active
        .as_deref()
        .and_then(ViewId::from_key)
        .filter(|view| layout.views.iter().any(|key| key == view.key()))
}

/// Changes the layout and saves it. The menus are rebuilt only when
/// something they tick has changed, not for each letter of the arguments.
pub fn change(cx: &mut App, edit: impl FnOnce(&mut Layout)) {
    let before = layout(cx).clone();
    let mut after = before.clone();
    edit(&mut after);
    if before == after {
        return;
    }
    if appearance::persist(cx)
        && let Err(error) = layout::save(&after)
    {
        eprintln!("PyDE could not save the layout: {error}");
    }
    let menus_changed = before.views != after.views
        || before.swapped != after.swapped
        || before.output_open != after.output_open;
    cx.set_global(Panels(after));
    if menus_changed {
        menus::install(cx);
    }
}

/// Puts a view on show, adding it to the rail when it is not there.
pub fn show(view: ViewId, cx: &mut App) {
    change(cx, |layout| add(layout, view));
}

fn add(layout: &mut Layout, view: ViewId) {
    if !layout.views.iter().any(|key| key == view.key()) {
        layout.views.push(view.key().into());
    }
    layout.active = Some(view.key().into());
}

/// Ticks or unticks a view, as its menu item does. Unticking the one on
/// show puts another on top.
pub fn toggle(view: ViewId, cx: &mut App) {
    change(cx, |layout| toggle_in(layout, view));
}

fn toggle_in(layout: &mut Layout, view: ViewId) {
    if !layout.views.iter().any(|key| key == view.key()) {
        add(layout, view);
        return;
    }
    layout.views.retain(|key| key != view.key());
    if layout.active.as_deref() == Some(view.key()) {
        layout.active = open_views(layout).first().map(|view| view.key().into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn rail_returns_when_the_only_view_is_collapsed() {
        let mut layout = Layout {
            views: vec!["assistant".into()],
            ..Layout::default()
        };
        assert!(!needs_rail(&layout));
        layout.active = None;
        assert!(needs_rail(&layout));
        add(&mut layout, ViewId::Outline);
        assert!(needs_rail(&layout));
    }

    #[test]
    fn a_layout_from_before_notes_went_keeps_its_other_views() {
        let layout = Layout {
            views: vec!["notes".into(), "files".into()],
            active: Some("notes".into()),
            ..Layout::default()
        };
        assert_eq!(open_views(&layout), [ViewId::Files]);
        assert_eq!(active(&layout), None);
    }

    #[test]
    fn each_view_has_its_own_name() {
        for view in ViewId::ALL {
            assert_eq!(ViewId::from_key(view.key()), Some(view));
        }
    }

    #[test]
    fn unticking_the_view_on_show_puts_another_on_top() {
        let mut layout = Layout {
            views: vec!["assistant".into()],
            ..Layout::default()
        };
        toggle_in(&mut layout, ViewId::Files);
        assert_eq!(active(&layout), Some(ViewId::Files));
        toggle_in(&mut layout, ViewId::Files);
        assert_eq!(active(&layout), Some(ViewId::Assistant));
        toggle_in(&mut layout, ViewId::Assistant);
        assert_eq!(active(&layout), None);
        assert!(open_views(&layout).is_empty());
    }
}
