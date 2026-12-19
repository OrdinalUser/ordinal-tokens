//! Reads source/**/*.toml, validates it and resolves every colour.
//! Error messages name the file and the entry, so a typo is a one-line fix.

use std::{fs, path::Path};

use anyhow::{Context, Result, bail, ensure};
use indexmap::IndexMap;
use serde::Deserialize;

use crate::color::{Oklch, Swatch, contrast, to_swatch};

pub const STEPS: usize = 12;

// ---------- raw TOML shapes ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaletteFile {
    hue: IndexMap<String, HueDef>,
    fixed: IndexMap<String, FixedDef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HueDef {
    hue: f64,
    chroma: f64,
    l9: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FixedDef {
    l: f64,
    chroma: f64,
    hue: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlavorFile {
    name: String,
    mode: String,
    default: bool,
    lightness: [f64; STEPS],
    chroma: [f64; STEPS],
}

/// A role value: either `"neutral.1"` or `{ ref = "neutral.1", note = "…" }`.
#[derive(Deserialize)]
#[serde(untagged)]
enum RoleDef {
    Short(String),
    Full {
        #[serde(rename = "ref")]
        reference: String,
        note: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AccentDef {
    hue: String,
    on: String,
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContrastDef {
    text: Vec<[String; 2]>,
    ui: Vec<[String; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RolesFile {
    surface: IndexMap<String, RoleDef>,
    accent: IndexMap<String, AccentDef>,
    state: IndexMap<String, f64>,
    contrast: ContrastDef,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeFile {
    family: IndexMap<String, Vec<String>>,
    scale: IndexMap<String, TypeStyle>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct TypeStyle {
    pub family: String,
    pub size: f64,
    pub line: f64,
    pub weight: u16,
    pub tracking: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShapeFile {
    corner: IndexMap<String, f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MotionFile {
    duration: IndexMap<String, f64>,
    easing: IndexMap<String, [f64; 4]>,
}

// ---------- resolved model ----------

#[derive(Clone, Debug, PartialEq)]
pub enum Ref {
    Step(String, usize), // hue, 1-based step
    Fixed(String),
}

impl Ref {
    /// DTCG alias path, e.g. `{color.orange.9}`.
    pub fn alias(&self) -> String {
        match self {
            Ref::Step(h, s) => format!("{{color.{h}.{s}}}"),
            Ref::Fixed(f) => format!("{{color.{f}}}"),
        }
    }
    pub fn display(&self) -> String {
        match self {
            Ref::Step(h, s) => format!("{h}.{s}"),
            Ref::Fixed(f) => f.clone(),
        }
    }
}

pub struct Role {
    pub name: String,
    pub reference: Ref,
    pub note: Option<String>,
}

pub struct Flavor {
    pub name: String,
    pub mode: String,
    pub default: bool,
    pub palette: IndexMap<String, Vec<Swatch>>, // hue → 12 swatches
    pub fixed: IndexMap<String, Swatch>,
}

impl Flavor {
    pub fn resolve(&self, r: &Ref) -> Swatch {
        match r {
            Ref::Step(h, s) => self.palette[h][s - 1],
            Ref::Fixed(f) => self.fixed[f],
        }
    }
}

pub struct Model {
    pub flavors: Vec<Flavor>, // default flavor first
    pub roles: Vec<Role>,
    pub state: IndexMap<String, f64>,
    pub families: IndexMap<String, Vec<String>>,
    pub scale: IndexMap<String, TypeStyle>,
    pub corners: IndexMap<String, f64>,
    pub durations: IndexMap<String, f64>,
    pub easings: IndexMap<String, [f64; 4]>,
}

impl Model {
    pub fn default_flavor(&self) -> &Flavor {
        &self.flavors[0]
    }
}

// ---------- loading ----------

fn read<T: for<'de> Deserialize<'de>>(root: &Path, rel: &str) -> Result<T> {
    let path = root.join(rel);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {rel}"))?;
    toml::from_str(&text).with_context(|| format!("parsing {rel}"))
}

/// Token and group names must be valid in DTCG (no `.`, `{`, `}`, leading `$`) and map cleanly to
/// CSS, Rust and Python identifiers — so: lowercase kebab-case starting with a letter.
fn check_name(kind: &str, name: &str, file: &str) -> Result<()> {
    let ok = name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-')
        && !name.contains("--");
    ensure!(
        ok,
        "{file}: {kind} `{name}` must be lowercase kebab-case (a-z, 0-9, single dashes)"
    );
    Ok(())
}

pub fn load(root: &Path) -> Result<Model> {
    let palette: PaletteFile = read(root, "source/color/palette.toml")?;
    for name in palette.hue.keys().chain(palette.fixed.keys()) {
        check_name("hue", name, "source/color/palette.toml")?;
    }
    for (name, h) in &palette.hue {
        ensure!(
            (0.0..360.0).contains(&h.hue),
            "palette.toml: hue.{name}.hue must be in [0, 360)"
        );
        ensure!(
            h.chroma >= 0.0,
            "palette.toml: hue.{name}.chroma must be ≥ 0"
        );
    }
    if let Some(dup) = palette.fixed.keys().find(|k| palette.hue.contains_key(*k)) {
        bail!("palette.toml: `{dup}` is both a hue and a fixed colour");
    }

    // Flavors: every *.toml in source/color/flavors, default first, then by name.
    let dir = root.join("source/color/flavors");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .context("reading source/color/flavors/")?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    let mut flavors = Vec::new();
    for path in files {
        let rel = format!(
            "source/color/flavors/{}",
            path.file_name().unwrap().to_string_lossy()
        );
        let f: FlavorFile = read(root, &rel)?;
        check_name("flavor", &f.name, &rel)?;
        ensure!(
            f.mode == "dark" || f.mode == "light",
            "{rel}: mode must be \"dark\" or \"light\""
        );
        flavors.push(build_flavor(&palette, f));
    }
    ensure!(
        !flavors.is_empty(),
        "source/color/flavors/: no flavors found"
    );
    let defaults = flavors.iter().filter(|f| f.default).count();
    ensure!(
        defaults == 1,
        "source/color/flavors/: exactly one flavor needs `default = true` (found {defaults})"
    );
    flavors.sort_by_key(|f| (!f.default, f.name.clone()));
    for w in flavors.windows(2) {
        ensure!(
            w[0].name != w[1].name,
            "source/color/flavors/: duplicate flavor name `{}`",
            w[0].name
        );
    }

    let roles_file: RolesFile = read(root, "source/color/roles.toml")?;
    let roles = build_roles(&palette, &roles_file)?;
    check_contrast(&flavors, &roles, &roles_file)?;
    for k in roles_file.state.keys() {
        check_name("state", k, "source/color/roles.toml")?;
    }

    let ty: TypeFile = read(root, "source/type.toml")?;
    for (name, s) in &ty.scale {
        check_name("type style", name, "source/type.toml")?;
        ensure!(
            ty.family.contains_key(&s.family),
            "type.toml: scale.{name} uses unknown family `{}`",
            s.family
        );
        ensure!(
            (1..=1000).contains(&s.weight),
            "type.toml: scale.{name}.weight must be 1–1000"
        );
    }
    let shape: ShapeFile = read(root, "source/shape.toml")?;
    let motion: MotionFile = read(root, "source/motion.toml")?;
    for (name, e) in &motion.easing {
        ensure!(
            (0.0..=1.0).contains(&e[0]) && (0.0..=1.0).contains(&e[2]),
            "motion.toml: easing.{name}: x1 and x2 must be within [0, 1]"
        );
    }

    Ok(Model {
        flavors,
        roles,
        state: roles_file.state,
        families: ty.family,
        scale: ty.scale,
        corners: shape.corner,
        durations: motion.duration,
        easings: motion.easing,
    })
}

fn build_flavor(palette: &PaletteFile, f: FlavorFile) -> Flavor {
    let mut scales = IndexMap::new();
    for (name, h) in &palette.hue {
        // An `l9` override shifts steps 9 and 10 together so hover keeps its distance.
        let shift = h.l9.map_or(0.0, |l9| l9 - f.lightness[8]);
        let steps = (0..STEPS)
            .map(|i| {
                let l = if i == 8 || i == 9 {
                    f.lightness[i] + shift
                } else {
                    f.lightness[i]
                };
                to_swatch(Oklch {
                    l,
                    c: h.chroma * f.chroma[i],
                    h: h.hue,
                })
            })
            .collect();
        scales.insert(name.clone(), steps);
    }
    let fixed = palette
        .fixed
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                to_swatch(Oklch {
                    l: v.l,
                    c: v.chroma,
                    h: v.hue,
                }),
            )
        })
        .collect();
    Flavor {
        name: f.name,
        mode: f.mode,
        default: f.default,
        palette: scales,
        fixed,
    }
}

fn parse_ref(palette: &PaletteFile, role: &str, s: &str) -> Result<Ref> {
    const FILE: &str = "source/color/roles.toml";
    if palette.fixed.contains_key(s) {
        return Ok(Ref::Fixed(s.to_string()));
    }
    let Some((hue, step)) = s.split_once('.') else {
        bail!(
            "{FILE}: role `{role}` = `{s}` — expected `<hue>.<step>` or a fixed colour ({})",
            palette.fixed.keys().cloned().collect::<Vec<_>>().join(", ")
        );
    };
    ensure!(
        palette.hue.contains_key(hue),
        "{FILE}: role `{role}` uses unknown hue `{hue}`"
    );
    let step: usize = step
        .parse()
        .ok()
        .filter(|n| (1..=STEPS).contains(n))
        .with_context(|| format!("{FILE}: role `{role}` = `{s}` — step must be 1..{STEPS}"))?;
    Ok(Ref::Step(hue.to_string(), step))
}

fn build_roles(palette: &PaletteFile, f: &RolesFile) -> Result<Vec<Role>> {
    let mut roles = Vec::new();
    for (name, def) in &f.surface {
        let (r, note) = match def {
            RoleDef::Short(s) => (s, None),
            RoleDef::Full { reference, note } => (reference, note.clone()),
        };
        roles.push(Role {
            name: name.clone(),
            reference: parse_ref(palette, name, r)?,
            note,
        });
    }
    for (name, a) in &f.accent {
        ensure!(
            palette.hue.contains_key(&a.hue),
            "source/color/roles.toml: accent `{name}` uses unknown hue `{}`",
            a.hue
        );
        let step = |s: usize| Ref::Step(a.hue.clone(), s);
        roles.push(Role {
            name: name.clone(),
            reference: step(9),
            note: a.note.clone(),
        });
        roles.push(Role {
            name: format!("on-{name}"),
            reference: parse_ref(palette, &format!("on-{name}"), &a.on)?,
            note: Some(format!("Text and icons on {name}.")),
        });
        roles.push(Role {
            name: format!("{name}-container"),
            reference: step(3),
            note: Some(format!("Tinted background for {name} content.")),
        });
        roles.push(Role {
            name: format!("on-{name}-container"),
            reference: step(11),
            note: Some(format!("Text and icons on {name}-container.")),
        });
    }
    for r in &roles {
        check_name("role", &r.name, "source/color/roles.toml")?;
    }
    let mut seen = std::collections::HashSet::new();
    for r in &roles {
        ensure!(
            seen.insert(&r.name),
            "source/color/roles.toml: role `{}` is defined twice",
            r.name
        );
    }
    Ok(roles)
}

fn check_contrast(flavors: &[Flavor], roles: &[Role], f: &RolesFile) -> Result<()> {
    const TEXT: f64 = 4.5;
    const UI: f64 = 3.0;
    let mut pairs: Vec<(String, String, f64)> = Vec::new();
    for [a, b] in &f.contrast.text {
        pairs.push((a.clone(), b.clone(), TEXT));
    }
    for name in f.accent.keys() {
        pairs.push((format!("on-{name}"), name.clone(), TEXT));
        pairs.push((
            format!("on-{name}-container"),
            format!("{name}-container"),
            TEXT,
        ));
    }
    for [a, b] in &f.contrast.ui {
        pairs.push((a.clone(), b.clone(), UI));
    }
    let find = |n: &str| {
        roles.iter().find(|r| r.name == n).with_context(|| {
            format!("source/color/roles.toml: [contrast] names unknown role `{n}`")
        })
    };
    let mut failures = Vec::new();
    for fl in flavors {
        for (a, b, floor) in &pairs {
            let (ra, rb) = (find(a)?, find(b)?);
            let (sa, sb) = (fl.resolve(&ra.reference), fl.resolve(&rb.reference));
            let ratio = contrast(&sa, &sb);
            if ratio < *floor {
                failures.push(format!(
                    "  {}: {a} ({}, {}) on {b} ({}, {}) = {ratio:.2}:1, needs {floor}:1",
                    fl.name,
                    ra.reference.display(),
                    sa.hex(),
                    rb.reference.display(),
                    sb.hex()
                ));
            }
        }
    }
    if !failures.is_empty() {
        bail!(
            "contrast check failed — adjust lightness in source/color/flavors/*.toml or `l9` in palette.toml:\n{}",
            failures.join("\n")
        );
    }
    Ok(())
}
