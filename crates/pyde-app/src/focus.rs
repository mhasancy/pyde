//! Moving the keys from one place to another when a command asks for it.
//!
//! The menu bar that Windows and Linux draw runs a command before its menu
//! closes, and the closing menu then hands the keys back to whatever had them
//! when the command started. Focusing only once would be undone: after Edit >
//! Find & Replace, say, the learner's typing would land in their code instead
//! of the find field. So the focus moves at once, which is all a shortcut
//! needs, and moves again after the menu has closed, but only when the keys
//! went back to where they were when the command started. Anything else that
//! took them since keeps them.

use gpui_kit::*;

/// Where the keys were when a command started.
pub struct CommandFocus(Option<FocusHandle>);

impl CommandFocus {
    /// Notes where the keys are now. Call it before the command opens a
    /// dialog, which takes the keys for itself.
    pub fn now(window: &Window, cx: &App) -> Self {
        Self(window.focused(cx))
    }

    /// Gives the keys to `handle`, and again once a closing menu has put
    /// them back where they were.
    pub fn move_to(self, handle: &FocusHandle, window: &mut Window, cx: &mut App) {
        let before = self.0;
        window.focus(handle, cx);
        if before.as_ref() == Some(handle) {
            return;
        }
        let handle = handle.clone();
        // The menu closes in an effect queued after the command's own, so
        // the check waits until the effect after that.
        window.defer(cx, move |window, cx| {
            window.defer(cx, move |window, cx| {
                if window.focused(cx) == before {
                    window.focus(&handle, cx);
                }
            });
        });
    }
}

/// Gives the keys to `handle` for a command that opens nothing on the way.
pub fn focus_after_command(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    CommandFocus::now(window, cx).move_to(handle, window, cx);
}

/// Runs `open` once the command that asked for it is done, and any menu it
/// was chosen from has closed. A dialog opened before that would stay on
/// screen while the closing menu gave the keys to the code behind it: the
/// learner's typing would change their program, and Escape would not close
/// the dialog.
pub fn after_command(
    window: &mut Window,
    cx: &mut App,
    open: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    window.defer(cx, move |window, cx| window.defer(cx, open));
}
