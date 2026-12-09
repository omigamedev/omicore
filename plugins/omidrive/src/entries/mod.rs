//! The plugin's commands: each entry's form, and how it builds what the form asks for. Every part
//! is a component of its own, drawn about its own origin with its axis along +Z, and prints in the
//! orientation it marks: shafts and yokes lying on their side, the rest standing on an end face.

pub mod adaptor;
pub mod axle;
pub mod bearing;
pub mod coupling;
pub mod differential;
pub mod gearbox;
pub mod gears;
pub mod shaft;
pub mod ujoint;

use crate::{Failure, Host};
use omicore::bore::{Bore, Shape};
use omicore::grain::{self, Grain, Load};
use omicore::model::Run;
use omicore::outline::{polygon, Piece, P};
use omicore::schema::{choice, flag, num, opt, Entry, Field, Opt, Params, When};
use omicore::settings::{self, Printer, Scale};
use omicore::shaft::PRINTED_SHEAR;
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Value};

/// Every entry, in the Drive menu's order.
pub fn all() -> Vec<Entry> {
    vec![shaft::entry(), ujoint::entry(), coupling::entry(), bearing::entry(), adaptor::entry(), differential::entry(), gearbox::entry(), axle::entry()]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Runs `entry`. Every input is checked against the form first, then the design's scale and
/// printer profile are read, and every size and combination is checked before the first command
/// that changes the design, so a refused input leaves the design as it was.
pub fn execute(host: &mut dyn Host, entry: &str, values: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", "unknown entry".into()))?;
    let p = Params::check(&declared, values)?;
    let ctx = Ctx::read(host)?;
    match entry {
        "shaft" => shaft::build(host, &p, &ctx),
        "ujoint" => ujoint::build(host, &p, &ctx),
        "coupling" => coupling::build(host, &p, &ctx),
        "bearing" => bearing::build(host, &p, &ctx),
        "adaptor" => adaptor::build(host, &p, &ctx),
        "differential" => differential::build_entry(host, &p, &ctx),
        "gearbox" => gearbox::build(host, &p, &ctx),
        "axle" => axle::build(host, &p, &ctx),
        _ => Err(Failure::Input("entry", "unknown entry".into())),
    }
}

/// What every entry reads from the design before it plans: the scale, the printer profile, and
/// whether it runs as a form's preview.
#[derive(Clone, Debug)]
pub struct Ctx {
    pub scale: Scale,
    pub printer: Printer,
    /// A preview leaves out what it need not show: print faces, joints, bridges and pins.
    pub preview: bool,
}

impl Ctx {
    /// Reads the design's settings (`parameters.list`) and the preview flag (`plugin.preview`).
    pub fn read(host: &mut dyn Host) -> Result<Ctx, Failure> {
        let s = settings::read(host)?;
        let preview = host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool).unwrap_or(false);
        Ok(Ctx { scale: s.scale, printer: s.printer, preview })
    }

    /// A design without settings: 1/10, a P2S, a kept run.
    pub fn defaults() -> Ctx {
        Ctx { scale: Scale::DEFAULT, printer: Printer::default(), preview: false }
    }

    /// Starts the run of parts named after `stems` on the origin plane `plane`. The parts go into
    /// the design itself, whatever component is active (which is active again afterwards): their
    /// print faces, splines and pattern axes are picked by points.
    pub fn start<'h>(&self, host: &'h mut dyn Host, stems: &[String], plane: &str) -> Result<Run<'h>, Failure> {
        Ok(Run::start_in_design(host, stems, plane)?.previewing(self.preview))
    }

    /// The steepest a slope that faces down may lean from vertical: 45°, or the printer's overhang
    /// limit when that is less. Degrees.
    pub fn lean(&self) -> f64 {
        self.printer.overhang.min(45.0)
    }

    /// `z` raised to whole layers.
    pub fn layers(&self, z: f64) -> f64 {
        self.printer.snap_up(z)
    }

    /// The chamfer on edges that lie on the bed: about twice the first layers' spread.
    pub fn bed_chamfer(&self) -> f64 {
        (2.0 * self.printer.elephant_foot).clamp(0.3, 0.6)
    }

    /// The print-in-place gap between parts printed together: side by side, and one above the
    /// other, the larger, so a gap holds whichever way it faces.
    pub fn gap(&self) -> f64 {
        self.printer.gap.max(self.printer.gap_z)
    }

    /// A hole for a part `d` across that is pressed in, as drawn: the press fit and the hole
    /// compensation added.
    pub fn press(&self, d: f64) -> f64 {
        d + self.printer.fit_press + self.printer.hole_comp
    }

    /// A hole for a part that goes in snugly: a hex pocket, a pin that stays put.
    pub fn snug(&self, d: f64) -> f64 {
        d + self.printer.fit_snug + self.printer.hole_comp
    }

    /// A hole for a part that turns or slides in it: a pin in its yoke, a shaft in a bushing.
    pub fn sliding(&self, d: f64) -> f64 {
        d + self.printer.fit_sliding + self.printer.hole_comp
    }

    /// A clearance hole, loose round what goes through it.
    pub fn loose(&self, d: f64) -> f64 {
        d + self.printer.fit_loose + self.printer.hole_comp
    }

    /// A printed body's grain ([`grain`]), in the profile's material, standing `on` the way the
    /// words say: +Z up as it is drawn, unless `up` says otherwise.
    pub fn grain(&self, on: &str) -> Grain {
        Grain::new(&self.printer.material, on)
    }

    /// `load` on a bore lying in the layers with `wall` round it: sized at three printed lines.
    pub fn walled(&self, load: Load, wall: f64) -> Load {
        load.walled(wall, self.printer.line)
    }

    /// `load`, a hub or a boss from `inner` to `outer` twisted or bent about its axis standing
    /// across its layers: sized when, at the profile's share across them, it carries what a printed
    /// shaft of radius `shaft` carries along them, its section π (ro⁴ − ri⁴) / 2 ro in a twist (half
    /// that bent) against the shaft's π r³ / 2 (half that bent).
    pub fn hub_twist(&self, load: Load, inner: f64, outer: f64, shaft: f64) -> Load {
        let Some((share, _)) = grain::across(&self.printer.material) else { return load };
        let times = share * (outer.powi(4) - inner.powi(4)) / (outer * shaft.powi(3));
        if times >= 1.0 {
            load.sized(format!("across its layers it carries {:.1} times what a printed shaft of its bore carries along them", (times * 10.0).floor() / 10.0))
        } else {
            load
        }
    }

    /// `load`, standing across the layers, under `stress` MPa while the printed shaft it drives
    /// carries its allowable torque ([`printed_torque`]): sized when that is no more than the
    /// profile's share across the layers of the shaft's own stress then, so that it breaks no sooner
    /// than the shaft (the shaft's strength in shear taken as its strength in tension, on the safe
    /// side).
    pub fn against_shaft(&self, load: Load, stress: f64) -> Load {
        let Some((share, _)) = grain::across(&self.printer.material) else { return load };
        let holds = share * PRINTED_SHEAR;
        if stress <= holds + 1e-9 {
            load.sized(format!("{:.1} MPa across its layers when the printed shaft it drives has {PRINTED_SHEAR} MPa along them, under the {holds:.1} they hold", (stress * 10.0).ceil() / 10.0))
        } else {
            load
        }
    }

    /// What every reply says about the settings it was made with.
    pub fn describe(&self) -> Value {
        json!({"scale": format!("1/{}", round(self.scale.n)), "material": self.printer.material, "hole_compensation_mm": self.printer.hole_comp, "overhang_limit_deg": round(self.printer.overhang)})
    }
}

/// The torque a printed shaft `d` across carries at omicore's allowable shear, N·mm: τ π d³ / 16.
pub fn printed_torque(d: f64) -> f64 {
    PRINTED_SHEAR * std::f64::consts::PI * d.powi(3) / 16.0
}

/// The sections of OmiDrive's README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omidrive#", $anchor)
        };
    }
    pub const SHAFTS: &str = section!("shafts");
    pub const PROFILES: &str = section!("profiles");
    pub const ENDS: &str = section!("ends");
    pub const TELESCOPING: &str = section!("telescoping-shafts");
    pub const STEEL: &str = section!("bought-steel-shafts");
    pub const STRENGTH: &str = section!("strength");
    pub const UJOINTS: &str = section!("universal-joints");
    pub const PINS: &str = section!("cross-pins");
    pub const ANGLES: &str = section!("angles-and-speed");
    pub const COUPLINGS: &str = section!("couplings");
    pub const BORES: &str = section!("bores-and-fixings");
    pub const BEARINGS: &str = section!("bearings");
    pub const HOUSINGS: &str = section!("housings");
    pub const ADAPTORS: &str = section!("adaptors");
    pub const PRINTING: &str = section!("fits-and-printing");
    pub const DIFFERENTIALS: &str = section!("differentials");
    pub const OUTDRIVES: &str = section!("outdrives");
    pub const GEARBOXES: &str = section!("gearboxes");
    pub const SLIPPERS: &str = section!("slipper-clutches");
    pub const AXLES: &str = section!("axles");
    pub const PORTALS: &str = section!("portal-axles");
}

/// An entry of the Drive group.
pub(crate) fn entry(name: &'static str, title: &'static str, ribbon: &'static str, fields: Vec<Field>) -> Entry {
    let icon = match name {
        "shaft" => "icons/shaft.svg",
        "ujoint" => "icons/ujoint.svg",
        "coupling" => "icons/coupling.svg",
        "bearing" => "icons/bearing.svg",
        "differential" => "icons/differential.svg",
        "gearbox" => "icons/gearbox.svg",
        "axle" => "icons/axle.svg",
        _ => "icons/adaptor.svg",
    };
    Entry { name, title, ribbon, group: "Drive", icon, job: false, read: false, hook: false, fields }
}

/// The plane a part or a set lies on, its axis square to it, and whether its parts are joined.
pub(crate) fn place_fields(joints: Option<(&'static str, &'static str)>) -> Vec<Field> {
    let mut f = vec![choice("plane", "Plane", "XY", &[opt("XY", "XY (axis along Z)"), opt("XZ", "XZ (axis along Y)"), opt("YZ", "YZ (axis along X)")])
        .help("The plane the part lies on, its axis square to it. XY stands it up along Z; XZ lays it along Y, as a car's axles run")
        .section("Placement")];
    if let Some((title, help)) = joints {
        f.push(flag("joints", title, true).help(help));
    }
    f
}

/// The bore shapes a part's bore takes, with omicore's pictures of what each size measures.
pub(crate) const BORE_SHAPES: [Opt; 6] = [
    opt("round", "Round").tip("A plain hole: a set screw, a cross pin or a press fit holds the shaft").image("pictures/bore-round.png"),
    opt("d", "D (one flat)").tip("Round with one flat, as motor and stepper shafts have: a 5 mm NEMA 17 shaft is 4.5 across its flat").image("pictures/bore-d.png"),
    opt("double_d", "Double D (two flats)").tip("Round with two flats: a TT gearmotor's 5.4 mm shaft is 3.7 between them").image("pictures/bore-double-d.png"),
    opt("hex", "Hexagon").tip("Sized across its flats: a hex shaft, 5 mm on REV motors").image("pictures/bore-hex.png"),
    opt("square", "Square").tip("Sized across its flats").image("pictures/bore-square.png"),
    opt("keyway", "Round with a keyway").tip("Round, with a slot for a parallel key DIN 6885 sizes for the diameter, or for a keyed shaft's key").image("pictures/bore-keyway.png"),
];

/// The keys of one bore's fields: its size, shape and flat.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BoreKeys {
    pub size: &'static str,
    pub shape: &'static str,
    pub flat: &'static str,
}

/// A bore's fields: its size (0 = from the scale, the 1/10 size `tenth`), its shape (default
/// `shape`) and the flat of a D or a double D.
pub(crate) fn bore_fields(keys: BoreKeys, title: &'static str, help: &'static str, shape: &'static str) -> Vec<Field> {
    vec![
        num(keys.size, title, 0.0, 0.0, 60.0).help(help).link(readme::BORES),
        choice(keys.shape, "Bore shape", shape, &BORE_SHAPES).help("The shaft's section. The pictures show what the bore's size measures"),
        num(keys.flat, "Across the flat (mm, 0 = auto)", 0.0, 0.0, 60.0)
            .help("A D shaft from its flat to the far side, or a double D between its flats, in mm. Auto: 0.5 off a D (5 mm: 4.5), 0.7 of a double D")
            .when(flat_shown(keys)),
    ]
}

/// When a bore's flat is asked for: a D or a double D. Said as the shapes it is not, so that a
/// script leaving the shape out, which SolidCraft reads as its default, still shows the flat of a
/// bore that is a D by default.
pub(crate) fn flat_shown(keys: BoreKeys) -> When {
    When::NoneOf(keys.shape, &["round", "hex", "square", "keyway"])
}

/// The bore a form's fields ask for, `default` being its size at this scale when left at 0, with
/// `clearance` added.
pub(crate) fn bore_of(p: &Params, keys: BoreKeys, default: f64, clearance: f64) -> Bore {
    let shape = shape_of(p.choice(keys.shape));
    let size = if p.num(keys.size) > 0.0 { p.num(keys.size) } else { default };
    let flat = if matches!(shape, Shape::D | Shape::DoubleD) { p.num(keys.flat) } else { 0.0 };
    Bore { shape, size, flat, clearance }
}

pub(crate) fn shape_of(key: &str) -> Shape {
    match key {
        "d" => Shape::D,
        "double_d" => Shape::DoubleD,
        "hex" => Shape::Hex,
        "square" => Shape::Square,
        "keyway" => Shape::Keyway,
        _ => Shape::Round,
    }
}

pub(crate) fn shape_key(shape: Shape) -> &'static str {
    match shape {
        Shape::Round => "round",
        Shape::D => "d",
        Shape::DoubleD => "double_d",
        Shape::Hex => "hex",
        Shape::Square => "square",
        Shape::Keyway => "keyway",
    }
}

/// Refuses a D's or a double D's flat that is not on the shaft, naming `field`.
pub(crate) fn check_flat(bore: &Bore, field: &'static str) -> Result<(), Failure> {
    if matches!(bore.shape, Shape::D | Shape::DoubleD) && bore.flat > 0.0 {
        let least = if bore.shape == Shape::D { 0.5 * bore.size } else { 0.2 * bore.size };
        if !(bore.flat > least && bore.flat < bore.size) {
            return Err(Failure::Input(field, format!("is {} mm; a {} mm shaft's flat lies between {least:.2} and {} mm across", bore.flat, bore.size, bore.size)));
        }
    }
    Ok(())
}

/// What an extrusion does to the part being built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    /// Makes the part's body.
    New,
    Join,
    Cut,
}

impl Op {
    fn word(self) -> &'static str {
        match self {
            Op::New => "new",
            Op::Join => "join",
            Op::Cut => "cut",
        }
    }
}

/// The part `name` being built gets `pieces`, drawn on `plane`, extruded `distance` along the
/// plane's normal: its body, or joined to it, or cut from it. `extra` adds to the command (a
/// direction, a taper, a start offset). The sketch is `<name> <what> profile`, the feature `<name>
/// <what>`. Nothing for no pieces.
#[allow(clippy::too_many_arguments)]
pub(crate) fn extrude(run: &mut Run, name: &str, what: &str, plane: Plane, pieces: &[Piece], distance: f64, op: Op, extra: Value) -> Result<(), Failure> {
    if pieces.is_empty() {
        return Ok(());
    }
    extrude_kept(run, name, what, plane, pieces, distance, op, extra).map(|_| ())
}

/// [`extrude`], returning its sketch for [`extrude_again`]. Nothing, and None, for no pieces.
#[allow(clippy::too_many_arguments)]
pub(crate) fn extrude_kept(run: &mut Run, name: &str, what: &str, plane: Plane, pieces: &[Piece], distance: f64, op: Op, extra: Value) -> Result<Option<Value>, Failure> {
    if pieces.is_empty() {
        return Ok(None);
    }
    let sketch = run.sketch(&Sketch::of(format!("{name} {what} profile"), plane, pieces))?;
    extrude_again(run, name, what, &sketch, distance, op, extra)?;
    Ok(Some(sketch))
}

/// An extrude of a sketch an earlier one made ([`extrude_kept`]): one host call, where a sketch
/// drawn again takes two. `extra` may pick its profiles (`profiles`) or start it further along
/// (`start_offset`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn extrude_again(run: &mut Run, name: &str, what: &str, sketch: &Value, distance: f64, op: Op, extra: Value) -> Result<(), Failure> {
    let feature = format!("{name} {what}");
    let mut args = json!({"sketch": sketch, "distance": round(distance), "operation": op.word(), "name": feature});
    if op == Op::New {
        args["body_name"] = json!(name);
    } else {
        args["targets"] = json!([run.body()]);
    }
    if let (Some(a), Value::Object(e)) = (args.as_object_mut(), extra) {
        a.extend(e);
    }
    run.feature("solid.extrude", args)?;
    Ok(())
}

/// The part `name` being built gets the half-section `section`, (r, z) points of a closed polygon
/// drawn on the plane through its axis, revolved about the axis: its body, or joined, or cut.
pub(crate) fn revolve(run: &mut Run, name: &str, what: &str, section: &[P], op: Op) -> Result<(), Failure> {
    revolve_pieces(run, name, what, &[polygon(&tidy(section))], op)
}

/// [`revolve`] for a section of arcs and lines.
pub(crate) fn revolve_pieces(run: &mut Run, name: &str, what: &str, pieces: &[Piece], op: Op) -> Result<(), Failure> {
    let feature = format!("{name} {what}");
    let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), Plane::Axial, pieces))?;
    let mut args = json!({"sketch": sketch, "axis": "y", "operation": op.word(), "name": feature});
    if op == Op::New {
        args["body_name"] = json!(name);
    } else {
        args["targets"] = json!([run.body()]);
    }
    run.feature("solid.revolve", args)?;
    Ok(())
}

/// Adds `notes` to a reply's `warnings`, once each.
pub(crate) fn warn(out: &mut Value, notes: &[String]) {
    let mut all: Vec<Value> = out.get("warnings").and_then(Value::as_array).cloned().unwrap_or_default();
    for note in notes {
        if !all.iter().any(|w| w.as_str() == Some(note.as_str())) {
            all.push(json!(note));
        }
    }
    if !all.is_empty() {
        out["warnings"] = json!(all);
    }
}

/// Parts held where they are on another, as [`Run::fixed_on`] holds one, made with one
/// `joint.rigid_group` a group after the run's own joints instead of a joint each: a case's other
/// half, its ring and its pins cost one host call. Each group is its holder's occurrence first.
#[derive(Default)]
pub(crate) struct Held {
    groups: Vec<(String, Vec<u64>, Vec<String>)>,
}

impl Held {
    /// `parts` held where they are on `on`, both parts of `run`.
    pub(crate) fn hold(&mut self, run: &Run, on: usize, parts: &[usize]) {
        let all = run.parts();
        let held: Vec<usize> = parts.iter().copied().filter(|&p| p != on).collect();
        if held.is_empty() {
            return;
        }
        let mut occurrences = vec![all[on].occurrence];
        occurrences.extend(held.iter().map(|&p| all[p].occurrence));
        let mut names: Vec<String> = Vec::new();
        for &p in &held {
            if !names.contains(&all[p].name) {
                names.push(all[p].name.clone());
            }
        }
        self.groups.push((all[on].name.clone(), occurrences, names));
    }

    /// Makes the groups, after [`Run::finish`] made the run's own joints, and says in `out`'s
    /// `held` what holds what.
    pub(crate) fn make(&self, host: &mut dyn Host, out: &mut Value) -> Result<(), Failure> {
        let mut said = Vec::new();
        for (on, occurrences, names) in &self.groups {
            host.run("joint.rigid_group", json!({"occurrences": occurrences}))?;
            said.push(json!({"on": on, "parts": names, "joints": occurrences.len() - 1}));
        }
        if !said.is_empty() {
            out["held"] = json!(said);
        }
        Ok(())
    }
}

/// Micrometre precision keeps the commands short.
pub(crate) fn round(x: f64) -> f64 {
    // `+ 0.0` turns -0.0 into 0.0.
    (x * 1e6).round() / 1e6 + 0.0
}

/// A length in a name or a reply: `5.5`, `6`.
pub(crate) fn short(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// Each point with its coordinates rounded to a micrometre, as the sketch keeps them.
pub(crate) fn tidy(pts: &[P]) -> Vec<P> {
    pts.iter().map(|p| [round(p[0]), round(p[1])]).collect()
}

/// A rectangle from `a` to `b`, closed.
pub(crate) fn rect(a: P, b: P) -> Piece {
    polygon(&tidy(&[[a[0], a[1]], [b[0], a[1]], [b[0], b[1]], [a[0], b[1]]]))
}

/// A circle about `c`.
pub(crate) fn circle(c: P, r: f64) -> Piece {
    Piece::Circle { c: [round(c[0]), round(c[1])], r: round(r) }
}

/// The screw lengths sold, mm.
pub(crate) const SCREW_LENGTHS: [f64; 16] = [3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 25.0, 30.0, 35.0, 40.0, 50.0];

/// The shortest screw sold at least `need` long (the longest when none is).
pub(crate) fn screw_length(need: f64) -> f64 {
    SCREW_LENGTHS.into_iter().find(|l| *l >= need - 1e-9).unwrap_or(50.0)
}

/// The shortest screw sold at least `need` long when it is no longer than `most`; else the longest
/// sold no longer than `most`.
pub(crate) fn screw_between(need: f64, most: f64) -> f64 {
    let l = screw_length(need);
    if l <= most + 1e-9 {
        l
    } else {
        SCREW_LENGTHS.into_iter().filter(|x| *x <= most + 1e-9).fold(SCREW_LENGTHS[0], f64::max)
    }
}

/// A size given at 1/10, at this scale: `tenth` rounded to `step`, at least `min`; a size typed is
/// used as it is.
pub(crate) fn scaled(p: &Params, key: &str, ctx: &Ctx, tenth: f64, min: f64, step: f64) -> f64 {
    let given = p.num(key);
    if given > 0.0 {
        given
    } else {
        ctx.scale.size(tenth, min, step)
    }
}
