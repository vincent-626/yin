//! The command palette (cmd-shift-p): every action by name, with its key.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::{IndexPath, command::Command, command::CommandItem};
use gpui_kit::{Action, px};

use super::*;

/// Builds an action; a fresh one per use, since actions are boxed values.
type MakeAction = fn() -> Box<dyn Action>;

/// Each entry's label and a constructor for its action.
fn commands() -> Vec<(&'static str, MakeAction)> {
    vec![
        ("Commit", || Box::new(Commit)),
        ("Write commit message", || Box::new(FocusCommitMessage)),
        ("Stage all", || Box::new(StageAll)),
        ("Unstage all", || Box::new(UnstageAll)),
        ("Stage or unstage file", || Box::new(ToggleStaged)),
        ("Discard file", || Box::new(Discard)),
        ("Mark file reviewed", || Box::new(ToggleReviewed)),
        ("Mark everything reviewed", || Box::new(MarkAllReviewed)),
        ("Hide or show reviewed files", || {
            Box::new(ToggleHideReviewed)
        }),
        ("Switch branch", || Box::new(SwitchBranch)),
        ("Switch worktree", || Box::new(SwitchWorktree)),
        ("Compare with branch", || Box::new(CompareBranch)),
        ("Add review note", || Box::new(AddNote)),
        ("Copy review notes as prompt", || Box::new(CopyReviewPrompt)),
        ("Delete all review notes", || Box::new(ClearNotes)),
        ("Open pull request", || Box::new(CreatePullRequest)),
        ("Review pull request", || Box::new(ReviewPullRequest)),
        ("Pull request in browser", || Box::new(OpenPullRequest)),
        ("Fetch", || Box::new(Fetch)),
        ("Pull", || Box::new(Pull)),
        ("Push", || Box::new(Push)),
        ("Stash all changes", || Box::new(StashPush)),
        ("Pop the latest stash", || Box::new(StashPop)),
        ("Show changes", || Box::new(ShowChanges)),
        ("Show history", || Box::new(ShowHistory)),
        ("Show files", || Box::new(ShowFiles)),
        ("Search the project", || Box::new(ProjectSearch)),
        ("Go to file", || Box::new(FindFile)),
        ("Go to line", || Box::new(GoToLine)),
        ("Find references", || Box::new(FindReferences)),
        ("File history", || Box::new(FileHistory)),
        ("Blame", || Box::new(ToggleBlame)),
        ("Copy commit hash", || Box::new(CopyCommitHash)),
        ("Save file", || Box::new(SaveFile)),
        ("Close tab", || Box::new(CloseFile)),
        ("Markdown preview / source", || Box::new(TogglePreview)),
        ("Find in markdown preview", || Box::new(FindInPreview)),
        ("Unified / split diff", || Box::new(ToggleDiffMode)),
        ("Find in changes", || Box::new(FindInDiff)),
        ("Collapse or expand all files", || {
            Box::new(ToggleCollapseAll)
        }),
        ("Open file at this line", || Box::new(OpenInFile)),
        ("Toggle sidebar", || Box::new(ToggleSidebar)),
        ("Bigger text", || Box::new(crate::shell::ZoomIn)),
        ("Smaller text", || Box::new(crate::shell::ZoomOut)),
        ("Default text size", || Box::new(crate::shell::ResetZoom)),
        ("Refresh", || Box::new(Refresh)),
        ("Open repository", || Box::new(crate::shell::Open)),
        ("Check for updates", || {
            Box::new(crate::shell::CheckForUpdates)
        }),
        ("Quit", || Box::new(crate::shell::Quit)),
    ]
}

/// `⌘⇧P` style text for an action's binding in any context; the most
/// recently added (a user's keymap) wins.
fn key_hint(action: &dyn Action, cx: &App) -> Option<String> {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    let binding = keymap.bindings_for_action(action).last()?;
    Some(
        binding
            .keystrokes()
            .iter()
            .map(|keystroke| {
                keystroke
                    .display(gpui_kit::OperatingSystem::Mac)
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join(" "),
    )
}

impl Workspace {
    pub(super) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Actions run where focus was, so they behave like their keys.
        let previous = window.focused(cx);
        let palette = self.palette.clone();
        palette.update(cx, |state, cx| state.set_query("", window, cx));
        let items: Vec<CommandItem> = commands()
            .iter()
            .map(|(label, action)| {
                let label = match key_hint(&*action(), cx) {
                    Some(key) => format!("{label}    {key}"),
                    None => (*label).to_owned(),
                };
                CommandItem::new().label(label)
            })
            .collect();
        let focus_on_open = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, window, cx| {
            if focus_on_open.replace(false) {
                let palette = palette.clone();
                window.defer(cx, move |window, cx| {
                    palette.read(cx).focus_handle(cx).focus(window, cx);
                });
            }
            let palette = palette.clone();
            let previous = previous.clone();
            let items = items.clone();
            dialog
                .w(px(560.))
                .p_0()
                .close_button(false)
                .content(move |content, _, cx| {
                    let previous = previous.clone();
                    content.child(
                        Command::new(&palette)
                            .bordered(false)
                            .rounded(cx.theme().radius_lg)
                            .placeholder("Run a command…")
                            .max_h(px(420.))
                            .items(items.clone())
                            .on_confirm(move |index: IndexPath, window, cx| {
                                window.close_dialog(cx);
                                let Some((_, action)) = commands().into_iter().nth(index.row)
                                else {
                                    return;
                                };
                                let previous = previous.clone();
                                window.defer(cx, move |window, cx| {
                                    if let Some(handle) = previous {
                                        handle.focus(window, cx);
                                    }
                                    window.dispatch_action(action(), cx);
                                });
                            }),
                    )
                })
        });
    }
}
