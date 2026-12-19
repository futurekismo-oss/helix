<div align="center">

<h1>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="logo_dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="logo_light.svg">
  <img alt="Helix" height="128" src="logo_light.svg">
</picture>
</h1>

[![Build and push to Cachix](https://github.com/futurekismo-oss/helix/actions/workflows/cachix.yml/badge.svg)](https://github.com/futurekismo-oss/helix/actions/workflows/cachix.yml)
[![Tests](https://github.com/futurekismo-oss/helix/actions/workflows/tests.yml/badge.svg)](https://github.com/futurekismo-oss/helix/actions/workflows/tests.yml)
[![Documentation](https://shields.io/badge/-documentation-452859)](https://docs.helix-editor.com/)
[![Matrix Space](https://img.shields.io/matrix/helix-community:matrix.org)](https://matrix.to/#/#helix-community:matrix.org)

</div>

![Screenshot](./screenshot.png)

A [Kakoune](https://github.com/mawww/kakoune) / [Neovim](https://github.com/neovim/neovim) inspired editor, written in Rust.

This repository is a personal fork of [upstream Helix](https://github.com/helix-editor/helix).
It keeps the upstream editor and adds the changes listed in
"What this fork adds" below. The screenshot above shows the classic upstream
UI. Fork-only options are documented in [book/src/editor.md](./book/src/editor.md)
and [book/src/keymap.md](./book/src/keymap.md) in this repository.

The editing model is very heavily based on Kakoune; during development I found
myself agreeing with most of Kakoune's design decisions.

For more information about upstream Helix, see the [website](https://helix-editor.com) or
[documentation](https://docs.helix-editor.com/).

All upstream shortcuts/keymaps can be found [in the documentation on the website](https://docs.helix-editor.com/keymap.html).

[Troubleshooting](https://github.com/helix-editor/helix/wiki/Troubleshooting)

# What this fork adds

Some additions are on by default. Others sit behind editor settings that
default to `false`, so the classic UI stays unchanged until you turn them on.

## Code folding

Fold ranges come from each language's `folds.scm` query against the
tree-sitter syntax tree. Every language in `runtime/queries` now ships one.
Press `zf` or `Zf` to toggle the innermost fold at the cursor.
The `fold_all` and `unfold_all` commands fold or unfold every fold in the
buffer, and neither has a default keybinding. A folded header keeps the
first line and the closing line visible and shows how many lines are hidden
between them.

The default gutter layout includes a clickable `fold` gutter. It shows an
expanded or collapsed marker on each line that starts a fold, and clicking
the marker toggles that fold. The gutter takes no width when the current
language has no folds, and you can remove `"fold"` from the gutter layout
if you do not want it. Folded state is kept per view. Folds for Rust were
added by this fork, since upstream shipped none for that language.

## Sticky scroll

Set `editor.sticky-scroll` to `true`, or run `:toggle sticky-scroll`, to pin
up to three enclosing syntax context lines at the top of each view while you
scroll. It needs tree-sitter syntax for the language, and it shows nothing at
the top of a file.

## Spellcheck

Set `editor.spellcheck` to `true` to turn spellcheck on for new buffers.
Press `Ctrl-,` to toggle it for the current buffer, or run
`:toggle spellcheck`. The `typos` and `typos-dict` dictionaries are compiled
into the binary, so no external `typos` program runs at edit time.

Known misspellings are underlined. Unknown words are left alone, with one
narrow exception. A word is also flagged when fixing a repeated letter or
one adjacent transposition produces exactly one word from the dictionary
vocabulary. That catches variants missing from the dictionary, such as
`helllo`, without flagging ordinary identifiers. Jump between mistakes with
`]s` and `[s`. The `fix_spellcheck` command replaces the mistake under the
cursor with its first correction, and it has no default keybinding.

## Structural search and replace

The `ast_search` and `ast_replace` commands search and rewrite code by
syntax structure with ast-grep instead of plain text. Compiled-in grammars
cover C, C++, Go, JavaScript, Python, Rust, and TypeScript. Search covers
open buffers and files under the working directory, follows the file picker
ignore rules, and shows hits in a picker with previews. Replace validates
the pattern, prompts for the replacement, then applies every match as a
workspace edit, so files that are not open yet appear as modified buffers
instead of being written to disk directly. The file walk and the search run
off the UI thread. Neither command has a default keybinding, so bind them in
`[keys.normal]` if you want shortcuts.

## Notification history

Status, warning, and error messages are recorded in a history of the last
100 entries, with timestamps. Consecutive duplicates are stored once. Press
`Space-n` to open the `notifications_picker`, which lists entries newest
first with time and severity. Confirming an entry copies its message to your
default yank register.

## Markdown in popups

Hover and info popups render more Markdown than upstream. Tables get
per-column widths and alignments with a header separator. Math renders in
italic with dollar delimiters. Links use the `markup.link.text` style with
an underline. Images show their destination in place of the alt text. Task
list markers render as checkbox glyphs. Parsed popup text is cached per
theme, since hover popups re-render on every frame.

## Modern UI

Set `editor.modern-ui` to `true`, or run `:toggle modern-ui`, to switch to a
framed layout with a one-cell margin and rounded borders around popups,
menus, pickers, and info boxes. The frame color comes from the
`ui.modern-frame` theme scope and falls back to `ui.window`. Enabling this
reserves a one-cell margin, so the text area shrinks by one cell on each
side. The statusline sits directly above the frame bottom border.

The statusline renders as powerline segments. The mode, file name, and
file type become solid colored chips with slanted separators between
segments. Center segments join the left chip cluster instead of floating
in the middle of the bar. A small label in the top right of each view
shows the file icon, name, and diagnostic counts, dimmed when the view is
inactive, and a muted path breadcrumb sits in the top left. When the
bufferline is visible, its row shows a top bar with mode, project, and
branch chips on the left, the active buffer in the center with other open
buffers next to it, and the file type with its diagnostic count and the
current date and time on the right.

Two related options complete the look:

```toml
[editor]
sidebar = true

[editor.indent-guides]
render = true
scope = true
chunk = true
animate = true
```

The sidebar is a file tree on the left. Toggle it with `<space>t` or
`:sidebar-toggle` and focus it with `<space>T` or a click. While focused,
`j` and `k` move, `Enter` opens or expands, `a` and `A` create a file or
folder, `r` renames, and `d` deletes after confirmation. The indent guide
options highlight the scope enclosing the cursor, draw chunk corners
around it, and animate the highlight expanding outward from the cursor
over 400 ms.

## Performance and build settings

Release builds use fat LTO, one codegen unit, `opt-level = 3`, and stripped
symbols. A release build takes longer and uses more memory in exchange for a
faster binary. At runtime, sticky lines are memoized, fold and spellcheck
ranges are carried through edits and recomputed on idle, and Markdown popup
parsing is cached. AST search no longer walks the disk on the UI thread.

## Turning the fork options on

```toml
[editor]
spellcheck = true
modern-ui = true
sticky-scroll = true
```

`spellcheck` can also be toggled per buffer with `Ctrl-,`. New keybindings
from this fork are `zf` and `Zf` for folding, `Space-n` for notification
history, and `]s` and `[s` for moving between spelling mistakes. See
[book/src/keymap.md](./book/src/keymap.md) for the full list.

# Features from upstream Helix

- Vim-like modal editing
- Multiple selections
- Built-in language server support
- Smart, incremental syntax highlighting and code editing via tree-sitter

Although it's primarily a terminal-based editor, I am interested in exploring
a custom renderer (similar to Emacs) using wgpu.

Note: Only certain languages have indentation definitions at the moment. Check
`runtime/queries/<lang>/` for `indents.scm`.

# Installation

This fork has no releases of its own, and upstream packages do not contain
the fork changes above. Build this repository to get them.

```sh
git clone https://github.com/futurekismo-oss/helix
cd helix
cargo install --path helix-term --locked
```

See [book/src/building-from-source.md](./book/src/building-from-source.md) in
this repository for runtime setup and other build options. For upstream Helix
without the fork changes, use the
[upstream installation documentation](https://docs.helix-editor.com/install.html).

## Nix

CI builds the Nix flake on every push to `master` and pushes the result to
the public `futurekismo-helix` Cachix cache. Nix users can add that cache to
their flake `nixConfig`.

```nix
nixConfig = {
  extra-substituters = [ "https://futurekismo-helix.cachix.org" ];
  extra-trusted-public-keys = [
    "futurekismo-helix.cachix.org-1:cyC8nLftJenoRbI9mlNtZDgRFF2wEyPG8vzfbuJWzcs="
  ];
};
```

Then build with `nix build .#default`.

# Contributing

Contributing guidelines can be found [here](./docs/CONTRIBUTING.md).

# Getting help

Fork-specific bugs and questions belong in
[this fork's issues](https://github.com/futurekismo-oss/helix/issues). For
upstream Helix, your question might already be answered on the
[FAQ](https://github.com/helix-editor/helix/wiki/FAQ).

Discuss the project on the community [Matrix Space](https://matrix.to/#/#helix-community:matrix.org) (make sure to join `#helix-editor:matrix.org` if you're on a client that doesn't support Matrix Spaces yet).

# Credits

Thanks to [@jakenvac](https://github.com/jakenvac) for designing the logo!

The modern UI look in this fork was designed from
[Mestane's Neovim config](https://github.com/Mestane/nvim). The dark Catppuccin palette, the
lualine-style powerline statusline, the incline-style per-window label,
the dropbar-style path hint, and folke's snacks.nvim indent scope, chunk,
and animation all come from that config. Only the look was copied. The
behavior stays Helix.

Most of the fork-specific UI work was vibe-coded with an AI coding agent(opencode),
one commit at a time, in this repository. Credit for the underlying
editor still belongs to the upstream Helix project and its contributors as well as the [NSPC911's helix fork](https://github.com/NSPC911-forks/helix)
