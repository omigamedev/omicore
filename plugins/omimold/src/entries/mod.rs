//! OmiMold's commands: each entry's form, and how it builds what the form asks for.

pub mod check;
pub mod mold;
pub mod mold_box;
pub mod ring_mold;

use crate::geom::Frame;
use crate::materials::{self, Casting, CASTINGS};
use omicore::mesh::{unit, Mesh};
use omicore::model::V3;
use omicore::schema::{choice, num, opt, pick, Entry, Field, Opt, Params, When};
use omicore::settings::{self, Printer, Scale};
use omicore::{Failure, Host};
use serde_json::{json, Value};

/// Every entry, in the Mold menu's order.
pub fn all() -> Vec<Entry> {
    vec![mold::entry(), mold_box::entry(), ring_mold::entry(), check::entry()]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Runs `entry` with `params`. Every input is checked against its form before the first command,
/// and every combination before the first command that changes the design.
pub fn execute(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", format!("OmiMold has no entry `{entry}`")))?;
    let p = Params::check(&declared, params)?;
    match entry {
        "mold" => mold::build(host, &p),
        "mold-box" => mold_box::build(host, &p),
        "ring-mold" => ring_mold::build(host, &p),
        "mold-check" => check::build(host, &p),
        _ => Err(Failure::Input("entry", format!("OmiMold has no entry `{entry}`"))),
    }
}

/// The sections of OmiMold's README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omimold#", $anchor)
        };
    }
    pub const MOLD: &str = section!("two-part-molds");
    pub const PULL: &str = section!("pull-and-parting");
    pub const KEYS: &str = section!("registration-keys");
    pub const POUR: &str = section!("sprue-vents-and-filling");
    pub const CLAMP: &str = section!("clamping");
    pub const MATERIALS: &str = section!("casting-materials");
    pub const SHRINK: &str = section!("shrinkage");
    pub const PRINTING: &str = section!("printing-the-pieces");
    pub const BOX: &str = section!("mold-boxes-for-silicone");
    pub const LASER: &str = section!("laser-cut-walls");
    pub const RING: &str = section!("tire-ring-molds");
    pub const CHECK: &str = section!("the-mold-check");
}

/// An entry of the Mold group, its icon named after it.
pub(crate) fn form(name: &'static str, title: &'static str, ribbon: &'static str, read: bool, fields: Vec<Field>) -> Entry {
    let icon = match name {
        "mold" => "icons/mold.svg",
        "mold-box" => "icons/mold-box.svg",
        "ring-mold" => "icons/ring-mold.svg",
        _ => "icons/mold-check.svg",
    };
    Entry { name, title, ribbon, group: "Mold", icon, job: false, read, hook: false, fields }
}

/// What every entry reads before it plans: the printer profile, the scale, and whether the run is a
/// dialog's preview.
pub struct Ctx {
    pub printer: Printer,
    pub scale: Scale,
    /// A preview leaves out what it need not show: bridge layers, pry slots and print faces.
    pub preview: bool,
}

impl Ctx {
    /// One `parameters.list` and, for an entry that edits, one `plugin.preview`.
    pub fn read(host: &mut dyn Host, edits: bool) -> Result<Ctx, Failure> {
        let s = settings::read(host)?;
        let preview = edits && host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool).unwrap_or(false);
        Ok(Ctx { printer: s.printer, scale: s.scale, preview })
    }

    /// A printed fit on the diameter: the hole compensation and the profile's fit class.
    pub fn fit(&self, class: Fit) -> f64 {
        self.printer.hole_comp
            + match class {
                Fit::Snug => self.printer.fit_snug,
                Fit::Sliding => self.printer.fit_sliding,
                Fit::Loose => self.printer.fit_loose,
            }
    }

    /// What every reply says about the settings it was made with.
    pub fn describe(&self) -> Value {
        json!({"print_material": self.printer.material, "hole_compensation_mm": self.printer.hole_comp, "overhang_limit_deg": round(self.printer.overhang), "layer_mm": self.printer.layer})
    }
}

/// The printer profile's fit classes OmiMold uses (plan, section 4.4), each on top of the hole
/// compensation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// Keys and pins that locate.
    Snug,
    /// Parts that slide together: a box's walls over its floor.
    Sliding,
    /// Clearance only: clamp screws.
    Loose,
}

/// The body field: the part to mould, picked in the viewport.
pub(crate) fn part_field(title: &'static str, help: &'static str) -> Field {
    pick("part", title, &["body", "face"]).help(help).section("Part")
}

/// The name of the body a pick field holds: a body pick's `name`, or a face pick's `body`.
pub(crate) fn picked_body(p: &Params, key: &'static str) -> Result<Option<String>, Failure> {
    let Some(picks) = p.raw(key).filter(|v| !v.is_null()) else { return Ok(None) };
    let first = picks.as_array().and_then(|a| a.first()).ok_or_else(|| Failure::Input(key, "pick a body".into()))?;
    let name = first.get("name").or_else(|| first.get("body")).and_then(Value::as_str).filter(|s| !s.is_empty());
    match name {
        Some(n) => Ok(Some(n.to_owned())),
        None => Err(Failure::Input(key, format!("the pick names no body: {first}"))),
    }
}

/// A picked face: its body, its index in `model.faces` and the point picked on it.
pub(crate) struct FacePick {
    pub body: String,
    pub index: Option<u64>,
    pub point: Option<V3>,
}

pub(crate) fn picked_face(p: &Params, key: &'static str) -> Result<Option<FacePick>, Failure> {
    let Some(picks) = p.raw(key).filter(|v| !v.is_null()) else { return Ok(None) };
    let Some(first) = picks.as_array().and_then(|a| a.first()) else { return Ok(None) };
    if first.get("type").and_then(Value::as_str) != Some("face") {
        return Err(Failure::Input(key, "pick a face".into()));
    }
    let body = first.get("body").and_then(Value::as_str).ok_or_else(|| Failure::Input(key, "the face pick names no body".into()))?;
    let point = first.get("point").and_then(Value::as_array).filter(|a| a.len() == 3).and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?]));
    Ok(Some(FacePick { body: body.to_owned(), index: first.get("index").and_then(Value::as_u64), point }))
}

/// A picked face's direction from `model.faces`: a flat face's normal, a round face's axis (unless
/// `flat` asks for a flat face); and a point on it. Refused for any other face.
pub(crate) fn face_direction(host: &mut dyn Host, key: &'static str, face: &FacePick, flat: bool) -> Result<(V3, V3), Failure> {
    let reply = host.run("model.faces", json!({"body": face.body}))?;
    let faces = reply.get("faces").and_then(Value::as_array).cloned().unwrap_or_default();
    let as_v3 = |v: &Value| -> Option<V3> {
        let a = v.as_array()?;
        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
    };
    let found = match face.index {
        Some(i) => faces.iter().find(|f| f.get("index").and_then(Value::as_u64) == Some(i)),
        None => None,
    }
    .or_else(|| {
        // Without an index, the face whose point is nearest the one picked.
        let at = face.point?;
        faces.iter().min_by(|a, b| {
            let d = |f: &Value| f.get("point").and_then(as_v3).map_or(f64::MAX, |q| omicore::mesh::norm(omicore::mesh::sub(q, at)));
            d(a).total_cmp(&d(b))
        })
    })
    .ok_or_else(|| Failure::Input(key, format!("`{}` has no such face", face.body)))?;
    let point = face.point.or_else(|| found.get("point").and_then(as_v3)).unwrap_or([0.0; 3]);
    if let Some(n) = found.get("plane_normal").and_then(as_v3).and_then(unit) {
        return Ok((n, point));
    }
    if flat {
        return Err(Failure::Input(key, "is not flat: the halves meet in a plane, so pick a flat face of the part".into()));
    }
    if let Some(axis) = found.get("cylinder").and_then(|c| c.get("axis")).and_then(as_v3).and_then(unit) {
        return Ok((axis, point));
    }
    Err(Failure::Input(key, "pick a flat face (its normal) or a round one (its axis)".into()))
}

/// The casting materials of the table, and a custom one, as a choice's options.
pub(crate) fn casting_options(custom: bool, keep: impl Fn(&Casting) -> bool) -> Vec<Opt> {
    let mut out: Vec<Opt> = CASTINGS.iter().filter(|c| keep(c)).map(|c| opt(c.key, c.name).tip(tip(c.key))).collect();
    if custom {
        out.push(opt("custom", "Custom: from its sheet").tip("Any other material: give its density, shrinkage, mix and pot life from the maker's sheet"));
    }
    out
}

/// What each material is, for its option's tooltip: its family, hardness and what it is for.
fn tip(key: &str) -> &'static str {
    match key {
        "moldstar15" => "Platinum silicone, 15A, 50 min pot life: the easy mold rubber, poured over masters",
        "dragonskin10" => "Platinum silicone, 10A, very stretchy (1000 %): soft molds and soft castings",
        "dragonskin20" => "Platinum silicone, 20A: stretchy, tear-resistant molds",
        "dragonskin30" => "Platinum silicone, 30A: firmer molds that keep their shape",
        "oomoo30" => "Tin silicone, 30A: cheap molds, cured by anything; mix by weight",
        "vytaflex20" => "Urethane rubber, 20A: very soft tires for crawlers",
        "vytaflex30" => "Urethane rubber, 30A: soft outdoor and crawler tires, bumpers and seals",
        "vytaflex40" => "Urethane rubber, 40A: outdoor tires",
        "vytaflex60" => "Urethane rubber, 60A: carpet and high-speed tires",
        "smoothcast300" => "Rigid urethane plastic, 70D, 3 min pot life: white parts in 10 min",
        "smoothcast305" => "Rigid urethane plastic, 70D, 7 min pot life: more time to pour",
        "smoothcast325" => "Rigid urethane plastic, 72D, takes colour well",
        "epoxacast690" => "Casting epoxy, 80D, 5 h pot life: clear, but at most 9.5 mm thick a pour",
        _ => "",
    }
}

/// The custom material's fields, shown when `material` is custom.
pub(crate) fn custom_fields() -> Vec<Field> {
    let custom = || When::Is("material", "custom");
    vec![
        num("density", "Density (g/cm³)", 1.05, 0.5, 3.0).help("The mixed material's density (specific gravity), from its sheet: 1.0 to 1.1 for most urethanes, 1.1 to 1.35 for silicones").when(custom()),
        num("shrink", "Shrinkage (%)", 0.0, 0.0, 5.0).help("How much it shrinks as it cures, in % (in/in × 100), from its sheet: 1 % for many rigid urethanes, about 0 for rubbers").when(custom()),
        num("mix_b", "Part B per 100 of A, by weight", 100.0, 1.0, 1000.0).help("Its mix by weight: how many grams of part B go with 100 g of part A. 100 for a 1:1 mix").when(custom()),
        num("pot_life", "Pot life (min)", 20.0, 1.0, 600.0).help("How long it stays pourable once mixed, in minutes, from its sheet").when(custom()),
    ]
}

/// The casting material an entry's form asks for: from the table, or custom.
pub(crate) fn casting(p: &Params, key: &'static str) -> Result<Casting, Failure> {
    let chosen = p.choice(key);
    if chosen == "custom" {
        return Ok(materials::custom(p.num("density"), p.num("shrink") / 100.0, p.num("mix_b"), p.num("pot_life")));
    }
    materials::find(chosen).copied().ok_or_else(|| Failure::Input(key, format!("`{chosen}` is not in the material table")))
}

/// The pull direction's options.
pub(crate) const PULLS: [Opt; 5] = [
    opt("auto", "Automatic: least undercut").tip("The axis, X, Y or Z, along which the part leaves the fewest faces that would catch, parted where it is widest"),
    opt("z", "Z").tip("The mold opens along Z: the top half comes off upwards"),
    opt("x", "X").tip("The mold opens along X"),
    opt("y", "Y").tip("The mold opens along Y"),
    opt("face", "Along a picked face").tip("Square to a flat face you pick, or along a round face's axis"),
];

/// The parting's options, each drawn.
pub(crate) const PARTINGS: [Opt; 3] = [
    opt("silhouette", "At the silhouette").image("pictures/parting-silhouette.png").tip("Where the part is widest along the pull, so neither half catches on it"),
    opt("offset", "The silhouette, moved").image("pictures/parting-offset.png").tip("Moved up or down from the widest section by a distance you give: to keep the seam off a face that shows"),
    opt("face", "Through a picked face").image("pictures/parting-face.png").tip("In the plane of a flat face of the part you pick, such as its flat back: the mold opens square to it"),
];

/// Where the mould opens and parts: shared by the mould and the check. The mould's face picks may
/// be left empty when it is edited (`edited`): Edit part opens the form without them, and the edit
/// keeps the faces it was made with.
pub(crate) fn pull_fields(edited: bool) -> Vec<Field> {
    let face = |field: Field, help: &'static str, kept: &'static str| if edited { field.optional().help(kept) } else { field.help(help) };
    vec![
        choice("pull", "Pull direction", "auto", &PULLS)
            .help("The way the mold's halves come off the casting: the top half pulls this way, the bottom half the other. Automatic tries X, Y and Z and takes the one with the least undercut")
            .section("Pull and parting")
            .link(readme::PULL),
        face(
            pick("pull_face", "Face to pull along", &["face"]),
            "A flat face of any body (the pull is square to it) or a round face (the pull is along its axis)",
            "A flat face of any body (the pull is square to it) or a round face (the pull is along its axis). Editing a mold, leave it empty to keep the face it pulls along",
        )
        .when(When::Is("pull", "face")),
        choice("parting", "Parting", "silhouette", &PARTINGS).help("Where the halves meet: a plane square to the pull").link(readme::PULL),
        num("parting_offset", "Parting moved (mm)", 2.0, -500.0, 500.0)
            .help("How far the parting plane moves from the widest section along the pull, in mm: positive moves it towards the top half")
            .when(When::Is("parting", "offset")),
        face(
            pick("parting_face", "Parting face", &["face"]),
            "A flat face of the part: the halves meet in its plane, which must be square to the pull",
            "A flat face of the part: the halves meet in its plane, which must be square to the pull. Editing a mold, leave it empty to keep the face it parts at",
        )
        .when(When::Is("parting", "face")),
    ]
}

/// Where the mould opens: its frame, from the pull field (X, Y or Z; a picked face's normal or
/// axis; or, automatic, the axis of the three that leaves the least undercut), and where it parts.
pub struct Opening {
    pub frame: Frame,
    pub parting: crate::geom::Parting,
    /// How the pull was chosen, for the reply.
    pub pull: &'static str,
    /// The undercut along each axis tried, when the pull was automatic.
    pub tried: Vec<(&'static str, f64)>,
}

/// Works out the opening on the casting's mesh `m`, keeping the parting `inset` from its ends.
pub(crate) fn opening(host: &mut dyn Host, p: &Params, m: &Mesh, inset: f64) -> Result<Opening, Failure> {
    use crate::geom::{best_parting, undercuts};
    let axis = |name: &str| match name {
        "x" => [1.0, 0.0, 0.0],
        "y" => [0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    };
    // A picked parting face sets the pull, unless the pull is given.
    let parting_face = if p.choice("parting") == "face" {
        let f = picked_face(p, "parting_face")?.ok_or_else(|| Failure::Input("parting_face", "pick the flat face the mold parts at".into()))?;
        Some(face_direction(host, "parting_face", &f, true)?)
    } else {
        None
    };
    let mut tried = Vec::new();
    let (w, pull): (V3, &'static str) = match p.choice("pull") {
        "face" => {
            let f = picked_face(p, "pull_face")?.ok_or_else(|| Failure::Input("pull_face", "pick the face the mold pulls along".into()))?;
            (face_direction(host, "pull_face", &f, false)?.0, "along the picked face")
        }
        "auto" if parting_face.is_some() => (parting_face.unwrap().0, "square to the parting face"),
        "auto" => {
            let mut best: Option<(V3, f64, f64, &'static str)> = None;
            for (name, d) in [("Z", axis("z")), ("X", axis("x")), ("Y", axis("y"))] {
                let Some(cut) = best_parting(m, d, inset) else { continue };
                let (lo, hi) = m.span(d).unwrap_or((0.0, 0.0));
                tried.push((name, round(cut.undercut())));
                let tol = (1e-3 * m.area()).max(1.0);
                let better = match best {
                    None => true,
                    Some((_, u, h, _)) => cut.undercut() < u - tol || (cut.undercut() <= u + tol && hi - lo < h - 1e-9),
                };
                if better {
                    best = Some((d, cut.undercut(), hi - lo, name));
                }
            }
            let (d, _, _, name) = best.ok_or_else(|| Failure::Input("part", "is too thin to part along any axis".into()))?;
            (d, match name {
                "X" => "X, the least undercut",
                "Y" => "Y, the least undercut",
                _ => "Z, the least undercut",
            })
        }
        name => (axis(name), match name {
            "x" => "X",
            "y" => "Y",
            _ => "Z",
        }),
    };
    let frame = Frame::along(w);
    let (lo, hi) = m.span(frame.w).ok_or_else(|| Failure::Input("part", "has no mesh".into()))?;
    let parting = match p.choice("parting") {
        "face" => {
            let (n, at) = parting_face.unwrap();
            if omicore::mesh::dot(n, frame.w).abs() < (1.0f64).to_radians().cos() {
                return Err(Failure::Input("parting_face", "is not square to the pull: pick a face square to it, or pull along it".into()));
            }
            let h = omicore::mesh::dot(at, frame.w);
            if h <= lo + 0.2 || h >= hi - 0.2 {
                return Err(Failure::Input("parting_face", "lies at the part's end: the mold would be one open piece. Pick a face across the part's middle".into()));
            }
            undercuts(m, frame.w, h)
        }
        kind => {
            let best = best_parting(m, frame.w, inset).ok_or_else(|| Failure::Input("part", format!("is too thin along the pull to part: {:.1} mm", hi - lo)))?;
            if kind == "offset" {
                let h = best.h + p.num("parting_offset");
                if h <= lo + 0.2 || h >= hi - 0.2 {
                    return Err(Failure::Input("parting_offset", format!("puts the parting past the part's end: it reaches {:.1} mm below and {:.1} mm above the widest section", best.h - lo, hi - best.h)));
                }
                undercuts(m, frame.w, h)
            } else {
                best
            }
        }
    };
    Ok(Opening { frame, parting, pull, tried })
}

/// The body a run works round: its name, its volume, its box and its mesh, read and checked.
pub(crate) struct Body {
    pub name: String,
    pub volume: f64,
    pub mesh: Mesh,
}

/// Reads the picked body: `inspect.measure` (that it is a closed solid, its volume, and how
/// detailed it is), `component.list` (where its component is) and `model.mesh`, at the finest chord
/// up to 0.05 mm whose mesh SolidCraft will hand over.
pub(crate) fn read_body(host: &mut dyn Host, key: &'static str, name: &str) -> Result<Body, Failure> {
    let measured = host.run("inspect.measure", json!({ "bodies": [name] })).map_err(|_| Failure::Input(key, format!("there is no body called `{name}`: pick a solid body")))?;
    let b = measured.get("bodies").and_then(Value::as_array).and_then(|b| b.first()).cloned().unwrap_or(Value::Null);
    if b.get("closed").and_then(Value::as_bool) == Some(false) {
        return Err(Failure::Input(key, format!("`{name}` is not a closed solid: a mold needs a body with an inside")));
    }
    let comps = host.run("component.list", json!({"compact": true}))?;
    let (mesh, _) = omicore::mesh::read(host, key, name, &b, &comps, 0.05)?;
    let volume = b.get("volume_mm3").and_then(Value::as_f64).unwrap_or_else(|| mesh.volume());
    if mesh.triangles.is_empty() || volume <= 0.0 {
        return Err(Failure::Input(key, format!("`{name}` has no volume: pick a solid body")));
    }
    Ok(Body { name: name.to_owned(), volume, mesh })
}

/// The pour: what to mix for `volume` mm³ of `c`, with the batch the cup and stick need, for the
/// reply.
pub(crate) fn mix_reply(c: &Casting, volume_mm3: f64) -> Value {
    let cm3 = volume_mm3 / 1000.0;
    let m = materials::mix(c, cm3);
    let batch = materials::mix(c, cm3 * (1.0 + materials::WASTE));
    let mut out = json!({
        "material": c.name,
        "volume_cm3": round2(m.volume_cm3),
        "mass_g": round2(m.mass_g),
        "part_a_g": round2(m.a_g),
        "part_b_g": round2(m.b_g),
        "batch_with_10_percent_extra_g": {"a": round2(batch.a_g), "b": round2(batch.b_g)},
        "mix_by_weight": format!("{}A:{}B", short(c.by_weight.0), short(c.by_weight.1)),
        "density_g_cm3": c.density,
        "specific_volume_in3_lb": round2(c.specific_volume()),
        "pot_life_min": c.pot_life,
        "source": c.source,
    });
    if let (Some(a), Some(b)) = (m.a_ml, m.b_ml) {
        out["part_a_ml"] = json!(round2(a));
        out["part_b_ml"] = json!(round2(b));
        if let Some((va, vb)) = c.by_volume {
            out["mix_by_volume"] = json!(format!("{}A:{}B", short(va), short(vb)));
        }
    } else {
        out["mix_by_volume"] = json!("weigh it: never measure it by volume");
    }
    if c.cure > 0.0 {
        out["cure_h"] = json!(round2(c.cure));
    }
    if !c.hardness.is_empty() {
        out["hardness"] = json!(c.hardness);
    }
    out
}

/// Adds `notes` to a reply's list `key`, once each.
pub(crate) fn note(out: &mut Value, key: &str, notes: impl IntoIterator<Item = String>) {
    let mut all: Vec<Value> = out.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    for n in notes {
        if !all.iter().any(|w| w.as_str() == Some(n.as_str())) {
            all.push(json!(n));
        }
    }
    if !all.is_empty() {
        out[key] = json!(all);
    }
}

/// Micrometre precision keeps the commands short.
pub(crate) fn round(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// Two decimals, for the reply.
pub(crate) fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0 + 0.0
}

/// A number in a name: `55.9`, `30`.
pub(crate) fn short(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// A world point, rounded as a command takes it.
pub(crate) fn v3(p: V3) -> Value {
    json!(p.map(round))
}
