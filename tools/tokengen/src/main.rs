//! tokengen — builds every Ordinal token output from source/**/*.toml.
//!
//! Run through mise: `mise run tokens` (write all outputs), `mise run tokens:check` (exit 1 if any
//! output is missing or stale). Flags: `--check`, `--root <path-to-ordinal-tokens>`.

mod color;
mod emit;
mod model;

use std::{fs, path::PathBuf, process::ExitCode};

use anyhow::{Context, Result};

/// Every generated file: (path relative to the repo root, contents).
fn outputs(m: &model::Model) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = m
        .flavors
        .iter()
        .enumerate()
        .map(|(i, f)| {
            (
                format!("dist/tokens/palette.{}.tokens.json", f.name),
                emit::dtcg_palette(m, i),
            )
        })
        .collect();
    let fixed = [
        ("dist/tokens/roles.tokens.json", emit::dtcg_roles(m)),
        ("dist/tokens/type.tokens.json", emit::dtcg_type(m)),
        ("dist/tokens/shape.tokens.json", emit::dtcg_shape(m)),
        ("dist/tokens/motion.tokens.json", emit::dtcg_motion(m)),
        ("dist/tokens/ordinal.resolver.json", emit::dtcg_resolver(m)),
        ("dist/css/ordinal.css", emit::css(m)),
        ("dist/tailwind/ordinal.css", emit::tailwind(m)),
        ("packages/rust/src/generated.rs", emit::rust(m)),
        (
            "packages/python/src/ordinal_tokens/_generated.py",
            emit::python(m),
        ),
        ("dist/reference.md", emit::reference_md(m)),
    ];
    out.extend(fixed.into_iter().map(|(p, c)| (p.to_string(), c)));
    out
}

fn run() -> Result<bool> {
    let mut args = std::env::args().skip(1);
    let mut check = false;
    let mut root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    while let Some(a) = args.next() {
        match a.as_str() {
            "--check" => check = true,
            "--root" => root = args.next().context("--root needs a path")?.into(),
            "-h" | "--help" => {
                println!("usage: tokengen [--check] [--root <path>]");
                return Ok(true);
            }
            other => anyhow::bail!("unknown argument `{other}` (try --help)"),
        }
    }

    let m = model::load(&root)?;
    let mut stale = Vec::new();
    for (rel, content) in outputs(&m) {
        let path = root.join(&rel);
        let current = fs::read_to_string(&path).ok();
        if current.as_deref() == Some(content.as_str()) {
            continue;
        }
        if check {
            stale.push(rel);
        } else {
            fs::create_dir_all(path.parent().unwrap())
                .with_context(|| format!("creating folder for {rel}"))?;
            fs::write(&path, content).with_context(|| format!("writing {rel}"))?;
            println!("wrote {rel}");
        }
    }
    if check && !stale.is_empty() {
        eprintln!("stale generated files — run `mise run tokens` and commit the result:");
        for s in stale {
            eprintln!("  {s}");
        }
        return Ok(false);
    }
    if check {
        println!("all generated files are up to date");
    }
    Ok(true)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
