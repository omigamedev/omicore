//! The plugin's commands: each entry's form, and how it builds what the form asks for. Every part
//! is a component of its own, drawn about its own origin as it prints: on its bed face at z = 0,
//! growing up +Z. Its print face is marked, its bed edges chamfered against elephant's foot.

pub mod battery;
pub mod motor;
pub mod servo;
pub mod tray;

use crate::grid::Grid;
use crate::model::{Place, Run};
use crate::outline::{Outline, Piece, P};
use crate::schema::{num, Entry, Field, Params};
use crate::settings::{Printer, Settings};
use crate::shapes::{circle, rect, rounded};
use crate::sketch::{Plane, Sketch};
use crate::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::FRAC_PI_2;

/// Every entry, in the menus' order.
pub fn all() -> Vec<Entry> {
    vec![battery::entry(), tray::entry(), motor::entry(), servo::entry()]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Runs `entry`: its inputs are checked against its form, then against each other and the design's
/// printer, all before the first command that changes the design.
pub fn execute(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", "unknown entry".into()))?;
    let p = Params::check(&declared, params)?;
    match entry {
        "battery" => battery::build(host, &p),
        "tray" => tray::build(host, &p),
        "motor-mount" => motor::build(host, &p),
        "servo-mount" => servo::build(host, &p),
        _ => Err(Failure::Input("entry", "unknown entry".into())),
    }
}

/// The sections of OmiPower's README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omipower#", $anchor)
        };
    }
    pub const CELLS: &str = section!("cells-and-layouts");
    pub const CONTACTS: &str = section!("contacts-and-the-spring-check");
    pub const HOLDER: &str = section!("the-holder");
    pub const MOTORS: &str = section!("motor-mounts");
    pub const SCREWS: &str = section!("screw-depth-and-mesh-slots");
    pub const SERVOS: &str = section!("servo-mounts-and-horns");
    pub const TRAYS: &str = section!("trays-and-boxes");
    pub const GRID: &str = section!("the-grid");
    pub const PRINTING: &str = section!("printing-without-supports");
}

/// An entry of the plugin: its ribbon group and icon from its name.
pub(crate) fn entry(name: &'static str, title: &'static str, ribbon: &'static str, fields: Vec<Field>) -> Entry {
    let group = if name.ends_with("-mount") { "Mounts" } else { "Power" };
    let icon = match name {
        "battery" => "icons/battery.svg",
        "tray" => "icons/tray.svg",
        "motor-mount" => "icons/motor-mount.svg",
        _ => "icons/servo-mount.svg",
    };
    Entry { name, title, ribbon, group, icon, job: false, read: false, hook: false, fields }
}

/// The grid a part's holes are on, in a section of its own.
pub(crate) fn grid_field(section: &'static str) -> Field {
    crate::grid::grid_field().link(readme::GRID).section(section)
}

/// The thickness of a part's walls.
pub(crate) fn wall_field(default: f64) -> Field {
    num("wall", "Walls (mm)", default, 0.8, 10.0)
        .help("How thick the walls are, in mm: at least two printed lines (0.84 mm with a 0.4 mm nozzle). Walls never scale with the model. 1.6 to 2.4 is usual")
        .link(readme::PRINTING)
}

/// The thickness of a part's floor.
pub(crate) fn floor_field(default: f64) -> Field {
    num("floor", "Floor (mm)", default, 0.6, 10.0).help("How thick the floor under the contents is, in mm, in whole layers. 1.2 to 2.4 is usual").link(readme::PRINTING)
}

/// Whether the bought part is shown beside the printed one.
pub(crate) fn reference_field(title: &'static str, help: &'static str) -> Field {
    crate::schema::flag("reference", title, true).help(help)
}

/// Starts a run of parts named after `stems`, and tells whether it is a form's preview. The parts
/// go into the design itself, whatever component is active, which is active again afterwards:
/// their chamfers and print faces are picked by points (see [`Run::start_in_design`]). Called
/// after every input is checked.
pub(crate) fn start<'h>(host: &'h mut dyn Host, stems: &[String]) -> Result<(Run<'h>, bool), Failure> {
    let mut run = Run::start_in_design(host, stems, "XY")?;
    let preview = run.preview()?;
    Ok((run, preview))
}

/// What an extrusion does to the part being built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    /// Makes the part's body.
    New,
    Join,
    Cut,
}

/// The part being built gets `pieces`, drawn on `plane`, extruded `distance` along the plane's
/// normal from `from` along it: its body, or joined to it, or cut from it. The sketch is named
/// `<part> <what> profile` and the feature `<part> <what>`. Nothing for no pieces.
#[allow(clippy::too_many_arguments)]
pub(crate) fn extrude(run: &mut Run, part: &str, what: &str, plane: Plane, pieces: &[Piece], from: f64, distance: f64, op: Op) -> Result<(), Failure> {
    if pieces.is_empty() {
        return Ok(());
    }
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} profile"), plane, pieces))?;
    let mut args = json!({"sketch": sketch, "distance": round(distance), "name": format!("{part} {what}")});
    if from.abs() > 1e-9 {
        args["start_offset"] = json!(round(from));
    }
    match op {
        Op::New => {
            args["operation"] = json!("new");
            args["body_name"] = json!(part);
        }
        Op::Join | Op::Cut => {
            args["operation"] = json!(if op == Op::Join { "join" } else { "cut" });
            args["targets"] = json!([run.body()]);
        }
    }
    run.feature("solid.extrude", args)?;
    Ok(())
}

/// The plane through the part's axis square to X, at x = 0: sketch x is the part's Y and sketch
/// y its Z, and extruding goes along +X (from `start_offset`).
pub(crate) fn yz() -> Plane {
    Plane::AxialAt(FRAC_PI_2)
}

/// The plane square to Y at y = `y`: sketch x is the part's X and sketch y its Z, and extruding goes
/// along −Y.
pub(crate) fn xz(y: f64) -> Plane {
    Plane::Front(-y)
}

/// Ends a printed part: its bed edges (one point on each tangent chain of them) chamfered against
/// elephant's foot, twice the printer's elephant foot (0.4 mm by default), and its print face
/// marked at `face`, a point on its bed face. A preview leaves both out.
pub(crate) fn finish_part(run: &mut Run, part: &str, edges: &[[f64; 3]], face: [f64; 3], printer: &Printer, preview: bool) -> Result<(), Failure> {
    if preview {
        return Ok(());
    }
    let distance = bed_chamfer(printer);
    if !edges.is_empty() && distance > 0.0 {
        let body = run.body();
        run.feature("solid.chamfer", json!({"edges": edges, "distance": round(distance), "body": body, "name": format!("{part} bed chamfer")}))?;
    }
    run.print_face(face)
}

/// The chamfer on edges that lie on the bed: twice the elephant foot, 0.3 to 0.6 mm.
pub(crate) fn bed_chamfer(printer: &Printer) -> f64 {
    if printer.elephant_foot <= 0.0 {
        return 0.0;
    }
    (2.0 * printer.elephant_foot).clamp(0.3, 0.6)
}

/// The flat face a part prints on, as omicore's `kit::print_point` takes it: its footprint on the
/// bed, from −`half` to `half` with its corners rounded to `corner`, drawn in by the chamfer
/// [`finish_part`] cuts round its bed edge ([`bed_chamfer`]), less `holes`, what is cut through
/// the bed.
pub(crate) fn bed_face(half: [f64; 2], corner: f64, printer: &Printer, holes: &[Piece]) -> Outline {
    let ce = bed_chamfer(printer);
    let mut face = rounded([-half[0] + ce, -half[1] + ce], [half[0] - ce, half[1] - ce], (corner - ce).max(0.0));
    face.extend(holes.iter().cloned());
    face
}

/// Where a part marks its print face: the deepest point of its flat face `face` ([`bed_face`])
/// along X through its middle, from −`half_x` to `half_x`, well inside its walls, clear of the
/// chamfer and of every hole. None when the face has no such point.
pub(crate) fn face_point(face: &[Piece], half_x: f64) -> Option<[f64; 3]> {
    crate::kit::print_point(face, [-half_x, 0.0], [half_x, 0.0]).map(|(p, _)| [round(p[0]), round(p[1]), 0.0])
}

/// Micrometre precision keeps the commands short.
pub(crate) fn round(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// A length for a name or a reply: 8, 2.5.
pub(crate) fn mm(x: f64) -> String {
    crate::motors::short(x)
}

/// The design's printer and scale: one `parameters.list`.
pub(crate) fn settings(host: &mut dyn Host) -> Result<Settings, Failure> {
    crate::settings::read(host)
}

/// Adds `notes` to a reply's `notes`, once each.
pub(crate) fn note(out: &mut Value, key: &str, notes: Vec<String>) {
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

/// A material note for parts near heat: PLA softens at about 57 °C (the plan's material presets).
pub(crate) fn material_notes(printer: &Printer, hot: bool) -> Vec<String> {
    let mut notes = Vec::new();
    if hot && printer.material_kind() == Some(crate::hardware::Material::Pla) {
        notes.push("the printer's material is PLA, which softens at about 57 °C; motors run up to 77 °C, so print this in PETG, ASA or PC".into());
    }
    notes
}

/// A base plate: its outline, and the holes and slots through it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Base {
    /// Half its length and width.
    pub half: [f64; 2],
    pub corner: f64,
    /// The grid's holes: their centres and diameter as drawn.
    pub holes: Vec<P>,
    pub hole: f64,
    /// Slots for straps and ties, as drawn.
    pub slots: Vec<Piece>,
}

impl Base {
    /// The plate seen from above: its outline with its holes and slots in it.
    pub fn outline(&self) -> Outline {
        let [hx, hy] = self.half;
        let mut pieces = rounded([-hx, -hy], [hx, hy], self.corner);
        pieces.extend(self.holes.iter().map(|&c| circle(c, self.hole / 2.0)));
        pieces.extend(self.slots.iter().cloned());
        pieces
    }

    pub fn describe(&self) -> Value {
        json!({"length_mm": round(2.0 * self.half[0]), "width_mm": round(2.0 * self.half[1]), "grid_holes": self.holes.len(), "strap_slots": self.slots.len()})
    }

    /// The flat face the plate prints on ([`bed_face`]), with `holes` cut through the part's
    /// bed besides the plate's own.
    pub fn bed(&self, printer: &Printer, holes: &[Piece]) -> Outline {
        let mut cut: Vec<Piece> = self.holes.iter().map(|&c| circle(c, self.hole / 2.0)).collect();
        cut.extend(self.slots.iter().cloned());
        cut.extend(holes.iter().cloned());
        bed_face(self.half, self.corner, printer, &cut)
    }
}

/// Grid holes in flanges at both ends (±X) of a body `body` long and wide: a row at each end, one
/// pitch past the body or more, both rows a whole number of pitches apart. Returns the holes and
/// how far the flanges reach from the centre.
pub(crate) fn end_flanges(grid: &Grid, body: [f64; 2], hole: f64) -> (Vec<P>, f64) {
    let r = hole / 2.0;
    let least = body[0] / 2.0 + (r + 1.5).max(grid.pitch / 2.0);
    let x = (2.0 * least / grid.pitch - 1e-9).ceil() * grid.pitch / 2.0;
    let ys = grid.row(grid.fits(body[1], r + 1.5).max(1));
    let holes = [-x, x].iter().flat_map(|&x| ys.iter().map(move |&y| [round(x), y])).collect();
    (holes, x + r + 2.0)
}

/// The room a strap slot takes across: the strap's thickness and play.
pub(crate) const STRAP_SLOT: f64 = 3.0;

/// Slots for a strap at each x of `xs`, `width` wide, in flanges either side (±Y) of a body
/// `half_width` from its centre. Returns the slots and how far the flanges reach.
pub(crate) fn strap_slots(xs: &[f64], half_width: f64, width: f64) -> (Vec<Piece>, f64) {
    let (y0, y1) = (half_width + 1.2, half_width + 1.2 + STRAP_SLOT);
    let half = (width + 1.0) / 2.0;
    let slots = xs.iter().flat_map(|&x| [rect([x - half, y0], [x + half, y1]), rect([x - half, -y1], [x + half, -y0])]).collect();
    (slots, y1 + 1.6)
}

/// Where the straps go along a body `length` long: one in the middle, two a quarter in from the
/// ends of a long one.
pub(crate) fn strap_places(length: f64, count: u32) -> Vec<f64> {
    let n = count.max(1);
    (0..n).map(|k| round((f64::from(k) + 0.5 - f64::from(n) / 2.0) * length / f64::from(n))).collect()
}

/// A slide lid: a printed plate with 45° edges that slides along X into grooves near the top of a
/// holder's two side walls, from its open end. It prints on its wide face, its edges leaning in,
/// and the grooves' undersides are 45° slopes: neither needs support.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lid {
    /// Half the width between the side walls.
    pub half_width: f64,
    /// The closed end's inner face, and the open end's outer face (x).
    pub x: (f64, f64),
    /// The lid's underside (z).
    pub z: f64,
    pub thickness: f64,
    /// How deep the grooves go into the walls.
    pub groove: f64,
    /// The room left round the lid, a side.
    pub room: f64,
}

/// A slide lid's thickness. // proposal
pub(crate) const LID: f64 = 2.0;

impl Lid {
    /// The lid for walls `wall` thick, or why they cannot take one: the grooves leave two printed
    /// lines of wall, and are at least 0.6 deep.
    pub fn new(half_width: f64, x: (f64, f64), z: f64, wall: f64, printer: &Printer) -> Result<Lid, String> {
        let groove = (wall - printer.min_wall()).min(1.2);
        if groove < 0.6 - 1e-9 {
            return Err(format!("walls of {} mm leave no room for a slide lid's grooves: they need {} mm or more", mm(wall), mm(printer.min_wall() + 0.6)));
        }
        let lid = Lid { half_width, x, z, thickness: LID, groove, room: printer.gap };
        if lid.print_point().is_none() {
            return Err(format!("a slide lid {} mm long leaves no flat face to print on beside its finger notch", mm(round(x.1 - x.0))));
        }
        Ok(lid)
    }

    /// The finger notch's radius, at the open end.
    fn notch(&self) -> f64 {
        5.0_f64.min(self.half_width * 0.6)
    }

    /// Where the lid's print face is marked: the deepest point of its underside along its middle,
    /// clear of its ends and the finger notch.
    fn print_point(&self) -> Option<[f64; 3]> {
        let (x0, x1) = (self.x.0 + self.room, self.x.1);
        let foot = self.half_width + self.groove - self.room * std::f64::consts::SQRT_2;
        let face = [rect([x0, -foot], [x1, foot]), circle([x1, 0.0], self.notch())];
        crate::kit::print_point(&face, [x0, 0.0], [x1, 0.0]).map(|(p, _)| [round(p[0]), round(p[1]), 0.0])
    }

    /// Cuts the holder's channel (what stands above the lid's underside between the walls) and its
    /// grooves, through the open end. `top` is the holder's top.
    pub fn cut(&self, run: &mut Run, part: &str, top: f64) -> Result<(), Failure> {
        let (x0, x1) = self.x;
        let w = self.half_width;
        extrude(run, part, "lid channel", Plane::Across(self.z), &[rect([x0, -w], [x1 + 0.5, w])], 0.0, top - self.z + 1.0, Op::Cut)?;
        let (d, z) = (self.groove, self.z);
        let grooves = [crate::outline::polygon(&[[w - 0.01, z], [w + d, z], [w - 0.01, z + d + 0.01]]), crate::outline::polygon(&[[-w + 0.01, z], [-w + 0.01, z + d + 0.01], [-w - d, z]])];
        extrude(run, part, "lid grooves", yz(), &grooves, x0, x1 + 0.5 - x0, Op::Cut)
    }

    /// The necks behind the grooves, in walls `wall` thick, the lid over `mass` g of contents: the
    /// knock ([`crate::layers::KNOCK`]) lifts them into the lid, whose edges pry the walls above
    /// the grooves off the necks under them, across the layers, about a wall's thickness out.
    pub fn neck(&self, wall: f64, mass: f64, material: &str) -> omicore::grain::Load {
        use crate::layers::{self, GRAVITY, KNOCK};
        let neck = wall - self.groove;
        let per_mm = mass / 1000.0 * KNOCK * GRAVITY / (2.0 * (self.x.1 - self.x.0));
        let sigma = layers::wall_stress(per_mm, wall, neck);
        let what = omicore::grain::bend("the walls' necks behind the lid's grooves, the lid pushed up", omicore::grain::Z);
        layers::sized(what, material, sigma, &format!("under {} g of contents knocked at {KNOCK} g", mass.round()))
    }

    /// The lid's section seen along X (y across, z up from its underside).
    pub fn section(&self) -> Piece {
        let (w, d, c, t) = (self.half_width, self.groove, self.room, self.thickness);
        let foot = w + d - c * std::f64::consts::SQRT_2;
        let knee = d + c - c * std::f64::consts::SQRT_2;
        crate::outline::polygon(&[[-foot, 0.0], [foot, 0.0], [w - c, knee], [w - c, t], [-(w - c), t], [-(w - c), knee]])
    }

    /// Builds the lid as a part of its own, placed in its grooves, sliding along X. Returns its
    /// index.
    pub fn build(&self, run: &mut Run, stem: &str, printer: &Printer, preview: bool) -> Result<usize, Failure> {
        let (index, name) = run.part(stem)?;
        let (x0, x1) = (self.x.0 + self.room, self.x.1);
        extrude(run, &name, "plate", yz(), &[self.section()], x0, x1 - x0, Op::New)?;
        // A notch to pull it by, at the open end.
        extrude(run, &name, "finger notch", Plane::Across(0.0), &[circle([x1, 0.0], self.notch())], 0.0, self.thickness + 0.5, Op::Cut)?;
        // Lid::new made sure it has a print face.
        if let Some(at) = self.print_point() {
            finish_part(run, &name, &[], at, printer, preview)?;
        }
        // Flat, its loads all in its layers: pushed up by what it covers, its edges under the
        // grooves' slopes.
        run.layers(
            crate::layers::grain(printer, "flat, on its wide face")
                .load(omicore::grain::bend("the lid, pushed up by what it covers", omicore::grain::X))
                .load(omicore::grain::bend("its 45° edges, pushed up under the grooves", omicore::grain::Y)),
        );
        run.place(index, Place::shift([0.0, 0.0, self.z]));
        Ok(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flange_holes_lie_on_the_grid_clear_of_the_body() {
        let g = Grid::omi(crate::settings::Scale::DEFAULT);
        let (holes, reach) = end_flanges(&g, [57.0, 33.0], 5.0);
        // Rows at ±35, 70 apart: seven pitches, half a pitch past the body's 28.5 or more.
        assert!(holes.iter().all(|h| h[0].abs() == 35.0));
        assert_eq!(holes.len(), 2 * 3);
        assert!((reach - (35.0 + 2.5 + 2.0)).abs() < 1e-9);
        let (slots, reach) = strap_slots(&[0.0], 20.0, 20.0);
        assert_eq!(slots.len(), 2);
        assert!((reach - (20.0 + 1.2 + STRAP_SLOT + 1.6)).abs() < 1e-9);
        assert_eq!(strap_places(100.0, 2), [-25.0, 25.0]);
        assert_eq!(strap_places(100.0, 1), [0.0]);
    }

    #[test]
    fn a_lid_prints_on_its_underside_clear_of_its_ends_and_its_notch() {
        let p = Printer::default();
        let margin = crate::kit::PRINT_FACE_MARGIN;
        let lid = Lid::new(20.0, (-50.0, 52.0), 15.0, 2.0, &p).unwrap();
        let at = lid.print_point().unwrap();
        assert!(at[1] == 0.0 && at[0] - (-50.0 + p.gap) >= margin && 52.0 - lid.notch() - at[0] >= margin, "{at:?}");
        // 2 mm in from the closed end was in the notch of a lid 4 mm long; one with no room
        // beside its notch is refused.
        let short = Lid { x: (-1.0, 8.0), ..lid };
        let at = short.print_point().unwrap();
        assert!(at[0] - (-1.0 + p.gap) >= margin && 8.0 - short.notch() - at[0] >= margin, "{at:?}");
        assert!(Lid::new(20.0, (-1.0, 3.0), 15.0, 2.0, &p).is_err());
    }

    #[test]
    fn a_lid_fits_its_grooves_with_room() {
        let p = Printer::default();
        let lid = Lid::new(10.0, (-20.0, 22.0), 15.0, 1.6, &p).unwrap();
        // Walls of 1.6 leave grooves 0.76 deep beside two lines (0.84).
        assert!((lid.groove - 0.76).abs() < 1e-9);
        let crate::outline::Piece::Line(pts) = lid.section() else { panic!() };
        // Its foot reaches into the grooves less the room, square to their slope.
        assert!((pts[1][0] - (10.0 + 0.76 - 0.3 * std::f64::consts::SQRT_2)).abs() < 1e-9);
        assert!(Lid::new(10.0, (-20.0, 22.0), 15.0, 1.2, &p).is_err());
    }
}
