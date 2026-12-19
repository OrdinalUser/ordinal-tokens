# AGENTS.md

Entry point for AI agents working in `ordinal-tokens`.

## Map

| Path | What |
| --- | --- |
| `source/` | The only hand-edited token data (TOML) |
| `tools/tokengen/` | Generator: reads `source/`, checks contrast, writes every output |
| `packages/rust/`, `packages/python/` | Published packages; `generated.rs` / `_generated.py` are generated |
| `dist/` | Generated: DTCG tokens, CSS, Tailwind, `reference.md` |

## Commands

From `mise.toml` only — `mise tasks` lists them. `mise run tokens` regenerates,
`mise run check` is everything CI runs. Need another command? Add a task.

## Rules

1. Never edit generated files. Change `source/`, run `mise run tokens`, commit both together.
2. Products use **roles** (Material 3 names), never palette steps or hex values.
3. Every background role has an `on-` partner; the generator enforces WCAG contrast for each pair
   and fails on a miss — fix the curves, don't lower the floor.
4. Renaming or removing a role is a breaking change: `feat(color)!: …`.
5. Conventional commits, atomic. Scopes: `color`, `type`, `shape`, `motion`, `tokengen`, `rust`,
   `python`.
6. This repo is public: no private notes, inspiration sources or unreleased product names.

If `../../AGENTS.md` exists (this repo checked out inside `ordinal-brand`), the brand rules there
apply too.
