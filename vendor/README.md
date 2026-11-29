# Vendored code

## gpui-component

`gpui-component/` is [gpui-component](https://github.com/longbridge/gpui-component)
0.8.1, as published on crates.io, under the Apache License 2.0
(`gpui-component/LICENSE-APACHE`). The workspace's `[patch.crates-io]` builds
yin against this copy instead of the published crate.

yin changes it where the published crate can't do what yin needs. Every file
yin changed starts with a comment saying so, and each change is listed here:

- **Pinned file headers** (`src/diff/mod.rs`, `src/diff/state.rs`): while a
  file's lines scroll under the top of the diff, its header stays pinned
  there, and the next file's header pushes it out. The header's row is
  split out as `file_header_bar` so the pinned copy reuses it.
- **Find bar keeps typed letters** (`src/input/overlay.rs`, `sync`): typing
  moved the search anchor, which the panel took for a new `cmd-f` and so
  selected its query again, and the next letter replaced it. Only
  `activation_revision`, which every `cmd-f` advances, now counts.

- **Hover cards hide off-screen** (`src/input/popovers/hover_popover.rs`):
  the editor places a range above the visible lines on the first visible
  line, so a hover card stuck to the top after its line scrolled away.
- **File headers fit the visible width** (`src/diff/mod.rs`,
  `render_file_header`): they stay put against horizontal scrolling, so their
  counts and buttons aren't past the end of the longest line.
- **Jumps clear the pinned header** (`src/diff/state.rs`,
  `clear_pinned_header`): a line scrolled to the top by find, next change or
  keyboard selection lands below the pinned header instead of under it.
- **The + for notes, again** (`src/diff/mod.rs`): on the +/− column between
  the line numbers and the code, and as narrow as that column.
- **Text cursor over diff code** (`src/diff/mod.rs`, `code_line`).
- **More languages in diffs** (`src/diff/presentation.rs`,
  `detected_language`): Dockerfiles, Jenkinsfiles, Groovy, Go templates and
  `.mk` files, matching the grammars `crates/yin_grammars` registers.

To move to a newer gpui-component: copy the new release's crate source here,
then apply the changes above again (`git log -p -- vendor/gpui-component`
shows each one).

## tree-sitter-go-template

`tree-sitter-go-template/` holds the Helm dialect of
[tree-sitter-go-template](https://github.com/ngalaiko/tree-sitter-go-template)
at commit `06b2fd2`, under the MIT licence (`tree-sitter-go-template/LICENSE`):
its generated parser (`src/`) and highlight query (`queries/`), unchanged.
`crates/yin_grammars` compiles it. Its own Rust binding targets tree-sitter
0.19, too old to link with the tree-sitter yin uses.
