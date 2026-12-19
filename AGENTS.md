# Agent instructions

- Do not run `cargo test` or `cargo build` in this repository unless the user explicitly asks for it.
- `cargo check` is allowed and should be used to verify Rust changes.
- Make commits as you go.
- Plan for the nvim-inspired modern UI look: `/home/futurekismo/.opencode/plan/modern-ui-nvim-look.md`.
- UI look inspiration lives in `inspo/nvim/` (reference only).
- The upstream `Build` GitHub workflow was removed from this fork for compute cost. Pushes run the Cachix, Pages, and non-blocking tests workflows.
