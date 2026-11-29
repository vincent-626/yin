//! Stashing: push everything, or pop the latest stash.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{Context, Window};

use super::Workspace;

impl Workspace {
    pub(super) fn stash_push(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.status.entries.is_empty() {
            window.push_notification("Nothing to stash.", cx);
            return;
        }
        self.run(|repo| repo.stash_push(None), window, cx);
    }

    /// Pops the latest stash.
    pub(super) fn stash_pop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(stash) = self.stashes.first().cloned() else {
            window.push_notification("No stashes.", cx);
            return;
        };
        self.run(move |repo| repo.stash_pop(&stash), window, cx);
    }
}
