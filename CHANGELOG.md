# Changelog

What changed in each release. Unreleased changes collect at the top until the
next version.

## Unreleased

## 0.7.0 — 2026-11-29

- Highlighting for Java, Makefiles, Dockerfiles, Jenkinsfiles and Groovy,
  and Go templates such as Helm's `.tpl` files, along with C, C++, C#, Ruby,
  Kotlin, Swift, Scala, PHP, Lua, SQL, Zig and others whose grammars weren't
  switched on.
- Generated files fold in the diffs, as on GitHub, with a "Generated" tag:
  anything `.gitattributes` marks `linguist-generated`, plus lockfiles,
  minified bundles and protobuf output. `linguist-generated=false` opts a file
  back in.
- A commit's page on GitHub (or another host) opens from the link beside its
  hash in History.
- File headers in the diff stay within the window's width, so their counts and
  buttons don't scroll off past a long line.
- The + for a note sits on the column between the line numbers and the code,
  as on GitHub, covering neither.
- Diff code shows the text cursor.
- `cmd-f` in the changes starts from the selected text.
- A button at the right of the title bar hides or shows the sidebar
  (`cmd-b`).
- Stashes no longer show in the Changes list; stash and pop the latest from
  the git menu, the palette, `s` and `shift-s`.
- Fixed: a line jumped to by find or next change could land under the pinned
  file header.
- Fixed: inline blame and hover cards stuck to the top of the file once their
  line scrolled out of view.

## 0.6.0 — 2026-11-05

- Inline blame, as in Zed: the cursor's line in a file shows who last changed
  it, when, and the commit's message. Unsaved lines read as uncommitted.
- Each file in the changes diff has a Viewed tick, as on GitHub: ticking it
  marks the file reviewed and folds it; it opens again when the file changes.
  An Open button beside it opens the file at its first change.
- `alt-enter` / `alt-space` open the file at the diff line you last clicked,
  not only at a selected line.
- Edit a review note with the pencil on its card.
- A run of commits shows only the newest message, with "Show N more".
- A file's header stays pinned at the top of the diff while you scroll
  through its lines, until the next file's header pushes it away.
- The + for a review note appears over the line number instead of over the
  code.
- Fixed: letters typed right after `cmd-f` in a file could replace each other
  in the find bar.
- Fixed: double-click and drag backwards in a file didn't select whole words.
- Fixed: the underline under the selected sidebar tab sat off to the left.

## 0.5.1 — 2026-11-04

- Double-click and drag in a file selects whole words, as in the diff.
- yin checks for a new release at launch and every six hours. When one is
  out, an "Update to …" button in the title bar shows what's new, then
  downloads it, checks it against its published checksum, swaps the app in
  place and restarts. "Check for Updates…" is in the yin menu and the palette.

## 0.5.0 — 2026-11-03

- Fixed: gopls (and any server without a `--version` flag) was reported as
  not installed. Language servers now also get your shell's full PATH.
- Open files reload when they change on disk and keep your place; a file only
  counts as edited when you change it. Saving over a file that changed on disk
  asks first, instead of the old Reload banner.
- A long branch name truncates instead of pushing the git bar's buttons.
- Git's merge message leaves the commit box once the merge is committed or
  aborted, even outside yin.
- Buttons and tabs show a pointing-hand cursor.
- `cmd-=` / `cmd--` / `cmd-0` make all text bigger, smaller or the default,
  in every window, and are remembered.
- Opening a search result centres its line and highlights the search's
  matches in the file. Selecting text in a file highlights its other
  occurrences.
- A bar above each diff: file and line counts, find in the changes (`cmd-f`),
  and collapse or expand every file. Each file in the changes diff can show
  its whole text, with unchanged stretches folded and expandable; commit and
  branch diffs always can.
- Drag tabs to reorder them.
- Drag the commit box's top edge to make it taller or shorter; its height is
  remembered per repository.
- `alt-space` (or `alt-enter`) opens the file at the diff's selected line, or
  the selected file at its first change.

## 0.4.2 — 2026-10-31

- Review notes follow their code as an agent edits: a note moves with its
  lines, and when they change or disappear it's marked outdated, shown at the
  top of its file with the code it was about, and flagged in the prompt. Notes
  written on commits in History show wherever their code appears there.

## 0.4.1 — 2026-10-31

- A changelog, used for the release notes.
- Fixed: the sidebar came back wider after `cmd-b` hid and showed it.
- The stack above History shows each layer's commit count dimmed, apart from
  the branch name.

## 0.4.0 — 2026-10-31

- **Commit ranges.** Shift-click or shift-↑↓ in History selects a run of
  commits and shows what they changed together.
- **Branch comparison.** `c` in History (or "Compare with branch…" in the git
  bar's menu) lists only this branch's commits since another, and its whole
  change from where they split.
- **Stacks.** When the branch sits on other branches, the stack shows above the
  History list; each layer opens its own change.
- **Review notes.** Press `n` on selected diff lines, or the + beside a line, to
  leave a note. Notes show inline, stay on your Mac, and "Copy as prompt"
  (`cmd-alt-c`) hands them all to an agent at once.
- **Pull requests** through the GitHub CLI: the branch's PR and its open
  threads in the git bar, its review threads inline in its diff, and a dialog
  that pushes and opens a new one. A stacked branch targets the branch below.
  yin never posts comments.
- **Find in the markdown preview** with `cmd-f`.
- Fixed: `yin.app/Contents/MacOS/yin <repo>`, run directly, opened no window.

## 0.3.0 — 2026-10-31

- **One app, one window per repository.** The `yin` command and the Dock hand
  folders to the running app; opening a repository again brings its window
  forward, and closing the last window keeps yin running.
- **Repository switcher** (`cmd-o`), and `cmd-shift-space` from any app: recent
  repositories and the ones in your code folders.
- Lighter while an agent writes: refreshes wait for 300 ms of quiet and skip
  work nothing shows. CPU during steady writing went from about 32% to 13%.

## 0.2.1 — 2026-10-31

- The status bar is gone; errors and diagnostics counts sit in the title bar.
- The first window fits the screen instead of opening at a fixed size.

## 0.2.0 — 2026-10-31

- **One review diff.** The Changes tab always shows every change in one
  scrolling diff; picking a file jumps to it, and lines or hunks stage (or
  unstage) right there.
- **Git bar** above the commit box with the branch, fetch, pull, push and a
  menu holding every other git action.
- Files tab first; sidebar tabs with icons.
- Quieter commit hashes, copyable commit messages and hashes.

## 0.1.1 — 2026-10-30

- Third-party licence notices ship with the app.

## 0.1.0 — 2026-10-30

First release.

- Changes, staged and unstaged, with a live syntax-highlighted diff; stage
  files, hunks or lines; commit and amend.
- Fetch, pull and push; branches, stashes, merge conflicts, rebases.
- History, file history and blame; worktree picker.
- File tree, fuzzy file finder, project search, rendered markdown, light
  editing.
- Go to definition, references, hover and diagnostics through language servers.
- "Since last review" marks, a command palette, and keys you can rebind.
