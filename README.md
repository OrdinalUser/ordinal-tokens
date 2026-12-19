# ordinal-tokens

Design tokens for the Ordinal product line: colour roles (Material 3 names) in light and dark
flavors, a type scale, corner radii and motion. One TOML source, many outputs.

| Output | Where |
| --- | --- |
| Rust crate (`no_std`, no deps) | [`packages/rust`](packages/rust) |
| Python package (no deps) | [`packages/python`](packages/python) |
| CSS variables (`--ord-*`) | [`dist/css/ordinal.css`](dist/css/ordinal.css) |
| Tailwind v4 theme | [`dist/tailwind/ordinal.css`](dist/tailwind/ordinal.css) |
| W3C design tokens (DTCG 2025.10) | [`dist/tokens/`](dist/tokens) — `ordinal.resolver.json` is the entry point |
| Every value, per flavor | [`dist/reference.md`](dist/reference.md) |

## Use

```toml
# Cargo.toml
ordinal-tokens = { git = "https://github.com/OrdinalUser/ordinal-tokens" }
```

```sh
uv add "ordinal-tokens @ git+https://github.com/OrdinalUser/ordinal-tokens#subdirectory=packages/python"
```

Style with roles only (`primary` / `on-primary`, `surface` / `on-surface`, …). Text on role `x`
uses `on-x`.

## Develop

Needs [mise](https://mise.jdx.dev): `mise install`, then `mise tasks`. Edit `source/`, run
`mise run tokens`, commit source and output together. `mise run check` before committing.

## Licence

Code and generated tokens: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
The Ordinal name and logos are not covered by these licences.
