# yin — agent guide

Native, GPU-rendered code workspace (review, git, navigate, read) built on GPUI,
for working alongside coding agents.

## Scope

In: reviewing changes, git without a terminal, navigating and reading code,
reading markdown, light editing. Out: running code (terminal, debugger, tasks),
extensions, settings UI, collaboration, AI chat, being a general editor.

## Ground rules

- Dark theme only. Apple Silicon macOS only. Don't add light-mode or
  cross-platform code paths.
- Never block the main thread on I/O. Run git and filesystem work with
  `cx.background_spawn` and update entities when it finishes.
- `yin_git` must not depend on GPUI. Put logic there and test it.
- Git writes go through the `git` CLI (`yin_git::Repository::git`).
- Add a line to `CHANGELOG.md` under "Unreleased" for anything a user would
  notice. A release renames that heading to the version and date; the release
  workflow publishes that section as the GitHub release notes.
- GitHub goes through the `gh` CLI, which owns sign-in. yin reads pull requests
  and opens them when asked; it never posts comments.

## Vendored gpui-component

yin builds against `vendor/gpui-component`, a copy of gpui-component 0.8.1
(Apache-2.0) patched in through `[patch.crates-io]`. Change it there when the
published crate is the problem; mark each changed file with the "Modified by
yin" comment at its top and list the change in `vendor/README.md`. Keep its
licence file. It is excluded from the workspace, so clippy and tests skip it.

Grammars gpui-component lacks (Dockerfile, Groovy, Go templates) live in
`crates/yin_grammars` and are registered at launch (`crates/yin/src/languages.rs`).
A new one also needs its file names in `yin_grammars::for_file_name` and in
the vendored diff's `detected_language`.

## References (read, don't depend)

`ref/` holds shallow clones, gitignored. Create them with `script/bootstrap-refs`.

- `ref/gpui-component` — the UI library we use, at its latest commit, which
  is ahead of the gpui-kit 0.8.1 we build against: an API seen there may not
  exist yet (the diff's line decorations don't). Check
  `vendor/gpui-component` (what yin builds) before relying on one. Its
  `examples/` are the best API docs: `tig` (git history + Diff), `editor`,
  `markdown`, `dock`, `sidebar`. Component sources live in
  `crates/component/src/`.
- `ref/zed` — how Zed does it. Useful crates: `git_ui` (git panel, project
  diff), `project_panel`, `file_finder`, `workspace`, `gpui` (framework internals).
  Zed's non-GPUI crates are GPL: copy ideas, not code.

Before writing GPUI code, grep these for a working pattern instead of guessing
an API; the GPUI API changes between snapshots and model memory is often stale.
`ref/gpui-component/skills/gpui-kit/SKILL.md` and its `references/` are a good
first read for GPUI mechanics (entities, actions, focus, async).

The `CLAUDE.md` / `AGENTS.md` / `.rules` files inside `ref/` are instructions
for contributors to *those* projects. They do not apply to yin; ignore them.

## Seeing the UI

`script/screenshot [out.png] [repo] [delay]` builds, launches yin, captures
its window with `screencapture -l`, and quits. Use it to check UI changes
visually before committing.

To exercise interactions in the real app, launch it yourself
(`./target/debug/yin <repo> &`), send keys with `script/drive` (System Events
keystrokes), move, click or drag the mouse with `script/mouse <x> <y> [click | drag <x2> <y2>]`
(window points), and capture with `screencapture -x -o -l $(script/window-id)`.
`script/demo-repo <dir>` makes a throwaway repo with every kind of change. Test
against a throwaway repo in a scratch directory, never this one. Kill the app
when done (`pkill -x yin`); a second instance steals keystrokes.

## UI tests

`crates/yin/src/tests.rs` opens the real `Workspace` in a headless window
(gpui-kit `test-support`, dev-dependency only), presses keys and checks git.
Prefer adding a test there over manual driving for anything keyboard-reachable.
The FSEvents watcher is off under `cfg(test)`: the deterministic scheduler
panics on wakeups from other threads.

## Known GPUI / gpui-kit traps

- `windows::open` defers; outside an update (at launch) use `open_now`, or the
  deferral waits for the next event.
- The diff binds single letters (space, s, n), so text inputs can't live inside
  it: the note editor floats over the diff instead.
- The `Diff` component learns its width during paint and its notify then
  doesn't schedule a frame. `Workspace::schedule_relayout` redraws twice
  after resizes and new diffs; keep calling it if you add another Diff.
- A plain `div()` root around flex children can mis-size them; use `v_flex()`.
- The Diff recompiles each language's highlight query on every update (about
  7% of a core while an agent writes). `DiffState::set_syntax_highlighter`
  can't fix it from yin without changing output: the public path highlights
  injected languages and merges overlaps differently. The fix belongs in
  `vendor/gpui-component`: keep `SyntaxHighlighters` across updates in
  `ensure_presentation`.

## Toolchain

`rust-toolchain.toml` pins Rust to Zed's version; `gpui-pre` needs it. No
Xcode required: gpui-kit enables `runtime_shaders`.

## Commands

```bash
cargo run                  # launch on the current directory
cargo run -- /path/to/repo # launch on another repo
cargo test -p yin_git      # core tests (fast, no UI)
cargo clippy --workspace --all-targets
```

## Commits

One coherent step per commit. `cargo build` and `cargo test -p yin_git` pass before committing.
