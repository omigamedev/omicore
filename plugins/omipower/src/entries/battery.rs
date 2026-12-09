//! Battery holders (plan, section 6.2, `battery`). Cylindrical cells lie along X in cradles whose
//! walls wrap over them, side by side or end to end, with a metal contact at each end of each row:
//! a plate in a slot 0.1 mm wider than the metal where the cell's + end is, flush with the face the
//! cell bears on when the cell pushes it home, and at its − end a
//! compliant contact that takes up the cells' length spread: a spring printed with the holder (a
//! zig-zag flexure pushing a plate), a bought coil spring on its plate, or a bought leaf contact.
//! Side-by-side cells in series alternate, and a bridging contact joins every other end. 9V blocks
//! lie in pockets with room for their snap clips, and coin cells stack in round pockets under a
//! leaf contact.
//!
//! The holder prints open side up, its contact slots upright and its flexures standing on the bed;
//! its walls wrap over the cells no steeper than the printer's overhang limit. Its snap lips are
//! turned to flex along the layers ([`Turned`]): a slit up through the floor beside each cradle
//! frees the side walls, which stand as beams between the end walls, and the lips wrap over the
//! middle third of each cell.

use super::{
    bed_face, end_flanges, extrude, face_point, finish_part, floor_field, grid_field, mm, note, readme, round, settings, strap_places, strap_slots, wall_field, xz, yz, Base, Lid, Op,
};
use crate::cells::{self, Cell, Chemistry, Contact, Form, Travel, PRELOAD};
use crate::grid::Grid;
use crate::layers::{self, CELL_DENSITY, GRAVITY, KNOCK, SPRING_FORCE};
use omicore::grain::{self, Grain};
use crate::model::Run;
use crate::outline::{polygon, Piece, P};
use crate::schema::{above, choice, int, num, opt, Entry, Opt, Params, When};
use crate::settings::{Printer, Settings};
use crate::shapes::{centred, circle, cradle, rect, rounded, teardrop};
use crate::sketch::Plane;
use crate::{Failure, Host};
use serde_json::{json, Value};

const CELL_OPTIONS: [Opt; 14] = [
    opt("aa", "AA").tip("Ø14.5 × 50.5 at most, 49.5 at least: alkaline or NiMH, 1.2 to 1.5 V").image("pictures/cell-aa.png"),
    opt("aaa", "AAA").tip("Ø10.5 × 44.5 at most, 43.3 at least: alkaline or NiMH").image("pictures/cell-aaa.png"),
    opt("c", "C").tip("Ø26.2 × 50.0 at most, 48.5 at least").image("pictures/cell-c.png"),
    opt("d", "D").tip("Ø34.2 × 61.5 at most, 59.5 at least").image("pictures/cell-d.png"),
    opt("9v", "9V block").tip("26.5 × 17.5 × 48.5 at most, its snaps 12.7 apart: held in a pocket with room for its snap clip").image("pictures/cell-9v.png"),
    opt("14500", "14500 Li-ion").tip("AA-sized lithium-ion, 3.7 V: Ø14.5 × 49.0 to 50.5").image("pictures/cell-14500.png"),
    opt("16340", "16340 / CR123A").tip("Ø17 × 34.0 to 35.2: a 16340 Li-ion (3.7 V) or a CR123A (3 V)").image("pictures/cell-16340.png"),
    opt("18650-flat", "18650 flat top").tip("Ø18.4 × 64.7 to 65.0: an unprotected flat-top cell, as welded packs use").image("pictures/cell-18650-flat.png"),
    opt("18650-button", "18650 button top").tip("Ø18.4 × 66.5 to 67.5: an unprotected cell with a button").image("pictures/cell-18650-button.png"),
    opt("18650-protected", "18650 protected").tip("Ø18.6 × 69 to 71: a cell with its protection circuit, a little longer").image("pictures/cell-18650-protected.png"),
    opt("18650-any", "18650, any").tip("A slot for any 18650 from flat top to protected: 6.3 mm of length spread, which only a long coil spring takes up").image("pictures/cell-18650-any.png"),
    opt("21700", "21700").tip("Ø21.7 × 69.85 to 70.2").image("pictures/cell-21700.png"),
    opt("cr2032", "CR2032 coin").tip("Ø20 × 3.2: stacked in a round pocket under a leaf contact").image("pictures/cell-cr2032.png"),
    opt("custom", "Custom").tip("A cylindrical cell of your own: its largest diameter and its longest and shortest length").image("pictures/cell-custom.png"),
];

/// The cells that are not cylinders: a field for cylinders shows for none of them, so that it
/// shows too when a script leaves the cell out (the default, AA, is a cylinder).
const NOT_CYLINDERS: [&str; 2] = ["9v", "cr2032"];

const LAYOUTS: [Opt; 2] = [
    opt("side", "Side by side").tip("Each cell in a cradle of its own beside the last: series cells alternate, and a bridging contact joins every other end").image("pictures/layout-side.png"),
    opt("line", "End to end").tip("The cells in series in one long cradle, touching + to −; parallel rows side by side").image("pictures/layout-line.png"),
];

const CONTACTS: [Opt; 3] = [
    opt("flexure", "Printed spring").tip("A zig-zag flexure printed with the holder pushes a plate against the cell: no spring to buy. 0.5 to 2 mm of travel, so alkaline and NiMH cells only").image("pictures/contact-flexure.png"),
    opt("spring", "Coil spring (bought)").tip("A coil spring on its contact plate, as battery contacts are sold: any travel, for any cell").image("pictures/contact-spring.png"),
    opt("leaf", "Leaf spring (bought)").tip("A bent leaf contact standing out from its plate").image("pictures/contact-leaf.png"),
];

const COVERS: [Opt; 3] = [
    opt("none", "None").tip("The walls' snap lips hold the cells").image("pictures/cover-none.png"),
    opt("lid", "Slide lid (printed)").tip("A printed lid slides into 45° grooves along the side walls, from the + end").image("pictures/cover-lid.png"),
    opt("strap", "Strap").tip("Slots either side for a hook-and-loop strap round the holder and its cells").image("pictures/cover-strap.png"),
];

const EXITS: [Opt; 3] = [
    opt("end", "Through the ends").tip("A hole through the end wall behind each end contact").image("pictures/exit-end.png"),
    opt("side", "Through the sides").tip("A hole through the side wall beside each end contact").image("pictures/exit-side.png"),
    opt("bottom", "Through the floor").tip("A slot down through the floor under each end contact, for its solder tab").image("pictures/exit-bottom.png"),
];

pub fn entry() -> Entry {
    let cylinders = || When::NoneOf("cell", &NOT_CYLINDERS);
    let custom = || When::Is("cell", "custom");
    let coin = || When::Is("cell", "cr2032");
    let plates = || When::NoneOf("cell", &["9v"]);
    let contact = |kind: &'static str| cylinders().and(When::Is("contact", kind));
    let fields = vec![
        choice("cell", "Cell", "aa", &CELL_OPTIONS)
            .help("The cells the holder takes. Pockets are sized from the largest cell the standard allows, and the contacts' travel from its spread in length")
            .link(readme::CELLS)
            .section("Cells"),
        above("cell_diameter", "Cell diameter (mm)", 14.5, 0.0, 100.0).help("The largest diameter of your cells, in mm").when(custom()),
        above("cell_length", "Longest cell (mm)", 50.5, 0.0, 300.0).help("The longest cell, button included, in mm").when(custom()),
        above("cell_length_min", "Shortest cell (mm)", 49.5, 0.0, 300.0).help("The shortest cell, in mm: the contacts take up the difference").when(custom()),
        int("series", "Cells in series", 2, 1, 8).help("How many cells add their volts: 2 AA give 3 V. Coin cells in series stack in one pocket"),
        int("parallel", "Cells in parallel", 1, 1, 4).help("How many rows of cells share the load, side by side: the volts stay, the capacity adds up"),
        choice("layout", "Layout", "side", &LAYOUTS).help("How cells in series lie: side by side, or end to end in one cradle").link(readme::CELLS).when(cylinders()),
        num("plate_width", "Plate width (mm, 0 = from the cell)", 0.0, 0.0, 40.0)
            .help("The width of your contact plates, in mm: their slots are 0.2 mm wider. 0 takes 0.7 × the cell's diameter: 10 for AA, as Keystone's AA plates are")
            .link(readme::CONTACTS)
            .section("Contacts")
            .when(plates()),
        num("plate_height", "Plate height (mm, 0 = its width)", 0.0, 0.0, 40.0).help("The height of your contact plates, in mm, centred on the cell's axis. 0 makes them square").when(cylinders()),
        above("plate_thickness", "Plate thickness (mm)", 0.5, 0.0, 2.0)
            .help("The thickness of your contact plates, in mm: their slots are 0.1 mm thicker, and the printer's hole compensation more. Keystone's are 0.4 to 0.51; nickel strip 0.15")
            .when(plates()),
        choice("contact", "Spring", "flexure", &CONTACTS)
            .help("What presses each cell's − end and takes up the cells' spread in length. Printed by default; bought springs suit any cell")
            .link(readme::CONTACTS)
            .when(cylinders()),
        num("flex_travel", "Flexure travel (mm)", 2.0, cells::FLEXURE_TRAVEL.0, cells::FLEXURE_TRAVEL.1)
            .help("How far the printed spring is made to give, in mm: 1 to 2 mm prints and flexes well in PETG. It must cover the cells' spread and 0.5 mm of preload")
            .when(cylinders().and(When::NoneOf("contact", &["spring", "leaf"]))),
        num("spring_od", "Spring outside Ø (mm, 0 = from the cell)", 0.0, 0.0, 40.0).help("Your coil spring's outside diameter, in mm. 0: about half the cell's diameter, 7 for AA").when(contact("spring")),
        num("spring_free", "Spring free length (mm, 0 = from the cell)", 0.0, 0.0, 60.0)
            .help("Your coil spring's length unloaded, in mm, from its plate. 0 picks one that covers the cells' spread with room to spare")
            .when(contact("spring")),
        num("spring_solid", "Spring solid length (mm, 0 = 2)", 0.0, 0.0, 30.0).help("Your coil spring's length pressed flat, in mm: its travel is the free length less this").when(contact("spring")),
        above("leaf_free", "Leaf height (mm)", 3.5, 0.0, 10.0)
            .help("How far your leaf contact stands out from its plate (or a coin cell's strip bows down), unloaded, in mm")
            .when(contact("leaf").or(coin())),
        above("leaf_travel", "Leaf travel (mm)", 2.5, 0.0, 10.0).help("How far your leaf contact may be pressed, in mm: at most its height").when(contact("leaf").or(coin())),
        choice("wire_exit", "Wires leave", "end", &EXITS).help("Where the wires of the pack's two end contacts leave the holder").when(cylinders()),
        wall_field(1.6).section("Holder"),
        floor_field(1.2),
        num("lips", "Snap lips (°)", 20.0, 0.0, 45.0)
            .help("How far the walls wrap over the cells, in degrees above their middle, so that they snap in and stay: 15 to 25. It is their overhang, so it stays within the printer's limit")
            .link(readme::HOLDER)
            .when(cylinders()),
        choice("cover", "Cover", "none", &COVERS).help("What keeps the cells in besides the lips").link(readme::HOLDER).when(When::NoneOf("cell", &["cr2032"])),
        above("strap_width", "Strap width (mm)", 20.0, 0.0, 50.0).help("The width of your strap, in mm: its slots are 1 mm wider and 3 mm across").when(When::Is("cover", "strap")),
        grid_field("Mounting"),
    ];
    super::entry("battery", "Battery holder", "Battery", fields)
}

/// The cell the inputs name.
fn read_cell(p: &Params) -> Result<Cell, Failure> {
    let key = p.choice("cell");
    if key == "custom" {
        let (d, long, short) = (p.num("cell_diameter"), p.num("cell_length"), p.num("cell_length_min"));
        if short > long {
            return Err(Failure::Input("cell_length_min", format!("is {} mm, longer than the longest cell, {} mm", mm(short), mm(long))));
        }
        return Ok(cells::custom(d, long, short));
    }
    cells::cell(key).ok_or_else(|| Failure::Input("cell", "is not a cell this holder knows".into()))
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let s = settings(host)?;
    let cell = read_cell(p)?;
    let wall = p.num("wall");
    if wall + 1e-9 < s.printer.min_wall() {
        return Err(Failure::Input("wall", format!("is thinner than two printed lines ({} mm with this printer)", mm(round(s.printer.min_wall())))));
    }
    match cell.form {
        Form::Cylinder => {
            let h = Holder::plan(p, &s, cell)?;
            h.build(host, &s.printer)
        }
        Form::NineVolt => nine_volt(host, p, &s, cell),
        Form::Coin => coin(host, p, &s, cell),
    }
}

/// Which end of the holder: −X or +X.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    A,
    B,
}

impl End {
    fn name(self) -> &'static str {
        match self {
            End::A => "-X",
            End::B => "+X",
        }
    }
}

/// One metal contact at one end: the rows it touches, and whether it is one of the pack's ends.
#[derive(Clone, Debug, PartialEq)]
struct Group {
    end: End,
    /// Its first and last row.
    rows: (usize, usize),
    /// The pack's + or − end; none for a bridge.
    terminal: Option<bool>,
}

/// Where a pack's wires leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exit {
    End,
    Side,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cover {
    None,
    Lid,
    Strap,
}

fn cover_of(p: &Params) -> Cover {
    match p.choice("cover") {
        "lid" => Cover::Lid,
        "strap" => Cover::Strap,
        _ => Cover::None,
    }
}

/// A printed flexure's sizes: its beams, the links between them, the gaps, its pusher, how far its
/// pusher's face stands from the end wall unloaded, and its height.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flex {
    beam: f64,
    link: f64,
    gap: f64,
    pusher: f64,
    free: f64,
    height: f64,
}

/// A holder of cylindrical cells, worked out: every size of it.
#[derive(Clone, Debug)]
struct Holder {
    cell: Cell,
    series: u32,
    parallel: u32,
    inline: bool,
    rows: usize,
    /// Cells end to end in a row.
    in_line: u32,
    /// The cradle's radius, and the rows' pitch.
    r: f64,
    pitch: f64,
    wall: f64,
    /// The walls given, where the side walls grew past them for the lips to fit, and what the lips
    /// would do to the walls given.
    grown: Option<(f64, String)>,
    floor: f64,
    /// The cells' axis height.
    zc: f64,
    /// The plates: width, height, thickness; and their slots' thickness.
    plate: [f64; 3],
    slot: f64,
    contact: Contact,
    travel: Travel,
    /// The interior length between the end faces.
    length: f64,
    lips: f64,
    /// The lips turned to flex along the layers; none when they do not reach over the cells.
    turned: Option<Turned>,
    /// The notch under each middle wall of a plate across several rows, when one is.
    notch: Option<Notch>,
    top: f64,
    lid: Option<Lid>,
    flex: Option<Flex>,
    exit: Exit,
    cover: Cover,
    /// The straps' width, and how many go round the holder.
    strap: f64,
    straps: u32,
    grid: Option<(Grid, f64)>,
    grid_name: &'static str,
    /// The body's outside, and the base plate under it (when it has flanges).
    outside: [f64; 2],
    base: Option<Base>,
}

/// The snap lips, turned (plan 5.3). A wall wrapping over a cell stands on the floor, so a cell
/// pressed in pries it open across the layers, at its root, at every cell change: 1.2 to 1.9% on
/// 1.6 mm walls, where PETG takes 0.7% across them again and again. Here slits up through the
/// floor beside each cradle free each side wall from the floor, so that it stands as a beam along
/// X, and the cell bends it along the layers instead. Each cell has its own beams: the slits stop
/// short of the end walls and of each joint between cells in line, where a web of floor holds the
/// walls, so that a row of cells in line does not hang on one beam its whole length. The lips wrap
/// over the middle third of each cell's stretch, where the beam gives most, the cradle's sides
/// straight elsewhere so the beams' roots are not forced.
#[derive(Clone, Debug, PartialEq)]
struct Turned {
    /// How far the lips reach over a cell, a side.
    reach: f64,
    /// How far the walls give as a cell goes in, an outer one and one between rows: the lip's
    /// reach each in a single row. Between rows, the cell opens the two walls beside it twice the
    /// reach between them, shared by their stiffness; a full row beside it gives its room, then
    /// pushes back through its cell and its outer wall, and the cell's outer wall gives the rest.
    give: [f64; 2],
    /// The slits: how wide, and how far inside the cradle's side their outer face lies.
    slit: f64,
    inset: f64,
    /// The height a slit's outer face meets the cradle at: it is cut 0.3 higher, into the pocket.
    slit_top: f64,
    /// The flat step the floor under the cell ends in beside each slit: 1.2 times two lines wide.
    step: f64,
    /// Each cell's stretch along X: from an end face, or a printed spring's cavity, to the joint
    /// with the next cell in line, or the other end.
    spans: Vec<(f64, f64)>,
    /// The lipped stretches along X, the middle third of each span.
    zones: Vec<(f64, f64)>,
    /// How far the slits stop short of each span's ends: 1.2 × two printed lines past the plates'
    /// slots and wire holes, which reach in front of the end faces. Between two cells in line the
    /// web of floor that holds the walls is twice this long.
    end: f64,
    /// Whether slits free the outer walls from a strap plate's flanges too, outside them.
    outer: bool,
    /// Whether a web past a printed spring's cavity ties the floor under the cell to the walls.
    tied: bool,
    /// The greatest strain at the beams' roots along the layers, of any wall and span.
    strain: f64,
    /// The knock, in g, at which the lips let a cell go: the force that pulls it out past the lips,
    /// friction 0.2 counted ([`layers::LIP_FRICTION`]), over its weight, on the weakest span.
    retention: f64,
    /// The greatest shear the outer walls' twist puts along their layers, MPa, of any span.
    shear: f64,
    /// Where the lips do not fit ([`Turned::fits`]): the side walls that would, up to 2 mm
    /// thicker than those given.
    holding_wall: Option<f64>,
}

/// The middle walls' joint with an end wall whose contact plate spans several rows: the plate is
/// notched under each middle wall, which stays joined to the end wall up to `height`, the plate
/// whole above it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Notch {
    /// Its width (the rows' pitch less the plate's own width), and how deep from the plate's
    /// bottom edge.
    width: f64,
    depth: f64,
    /// The height the middle walls stay joined to the end wall up to.
    height: f64,
}

/// What the turned lips are planned from, besides the cell and the printer.
#[derive(Clone)]
struct TurnedAt {
    rows: usize,
    r: f64,
    zc: f64,
    top: f64,
    wall: f64,
    lips: f64,
    length: f64,
    in_line: u32,
    /// Whether a strap plate's flanges stand out from the outer walls' feet: slits free the walls
    /// from them too.
    outer: bool,
    /// How far the plates' slots and wire holes reach in front of the end faces.
    slot_room: f64,
    /// How far in from each end face the cells' stretch starts: past the contact at a − end.
    rooms: [f64; 2],
    /// How far a printed spring's cavity through the floor reaches in from each end face; 0 where
    /// there is none.
    cavities: [f64; 2],
    /// How far a wire hole through a side wall in front of a printed spring's pusher reaches in
    /// from each end face, its far edge; 0 where there is none. A web past the cavity reaches
    /// past it, the hole out of the walls' roots.
    holes: [f64; 2],
    /// Where a plate across several rows meets the middle walls at an end, how high they stay
    /// joined to it.
    joined: Option<f64>,
    /// Whether the lips alone hold the cells in: no cover.
    hold: bool,
}

impl Turned {
    /// The turned lips; none when they do not reach over the cell. Beside a printed spring's
    /// cavity the walls stand free to the end wall, the floor under the cell a tongue, unless that
    /// strains the walls too far or holds the cells too weakly where a web past the cavity, tying
    /// the floor to the walls there, does neither.
    fn plan(cell: &Cell, printer: &Printer, at: &TurnedAt) -> Option<Turned> {
        let mut t = Turned::chosen(cell, printer, at)?;
        // Lips that do not fit at any lipped stretch: the walls that would, by tenths up to 2 mm
        // thicker. Up to [`GROWN_WALL`], the thinnest with a quarter to spare, or else just, which
        // the holder grows to; past it, the thinnest that fits, which the reply names.
        if !t.fits(printer, at.hold) {
            let fits = |w: f64, spare: f64| {
                let thicker = TurnedAt { wall: w, ..at.clone() };
                Turned::chosen(cell, printer, &thicker).is_some_and(|t| t.spare(printer, at.hold) >= spare - 1e-12)
            };
            let walls: Vec<f64> = (1..=20).map(|k| round(at.wall + 0.1 * f64::from(k))).collect();
            let grown = [SPARE, 1.0].iter().find_map(|&spare| walls.iter().copied().filter(|&w| w <= GROWN_WALL + 1e-9).find(|&w| fits(w, spare)));
            t.holding_wall = grown.or_else(|| walls.iter().copied().find(|&w| fits(w, 1.0)));
        }
        Some(t)
    }

    /// The turned lips, with a web past a printed spring's cavity or without, the one that fits
    /// with more to spare.
    fn chosen(cell: &Cell, printer: &Printer, at: &TurnedAt) -> Option<Turned> {
        let free = Turned::planned(cell, printer, at, false);
        if at.cavities.iter().all(|&c| c <= 0.0) {
            return free;
        }
        // Of the two that fit, the one with more to spare.
        let tied = Turned::planned(cell, printer, at, true).filter(|t| t.fits(printer, at.hold));
        match (&free, tied) {
            (Some(f), Some(t)) if !f.fits(printer, at.hold) || t.spare(printer, at.hold) > f.spare(printer, at.hold) => Some(t),
            (None, Some(t)) => Some(t),
            _ => free,
        }
    }

    /// How much the lips have to spare: the least of what the material takes over their strain
    /// and, when they hold the cells alone, of their hold over the knock.
    fn spare(&self, printer: &Printer, hold: bool) -> f64 {
        lips_spare(&printer.material, self.strain, self.shear, hold.then_some(self.retention))
    }

    /// Whether the lips flex the walls no more than the material takes again and again, twist
    /// them no more than their layers hold, and, when they `hold` the cells alone, hold them
    /// against the knock.
    fn fits(&self, printer: &Printer, hold: bool) -> bool {
        self.spare(printer, hold) >= 1.0 - 1e-12
    }

    /// The turned lips, `tied` past a printed spring's cavity or not.
    fn planned(cell: &Cell, printer: &Printer, at: &TurnedAt, tied: bool) -> Option<Turned> {
        let (r, zc, top, wall, length) = (at.r, at.zc, at.top, at.wall, at.length);
        let d = cell.diameter;
        // The pocket as printed: the hole compensation is the printer's, not room.
        let rp = (d + printer.fit_sliding) / 2.0;
        let reach = layers::lip_reach(d, rp, at.lips);
        if reach < 1e-3 {
            return None;
        }
        // A full neighbour gives its room, at the lip's height, before it holds the wall.
        let room = (rp - d / 2.0) * (1.0 + at.lips.to_radians().sin());
        let slit = (printer.gap + 2.0 * printer.elephant_foot).max(0.6);
        let inset = printer.line;
        let slit_top = zc - (r * r - (r - inset).powi(2)).sqrt();
        // The cells in line lie pushed against the + end at +X, each `cell.length` long at most;
        // the contact in front of a − end, or a printed spring's cavity, is no cell's stretch.
        let n = at.in_line.max(1);
        let joints: Vec<f64> = (1..n).map(|k| length / 2.0 - f64::from(n - k) * cell.length).collect();
        let stretch = |first: f64, last: f64| -> Vec<(f64, f64)> {
            let mut cuts = vec![first];
            cuts.extend(joints.iter().copied());
            cuts.push(last);
            cuts.windows(2).map(|w| (round(w[0]), round(w[1]))).collect()
        };
        // The cells' stretches; and the beams', between the webs that hold the walls: at an end,
        // where the cells' stretch starts, past a contact, but at the end wall beside a printed
        // spring's cavity, which leaves no floor for a web; and at each joint.
        let cells = stretch(-length / 2.0 + at.rooms[0], length / 2.0 - at.rooms[1]);
        let web = |k: usize| match at.cavities[k] {
            c if c <= 0.0 => at.rooms[k],
            c if tied => c.max(at.rooms[k]).max(at.holes[k]),
            _ => 0.0,
        };
        let spans = stretch(-length / 2.0 + web(0), length / 2.0 - web(1));
        let end = at.slot_room + 1.2 * printer.min_wall();
        let step = 1.2 * printer.min_wall();
        // The walls as beams: an outer one, and one between two rows, whose root at an end wall a
        // plate across the rows may cut down to where they stay joined.
        let outer = wall_section(r, wall, inset, slit_top, zc, top, false);
        let middle = (at.rows > 1).then(|| wall_section(r, wall, inset, slit_top, zc, top, true));
        let root = match (middle, at.joined) {
            (Some((i, c)), Some(h)) => {
                let (ij, cj) = wall_section(r, wall, inset, slit_top, zc, h, true);
                (i / c) / (ij / cj)
            }
            _ => 1.0,
        };
        let modulus = layers::printed_modulus(&printer.material);
        let mass = std::f64::consts::PI * d * d / 4.0 * cell.length * CELL_DENSITY / 1e6;
        // An outer wall, its foot freed by the slit, also twists about its shear centre as the
        // lip pushes it, the lip that far above it: a force P at each lipped stretch's end, `a`
        // from the beam's end, twists it P e a / (G J) and moves the lip P e² a / (G J) besides
        // the bending. [`layers::beam_stiffness`] is the two forces over the give, so the twist's
        // give for both is e² a / (2 G J). The wall is softer and bends less for the same reach,
        // and the twist shears it along its layers, G t θ / a at its thickest. A wall between
        // rows, pushed from both sides, does not twist.
        let (torsion, centre, thickest) = wall_torsion(r, wall, inset, slit_top, zc, top);
        let shear = modulus / 2.7;
        let lip = zc + d / 2.0 * at.lips.to_radians().sin();
        let eccentric = (lip - centre).max(0.0);
        let twist = |arm: f64| eccentric * eccentric * arm / (2.0 * shear * torsion);
        // An outer wall's stiffness at the lipped stretch's ends, `arm` from the beam's ends, and
        // the share of its give that bends it.
        let outer_k = |beam: f64, arm: f64| {
            let bend = layers::beam_stiffness(beam, arm, outer.0, modulus);
            let k = 1.0 / (1.0 / bend + twist(arm));
            (k, k / bend)
        };
        // The walls' gives ([`Turned::give`]), shared by their stiffnesses. Beside an empty row
        // the two walls share twice the reach; beside a full one the wall between them is backed,
        // past the room, by the neighbour's outer wall, and the cell's own outer wall gives the
        // most. A cell between two walls between rows (three rows or more) opens each by the
        // reach.
        let gives = |ko: f64, km: Option<f64>| match km {
            None => [reach, reach],
            Some(km) => {
                let free = 2.0 * reach * ko / (ko + km);
                let backed = if free <= room { free } else { (2.0 * reach * ko + ko * room) / (2.0 * ko + km) };
                [2.0 * reach - backed, if at.rows > 2 { free.max(reach) } else { free }]
            }
        };
        // The strain, the hold and the first span's gives with the lips over all of each span
        // but `share` of it at each end: the beam is the span less the webs at its ends, and the
        // cell bears first where the beam gives least, the lipped stretch's ends.
        let lipped = |share: f64| -> Option<(f64, f64, f64, [f64; 2])> {
            let (mut strain, mut retention, mut sheared, mut first) = (0.0_f64, f64::INFINITY, 0.0_f64, None);
            for (k, (&(a, b), &(c0, c1))) in spans.iter().zip(&cells).enumerate() {
                // The lipped stretch over the cell; a beam that reaches past it at an end has the
                // cell bearing nearer one end than the other: the nearer strains it more, the
                // farther gives it less stiffness.
                let (z0, z1) = (c0 + share * (c1 - c0), c1 - share * (c1 - c0));
                let (beam, near, far) = (b - a - 2.0 * end, (z0 - a - end).min(b - end - z1), (z0 - a - end).max(b - end - z1));
                if beam <= 0.0 || near <= 0.0 || z1 <= z0 {
                    return None;
                }
                let (ko, _) = outer_k(beam, far);
                let km = middle.map(|(i, _)| layers::beam_stiffness(beam, far, i, modulus));
                let give = gives(ko, km);
                first.get_or_insert(give);
                let (_, bends) = outer_k(beam, near);
                strain = strain.max(layers::beam_strain(beam, near, outer.1, give[0] * bends));
                if eccentric > 0.0 {
                    let angle = give[0] * (1.0 - bends) / eccentric;
                    sheared = sheared.max(shear * thickest * angle / near);
                }
                let mut stiff = ko;
                if let (Some((_, c)), Some(km)) = (middle, km) {
                    let factor = if k == 0 || k + 1 == spans.len() { root } else { 1.0 };
                    strain = strain.max(layers::beam_strain(beam, near, c, give[1]) * factor);
                    // The two walls beside an outer row's cell, in series: each pushes back alike.
                    stiff = 2.0 * stiff * km / (stiff + km);
                }
                retention = retention.min(layers::pull_out(d, rp, at.lips, stiff) / (mass * GRAVITY));
            }
            Some((strain, retention, sheared, first?))
        };
        // How much a share spares ([`lips_spare`]).
        let spare = |(strain, hold, sheared, _): (f64, f64, f64, [f64; 2])| lips_spare(&printer.material, strain, sheared, at.hold.then_some(hold));
        // The middle third of each span, or the share nearest it, from the middle tenth to the
        // middle two thirds, that spares a quarter; else a tenth; else that takes it exactly;
        // else the share that spares the most.
        let mut shares: Vec<f64> = (10..=54).map(|k| f64::from(k) / 120.0).collect();
        shares.sort_by(|x, y| (x - 1.0 / 3.0).abs().total_cmp(&(y - 1.0 / 3.0).abs()));
        let planned: Vec<(f64, f64)> = shares.iter().filter_map(|&s| lipped(s).map(|e| (s, spare(e)))).collect();
        let share = [SPARE, 1.1, 1.0]
            .iter()
            .find_map(|&want| planned.iter().find(|(_, got)| *got >= want - 1e-12).map(|(s, _)| *s))
            .or_else(|| planned.iter().max_by(|x, y| x.1.total_cmp(&y.1)).map(|(s, _)| *s))?;
        let (strain, retention, sheared, give) = lipped(share)?;
        let zones = cells.iter().map(|&(a, b)| (round(a + share * (b - a)), round(b - share * (b - a)))).collect();
        Some(Turned { reach, give, slit, inset, slit_top, step, spans, zones, end, outer: at.outer, tied, strain, retention, shear: sheared, holding_wall: None })
    }

    /// The slits' stretches along X: each span less `end` at each end.
    fn stretches(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        self.spans.iter().map(|&(a, b)| (round(a + self.end), round(b - self.end)))
    }

    /// The slits seen from above, where they open on the bed: either side of each row's cradle,
    /// from just inside its sides inward, and outside the outer walls when flanges stand there,
    /// along each cell's stretch.
    fn slits(&self, holder: &Holder) -> Vec<Piece> {
        let (out, inn) = (holder.r - self.inset, holder.r - self.inset - self.slit);
        let mut slits = Vec::new();
        for (x0, x1) in self.stretches() {
            for i in 0..holder.rows {
                let y = holder.row_y(i);
                slits.push(rect([x0, y + inn], [x1, y + out]));
                slits.push(rect([x0, y - out], [x1, y - inn]));
            }
            if self.outer {
                let side = holder.outside[1] / 2.0;
                slits.push(rect([x0, side], [x1, side + self.slit]));
                slits.push(rect([x0, -side - self.slit], [x1, -side]));
            }
        }
        slits
    }

    /// The height the slits are cut up to: 0.3 above where their outer face meets the cradle.
    fn slit_height(&self) -> f64 {
        self.slit_top + 0.3
    }

    /// The floor under the cell, inside the slits, would meet the steep cradle in a knife edge: it
    /// stops lower, in a flat step `step` wide beside each slit, cut from the height it returns
    /// (the step's) up to the slits' top, reaching 0.3 past where the step meets the cradle. Seen
    /// from above.
    fn steps(&self, holder: &Holder) -> (f64, Vec<Piece>) {
        let r = holder.r;
        let inn = r - self.inset - self.slit;
        let meets = inn - self.step;
        let ledge = holder.zc - (r * r - meets * meets).sqrt();
        let meets = meets - 0.3;
        let mut pieces = Vec::new();
        for (x0, x1) in self.stretches() {
            for i in 0..holder.rows {
                let y = holder.row_y(i);
                pieces.push(rect([x0, y + meets], [x1, y + inn]));
                pieces.push(rect([x0, y - inn], [x1, y - meets]));
            }
        }
        (ledge, pieces)
    }

    /// What is cut above the cells' axis to leave the cradles' sides straight outside the lipped
    /// stretches, seen from above.
    fn straight(&self, holder: &Holder) -> Vec<Piece> {
        let mut xs = vec![holder.face(End::A)];
        for &(a, b) in &self.zones {
            xs.push(a);
            xs.push(b);
        }
        xs.push(holder.face(End::B));
        (0..holder.rows)
            .flat_map(|i| {
                let y = holder.row_y(i);
                xs.chunks(2).map(move |p| rect([p[0], y - holder.r], [p[1], y + holder.r])).collect::<Vec<_>>()
            })
            .collect()
    }
}

/// A side wall's section across X, standing as a beam along X from the bed up to `height`: its
/// second moment about its upright middle line (mm⁴) and its farthest fibre from that line (mm).
/// An outer wall runs from its cradle's side, from the slit's outer face (`r` − `inset` from the
/// row's axis) up to `slit_top`, the cradle's arc to its equator at `zc`, then straight, out to
/// `r` + `wall`; a `middle` wall between two rows from one cradle's side to the other's, whose axes
/// lie 2 `r` + `wall` apart.
fn wall_section(r: f64, wall: f64, inset: f64, slit_top: f64, zc: f64, height: f64, middle: bool) -> (f64, f64) {
    let n = 400;
    let dz = height / n as f64;
    let side = |z: f64| -> (f64, f64) {
        let inner = if z < slit_top {
            r - inset
        } else if z < zc {
            (r * r - (z - zc).powi(2)).max(0.0).sqrt()
        } else {
            r
        };
        (inner, if middle { 2.0 * r + wall - inner } else { r + wall })
    };
    let at = |i: usize| side((i as f64 + 0.5) * dz);
    let (mut area, mut moment) = (0.0, 0.0);
    for i in 0..n {
        let (a, b) = at(i);
        area += (b - a) * dz;
        moment += (b - a) * (a + b) / 2.0 * dz;
    }
    let mid = moment / area;
    let inertia: f64 = (0..n).map(at).map(|(a, b)| ((b - mid).powi(3) - (a - mid).powi(3)) / 3.0 * dz).sum();
    let fibre = (0..n).map(at).map(|(a, b)| (b - mid).max(mid - a)).fold(0.0, f64::max);
    (inertia, fibre)
}

/// How much the lips' plan would have the walls spare, if a share of the lipped stretch does: a
/// quarter under what the material takes again and again and, with no cover, over the knock.
const SPARE: f64 = 1.25;

/// The thickest a side wall grows, mm, for its lips to fit ([`Turned::fits`]): the clamp's wall.
/// Past it the holder keeps the walls given and the reply names the walls that would fit.
const GROWN_WALL: f64 = 2.4;

/// How much turned lips spare: the least of what `material` takes again and again over their
/// `strain`, of what its layers hold twisted ([`layers::twist_holds`]) over the twist's `shear`,
/// MPa, and, when they hold the cells alone, of their `hold` over the knock.
fn lips_spare(material: &str, strain: f64, shear: f64, hold: Option<f64>) -> f64 {
    let flex = layers::snap_strain(material) / strain.max(1e-12);
    let twist = layers::twist_holds(material).map_or(f64::INFINITY, |h| h / shear.max(1e-12));
    let knock = hold.map_or(f64::INFINITY, |g| g / KNOCK);
    flex.min(twist).min(knock)
}

/// An outer wall's torsion constant, J = Σ t³ dz / 3 for its section standing from the bed to
/// `height` (thin across Y, tall along Z), the height of its shear centre, where each slice's
/// stiffness across, t³, balances, and its thickest: the section as [`wall_section`] draws it.
fn wall_torsion(r: f64, wall: f64, inset: f64, slit_top: f64, zc: f64, height: f64) -> (f64, f64, f64) {
    let n = 400;
    let dz = height / n as f64;
    let thick = |z: f64| {
        let inner = if z < slit_top {
            r - inset
        } else if z < zc {
            (r * r - (z - zc).powi(2)).max(0.0).sqrt()
        } else {
            r
        };
        r + wall - inner
    };
    let (mut j, mut moment, mut thickest) = (0.0, 0.0, 0.0_f64);
    for i in 0..n {
        let z = (i as f64 + 0.5) * dz;
        thickest = thickest.max(thick(z));
        let t3 = thick(z).powi(3) * dz;
        j += t3 / 3.0;
        moment += t3 * z;
    }
    (j, moment / (3.0 * j), thickest)
}

/// A strain as the reply gives it, in %: rounded up to a hundredth, so that it is shown above what
/// a material takes exactly when it is.
fn strain_pct(strain: f64) -> f64 {
    (strain * 10000.0 - 1e-9).ceil() / 100.0
}

/// The wires' holes, across: a 2 mm wire and 0.2.
const WIRE: f64 = 2.2;

/// The pocket's room round a cell, on the diameter: a sliding fit and the hole compensation.
fn pocket_room(printer: &Printer) -> f64 {
    printer.fit_sliding + printer.hole_comp
}

impl Holder {
    /// Works the holder out from its inputs and refuses what cannot be built, before any command.
    fn plan(p: &Params, s: &Settings, cell: Cell) -> Result<Holder, Failure> {
        let given = p.num("wall");
        let typed = Holder::planned(p, s, cell, given, given)?;
        // Side walls too thin for the lips to fit ([`Turned::fits`]) grow to the walls that do, up
        // to [`GROWN_WALL`]; the end walls, the holder's length and the base's grid holes stay
        // where the walls given lay them, the base as wide as the walls. Past it the walls stay.
        let Some(w) = typed.turned.as_ref().and_then(|t| t.holding_wall).filter(|&w| w <= GROWN_WALL + 1e-9) else { return Ok(typed) };
        let Ok(mut grown) = Holder::planned(p, s, cell, w, given) else { return Ok(typed) };
        let hold = grown.cover == Cover::None;
        if grown.turned.as_ref().is_none_or(|t| !t.fits(&s.printer, hold)) {
            return Ok(typed);
        }
        if let (Some(b), Some(b0)) = (grown.base.as_mut(), &typed.base) {
            b.holes = b0.holes.clone();
        }
        let m = s.printer.material.as_str();
        let why = match &typed.turned {
            Some(t) if t.strain > layers::snap_strain(m) + 1e-12 => format!("the lips would flex them past the {}% {m} takes again and again", round(layers::snap_strain(m) * 100.0)),
            Some(t) if layers::twist_holds(m).is_some_and(|h| t.shear > h + 1e-9) => format!("the lips would twist them past what {m} holds across its layers"),
            _ => format!("the lips would let the cells go under the {KNOCK} g of a hard landing or a tumble with no cover"),
        };
        grown.grown = Some((typed.wall, why));
        Ok(grown)
    }

    /// The holder with side walls `wall` thick, its end walls as walls `given` lay them.
    fn planned(p: &Params, s: &Settings, cell: Cell, wall: f64, given: f64) -> Result<Holder, Failure> {
        let printer = &s.printer;
        let (series, parallel) = (p.int("series"), p.int("parallel"));
        let inline = p.choice("layout") == "line";
        let (rows, in_line) = if inline { (parallel as usize, series) } else { ((series * parallel) as usize, 1) };
        let floor = p.num("floor");
        let r = (cell.diameter + pocket_room(printer)) / 2.0;
        let pitch = 2.0 * r + wall;
        let zc = floor + r;
        let w = match p.num("plate_width") {
            x if x > 0.0 => x,
            _ => cell.plate(),
        };
        let h = match p.num("plate_height") {
            x if x > 0.0 => x,
            _ => w,
        };
        let t = p.num("plate_thickness");
        if w < 3.0 {
            return Err(Failure::Input("plate_width", "must be 3 mm or more, or 0 to take it from the cell".into()));
        }
        if h < 3.0 {
            return Err(Failure::Input("plate_height", "must be 3 mm or more, or 0 to make it square".into()));
        }
        // The plates' slots: the metal and 0.1, and the hole compensation more. Each slot's back
        // lies the metal's thickness behind the face the cells bear on, the end wall's or a printed
        // spring's pusher's, so a plate the cell pushes home is flush with it ([`Holder::slot_at`]).
        let slot = t + 0.1 + printer.hole_comp;
        // The outer rows' slots keep two lines of side wall.
        if (w + 0.2) / 2.0 > r + wall - printer.min_wall() + 1e-9 {
            return Err(Failure::Input("plate_width", format!("is {} mm: its slot would break through the side walls, {} mm out from the cells' axis", mm(w), mm(round(r + wall)))));
        }
        // The plate's bottom stands on the slot's floor: three layers above the bed at least.
        if zc - h / 2.0 < 3.0 * printer.layer - 1e-9 {
            return Err(Failure::Input("plate_height", format!("is {} mm: centred on the cells' axis, {} mm up, it would reach through the floor", mm(h), mm(round(zc)))));
        }
        let lips = p.num("lips");
        if lips > printer.overhang + 1e-9 {
            return Err(Failure::Input("lips", format!("is {}°, steeper than the printer's overhang limit ({}°): the lips would need support", mm(lips), mm(round(printer.overhang)))));
        }
        let contact = match p.choice("contact") {
            "spring" => {
                let needed = f64::from(in_line) * cell.spread() + PRELOAD;
                let od = match p.num("spring_od") {
                    x if x > 0.0 => x,
                    _ => (0.48 * cell.diameter * 2.0).round() / 2.0,
                };
                let solid = match p.num("spring_solid") {
                    x if x > 0.0 => x,
                    _ => 2.0,
                };
                let free = match p.num("spring_free") {
                    x if x > 0.0 => x,
                    _ => solid + (1.5 * needed * 2.0).ceil().max(10.0) / 2.0,
                };
                if solid >= free {
                    return Err(Failure::Input("spring_solid", format!("is {} mm, no shorter than the spring's free length, {} mm", mm(solid), mm(free))));
                }
                if od + 0.4 > 2.0 * r {
                    return Err(Failure::Input("spring_od", format!("is {} mm: the spring would rub the cradle, {} mm across", mm(od), mm(round(2.0 * r)))));
                }
                Contact::Spring { od, free, solid }
            }
            "leaf" => Contact::Leaf { free: p.num("leaf_free"), travel: p.num("leaf_travel") },
            _ => Contact::Flexure { travel: p.num("flex_travel") },
        };
        if let Contact::Leaf { free, travel } = contact {
            if travel > free + 1e-9 {
                return Err(Failure::Input("leaf_travel", format!("is {} mm, more than the leaf stands out ({} mm)", mm(travel), mm(free))));
            }
        }
        if matches!(contact, Contact::Flexure { .. }) && cell.chemistry != Chemistry::Alkaline {
            return Err(Failure::Input("contact", format!("a printed spring suits alkaline and NiMH cells: {} cells vary too much and draw too much current for it. Choose a coil spring", cell.name)));
        }
        let needed = f64::from(in_line) * cell.spread() + PRELOAD;
        if matches!(contact, Contact::Flexure { .. }) && needed > cells::FLEXURE_TRAVEL.1 + 1e-9 {
            return Err(Failure::Input("contact", format!("a printed spring flexes {} mm at most, and these cells need {}: choose a coil spring", mm(cells::FLEXURE_TRAVEL.1), mm(round(needed)))));
        }
        let travel = cells::check(&cell, in_line, contact.travel()).map_err(|why| {
            let field = match contact {
                Contact::Flexure { .. } => "flex_travel",
                Contact::Spring { .. } => "spring_free",
                Contact::Leaf { .. } => "leaf_travel",
            };
            Failure::Input(field, format!("the {} {why}", contact.name()))
        })?;
        let flex = match contact {
            Contact::Flexure { travel: t_f } => {
                let beam = printer.min_wall();
                let link = printer.min_wall().max(1.2);
                let gap = (2.0 * t_f / 3.0).max(0.8);
                let pusher = slot + 1.6;
                Some(Flex { beam, link, gap, pusher, free: 3.0 * gap + 2.0 * beam + pusher, height: zc + h / 2.0 + 1.0 })
            }
            _ => None,
        };
        // A plate on a printed spring stands in a slot in its pusher, as wide as the cradle less the
        // gap round it, which keeps two lines of wall either side of the plate.
        if flex.is_some() && (w + 0.2) / 2.0 > r - printer.gap - printer.min_wall() + 1e-9 {
            return Err(Failure::Input(
                "plate_width",
                format!("is {} mm: its slot in the printed spring's pusher, {} mm wide, would leave it less than two printed lines ({} mm) of wall either side", mm(w), mm(round(2.0 * (r - printer.gap))), mm(round(printer.min_wall()))),
            ));
        }
        // How long the compliant contact is with the longest cells in: from its plate's face, or
        // for a flexure, its pusher's face, which its plate is flush with, from the end wall's.
        let stand = match (contact, flex) {
            (Contact::Spring { free, .. }, _) | (Contact::Leaf { free, .. }, _) => free,
            (_, Some(f)) => f.free,
            _ => 0.0,
        };
        // Between the plates' faces, flush with the end walls' (or the pushers'): the longest cells
        // and the contact pressed by them.
        let length = f64::from(in_line) * cell.length + stand - travel.pressed.1;
        let end = slot + given.max(1.6);
        let open_top = (zc + r * lips.to_radians().sin() + 1.2).max(zc + h / 2.0 + 1.0);
        let cover = cover_of(p);
        let half_width = rows as f64 * pitch / 2.0 - wall / 2.0;
        let outside = [length + 2.0 * end, 2.0 * half_width + 2.0 * wall];
        let (top, lid) = match cover {
            Cover::Lid => {
                let z = (zc + r).max(zc + h / 2.0 + 1.0) + 0.5;
                let lid = Lid::new(half_width, (-length / 2.0, outside[0] / 2.0), z, wall, printer).map_err(|why| Failure::Input("cover", why))?;
                (z + lid.thickness, Some(lid))
            }
            _ => (open_top, None),
        };
        // Neighbouring contacts at an end keep a wall between their slots.
        let groups = groups(series, parallel, inline);
        for end in [End::A, End::B] {
            let at: Vec<&Group> = groups.iter().filter(|g| g.end == end).collect();
            for pair in at.windows(2) {
                if pitch - (w + 0.2) < printer.min_wall() - 1e-9 && pair[0].rows.1 + 1 == pair[1].rows.0 {
                    return Err(Failure::Input("plate_width", format!("is {} mm: neighbouring contacts {} mm apart would touch", mm(w), mm(round(pitch)))));
                }
            }
        }
        let exit = match p.choice("wire_exit") {
            "side" => Exit::Side,
            "bottom" => Exit::Bottom,
            _ => Exit::End,
        };
        let grid_name = if p.choice("grid") == "toy" { "toy" } else { "omi" };
        let grid = Grid::of(p.choice("grid"), s.scale).map(|g| (g, g.drawn(printer.hole_comp)));
        let strap = p.num("strap_width");
        let straps = if cover == Cover::Strap { strap_count(outside[0], strap)? } else { 0 };
        let mut holder = Holder {
            cell,
            series,
            parallel,
            inline,
            rows,
            in_line,
            r,
            pitch,
            wall,
            grown: None,
            floor,
            zc,
            plate: [w, h, t],
            slot,
            contact,
            travel,
            length,
            lips,
            turned: None,
            notch: None,
            top,
            lid,
            flex,
            exit,
            cover,
            strap,
            straps,
            grid,
            grid_name,
            outside,
            base: None,
        };
        // What reaches in front of the end faces: the plates' slots, and a side wall's wire hole
        // beside a plate ([`Holder::exits`]).
        let room_in = if exit == Exit::Side { (slot - t).max(WIRE / 2.0 - t / 2.0) } else { slot - t };
        // A plate across several rows is notched under each middle wall, which stays joined to the
        // end wall up to the notch's top: the plate keeps a quarter of its height above it, 3 mm
        // at least.
        let spanned = groups.iter().any(|g| (g.rows.0..=g.rows.1).filter(|&i| !holder.flexure_at(i, g.end)).count() > 1);
        let depth = h - (h / 4.0).max(3.0).min(h);
        holder.notch = (spanned && depth > 0.0).then(|| Notch { width: round(pitch - w), depth: round(depth), height: round(zc - h / 2.0 + depth) });
        let joined = spanned.then(|| holder.notch.map_or(zc - h / 2.0, |n| n.height));
        // Where a row's − end is, its contact stands in front of the cells: their stretch starts
        // past it.
        let contact_room = length - f64::from(in_line) * cell.length;
        let room = |end: End| if (0..rows).all(|i| holder.plus_at(i, end)) { 0.0 } else { contact_room };
        let cavity = |end: End| match flex {
            Some(f) if (0..rows).any(|i| holder.flexure_at(i, end)) => f.free + printer.gap,
            _ => 0.0,
        };
        // A side wire hole in front of a printed spring's pusher, at a terminal of the first or the
        // last row ([`Holder::exits`]): its far edge from the end face.
        let hole = |end: End| match flex {
            Some(f) if exit == Exit::Side
                && groups.iter().any(|g| g.end == end && g.terminal.is_some() && holder.flexure_at(if g.rows.0 == 0 { 0 } else { rows - 1 }, end)) =>
            {
                f.free + printer.gap + WIRE + 1.5 * printer.min_wall()
            }
            _ => 0.0,
        };
        let at = TurnedAt {
            rows,
            r,
            zc,
            top,
            wall,
            lips,
            length,
            in_line,
            outer: straps > 0,
            slot_room: room_in,
            rooms: [room(End::A), room(End::B)],
            cavities: [cavity(End::A), cavity(End::B)],
            holes: [hole(End::A), hole(End::B)],
            joined,
            hold: cover == Cover::None,
        };
        holder.turned = Turned::plan(&cell, printer, &at);
        // A strap's slots keep their 1.2 mm from the outer walls past the slits that free the
        // walls from the flanges.
        let beside = holder.turned.as_ref().filter(|t| t.outer).map_or(0.0, |t| t.slit);
        holder.base = base_plate(holder.outside, holder.grid, straps, strap, beside);
        Ok(holder)
    }

    /// The rows' centres across (y).
    fn row_y(&self, i: usize) -> f64 {
        (i as f64 - (self.rows as f64 - 1.0) / 2.0) * self.pitch
    }

    /// The end faces' x: the interior runs between them.
    fn face(&self, end: End) -> f64 {
        match end {
            End::A => -self.length / 2.0,
            End::B => self.length / 2.0,
        }
    }

    /// Whether row `i`'s cells have their + end at `end`.
    fn plus_at(&self, i: usize, end: End) -> bool {
        let plus_at_b = self.inline || (i / self.parallel as usize).is_multiple_of(2);
        plus_at_b == (end == End::B)
    }

    /// Whether row `i`'s − end at `end` has a printed flexure.
    fn flexure_at(&self, i: usize, end: End) -> bool {
        self.flex.is_some() && !self.plus_at(i, end)
    }

    /// Where a plate's slot lies along X at a face the cells bear on, at `face`, going into it
    /// along `into` (−1 at −X, 1 at +X): its back the metal's thickness behind the face, so a plate
    /// the cell pushes home stands flush with it, and its room, 0.1 and the hole compensation, in
    /// front of it, where the cell is. The slot's sides hold the plate's edges through all its
    /// thickness.
    fn slot_at(&self, face: f64, into: f64) -> (f64, f64) {
        let t = self.plate[2];
        (face - into * (self.slot - t), face + into * t)
    }

    fn build(&self, host: &mut dyn Host, printer: &Printer) -> Result<Value, Failure> {
        let n = self.series * self.parallel;
        let what = if self.parallel > 1 { format!("{}S{}P {}", self.series, self.parallel, self.cell.tag()) } else { format!("{}x{}", n, self.cell.tag()) };
        let stem = format!("Battery holder {what}");
        let lid_stem = format!("Battery lid {what}");
        let mut stems = vec![stem.clone()];
        if self.lid.is_some() {
            stems.push(lid_stem.clone());
        }
        let face = face_point(&self.bed(printer), self.base.as_ref().map_or(self.outside[0] / 2.0, |b| b.half[0])).ok_or_else(|| Failure::Input("wall", "leaves the holder's base no flat face to print on".into()))?;
        let (mut run, preview) = super::start(host, &stems)?;
        run.progress(0.1, "holder");
        let (holder, name) = run.part(&stem)?;
        self.draw(&mut run, &name, printer, preview, face)?;
        run.layers(self.grain(printer));
        let body = run.body();
        let mut lid_index = None;
        if let Some(lid) = &self.lid {
            run.progress(0.8, "lid");
            lid_index = Some(lid.build(&mut run, &lid_stem, printer, preview)?);
        }
        // The lid slides on the holder, so it goes wherever the holder is moved.
        if let Some(i) = lid_index {
            run.slides_on(i, Some(holder), None);
        }
        let mut out = self.describe(printer);
        out["body"] = json!(body);
        run.finish(&mut out)?;
        if lid_index.is_some() {
            out["motion_note"] = json!("the lid slides along X on a slider joint: drive it to open the holder");
        }
        Ok(out)
    }

    /// The printed springs: at each − end with one, a cavity through the floor and the flexure in
    /// it, seen from above.
    fn springs(&self, printer: &Printer) -> (Vec<Piece>, Vec<Piece>) {
        let (mut cavities, mut springs) = (Vec::new(), Vec::new());
        let Some(f) = self.flex else { return (cavities, springs) };
        for i in 0..self.rows {
            for end in [End::A, End::B] {
                if !self.flexure_at(i, end) {
                    continue;
                }
                let y = self.row_y(i);
                let cavity = rect([self.face(End::A), y - self.r], [self.face(End::A) + f.free + printer.gap, y + self.r]);
                let spring = polygon(&flexure(&f, self.r - printer.gap, self.face(End::A), y));
                match end {
                    End::A => {
                        cavities.push(cavity);
                        springs.push(spring);
                    }
                    End::B => {
                        cavities.extend(crate::shapes::mirror_x(&[cavity], 0.0));
                        springs.extend(crate::shapes::mirror_x(&[spring], 0.0));
                    }
                }
            }
        }
        (cavities, springs)
    }

    /// The slots the end contacts' wires leave by down through the floor, when they do.
    fn floor_exits(&self) -> Vec<Piece> {
        if self.exit != Exit::Bottom {
            return Vec::new();
        }
        let terminals = groups(self.series, self.parallel, self.inline).into_iter().filter(|g| g.terminal.is_some() && !self.flexure_at(g.rows.0, g.end));
        terminals
            .map(|g| {
                let into = if g.end == End::A { -1.0 } else { 1.0 };
                // Under the plate, flush with the end wall's face ([`Holder::slot_at`]).
                centred([self.face(g.end) + into * self.plate[2] / 2.0, self.row_y(g.rows.0)], [self.slot + 0.4, 3.2])
            })
            .collect()
    }

    /// The flat face the holder prints on: its base plate's, or its body's, less the chamfer round
    /// it and what is cut through the floor (the plate's holes and slots, the printed springs'
    /// cavities, the wires' slots).
    fn bed(&self, printer: &Printer) -> crate::outline::Outline {
        let mut through = self.springs(printer).0;
        through.extend(self.floor_exits());
        if let Some(t) = &self.turned {
            through.extend(t.slits(self));
        }
        match &self.base {
            Some(base) => base.bed(printer, &through),
            None => bed_face([self.outside[0] / 2.0, self.outside[1] / 2.0], self.wall.min(2.0), printer, &through),
        }
    }

    /// Draws the holder in the part being built, its print face marked at `face`.
    fn draw(&self, run: &mut Run, name: &str, printer: &Printer, preview: bool, face: [f64; 3]) -> Result<(), Failure> {
        let [ox, oy] = self.outside;
        let corner = self.wall.min(2.0);
        extrude(run, name, "body", Plane::Across(0.0), &rounded([-ox / 2.0, -oy / 2.0], [ox / 2.0, oy / 2.0], corner), 0.0, self.top, Op::New)?;
        if let Some(base) = &self.base {
            extrude(run, name, "base", Plane::Across(0.0), &base.outline(), 0.0, base_thickness(self.top), Op::Join)?;
        }
        // The cradles, all along the interior.
        let cradles: Vec<Piece> = (0..self.rows).flat_map(|i| cradle([self.row_y(i), self.zc], self.r, self.lips, self.top + 1.0)).collect();
        extrude(run, name, "cradles", yz(), &cradles, self.face(End::A), self.length, Op::Cut)?;
        // The lips turned: the slits that free the side walls from the floor, and the cradles'
        // sides cut straight outside the lipped stretches. Before the printed springs, which stand
        // where both reach.
        if let Some(t) = &self.turned {
            extrude(run, name, "lip slits", Plane::Across(-0.5), &t.slits(self), 0.0, t.slit_height() + 0.5, Op::Cut)?;
            let (ledge, steps) = t.steps(self);
            extrude(run, name, "lip slit steps", Plane::Across(ledge), &steps, 0.0, t.slit_height() - ledge, Op::Cut)?;
            extrude(run, name, "straight sides", Plane::Across(self.zc), &t.straight(self), 0.0, self.top + 1.0 - self.zc, Op::Cut)?;
        }
        // The printed springs: a cavity through the floor at each − end, and the flexure in it.
        if let Some(f) = self.flex {
            let (cavities, springs) = self.springs(printer);
            extrude(run, name, "spring cavities", Plane::Across(-0.5), &cavities, 0.0, self.top + 1.5, Op::Cut)?;
            extrude(run, name, "printed springs", Plane::Across(0.0), &springs, 0.0, f.height.min(self.top), Op::Join)?;
        }
        // The contact plates' slots, from the plates' foot up through the top.
        let foot = self.zc - self.plate[1] / 2.0;
        let (slots, over) = self.slots();
        extrude(run, name, "contact slots", Plane::Across(foot), &slots, 0.0, self.top + 1.0 - foot, Op::Cut)?;
        if let Some(n) = self.notch {
            extrude(run, name, "contact slots over the middle walls", Plane::Across(n.height), &over, 0.0, self.top + 1.0 - n.height, Op::Cut)?;
        }
        self.exits(run, name, printer)?;
        if let Some(lid) = &self.lid {
            lid.cut(run, name, self.top)?;
        }
        let half_y = self.base.as_ref().map_or(oy / 2.0, |b| b.half[1]);
        finish_part(run, name, &[[0.0, -half_y, 0.0]], face, printer, preview)
    }

    /// The slots of every contact plate seen from above ([`Holder::slot_at`]): in the end walls,
    /// and in the flexures' pushers. A contact across several rows has one slot across them, from
    /// the plate's foot through the top in front of each row, and over the middle walls between
    /// them from its notch's top ([`Notch`]): the second list, cut from there.
    fn slots(&self) -> (Vec<Piece>, Vec<Piece>) {
        let half = (self.plate[0] + 0.2) / 2.0;
        let (mut out, mut over) = (Vec::new(), Vec::new());
        for g in groups(self.series, self.parallel, self.inline) {
            let face = self.face(g.end);
            let into = if g.end == End::A { -1.0 } else { 1.0 };
            // The rows the plate reaches in the wall: all of them but the flexures'.
            let fixed: Vec<usize> = (g.rows.0..=g.rows.1).filter(|&i| !self.flexure_at(i, g.end)).collect();
            if let (Some(&first), Some(&last)) = (fixed.first(), fixed.last()) {
                let (front, back) = self.slot_at(face, into);
                let across = rect([front, self.row_y(first) - half], [back, self.row_y(last) + half]);
                match self.notch {
                    Some(_) if last > first => {
                        out.extend((first..=last).map(|i| rect([front, self.row_y(i) - half], [back, self.row_y(i) + half])));
                        over.push(across);
                    }
                    _ => out.push(across),
                }
            }
            for i in (g.rows.0..=g.rows.1).filter(|&i| self.flexure_at(i, g.end)) {
                let f = self.flex.unwrap();
                // As wide as the plate's slot in the wall: plan() made sure the pusher holds it.
                let (front, back) = self.slot_at(face - into * f.free, into);
                out.push(rect([front, self.row_y(i) - half], [back, self.row_y(i) + half]));
            }
        }
        (out, over)
    }

    /// The holes the pack's wires leave by, at its two end contacts.
    fn exits(&self, run: &mut Run, name: &str, printer: &Printer) -> Result<(), Failure> {
        let rw: f64 = WIRE / 2.0;
        let z = self.zc - self.plate[1] / 2.0 + rw.max(1.5) + 0.3;
        // In front of a printed spring, through a side wall that a slit frees: over the slit.
        let over_slit = self.turned.as_ref().map_or(z, |t| z.max(t.slit_top + 0.3 + 1.5 * printer.min_wall() + rw));
        let ox = self.outside[0] / 2.0;
        let terminals: Vec<Group> = groups(self.series, self.parallel, self.inline).into_iter().filter(|g| g.terminal.is_some()).collect();
        match self.exit {
            Exit::End => {
                for end in [End::A, End::B] {
                    let holes: Vec<Piece> = terminals.iter().filter(|g| g.end == end).flat_map(|g| teardrop([self.row_y(g.rows.0), z], rw, 0.0)).collect();
                    if holes.is_empty() {
                        continue;
                    }
                    // From outside to the back of the plate's slot, the metal's thickness behind the
                    // end wall's face.
                    let (face, t) = (self.face(end), self.plate[2]);
                    let (from, to) = match end {
                        End::A => (-ox - 0.5, face - t + 0.05),
                        End::B => (face + t - 0.05, ox + 0.5),
                    };
                    // A flexure's end wall has no slot: the hole reaches its cavity.
                    let (from, to) = match end {
                        End::A if terminals.iter().any(|g| g.end == end && self.flexure_at(g.rows.0, end)) => (from, face + 0.05),
                        End::B if terminals.iter().any(|g| g.end == end && self.flexure_at(g.rows.0, end)) => (face - 0.05, to),
                        _ => (from, to),
                    };
                    extrude(run, name, &format!("wire exit {}", end.name()), yz(), &holes, from, to - from, Op::Cut)?;
                }
            }
            Exit::Side => {
                let oy = self.outside[1] / 2.0;
                for g in &terminals {
                    let low = g.rows.0 == 0;
                    let row = if low { 0 } else { self.rows - 1 };
                    let face = self.face(g.end);
                    let into = if g.end == End::A { -1.0 } else { 1.0 };
                    // Beside the plate: in the end wall, short of the slits, or in front of a
                    // printed spring's pusher, past its cavity by 1.5 × two printed lines so the
                    // hole leaves the spring whole and a wall between them (#84: tangent to the
                    // cavity, it left 0.03 mm), and over the slit there.
                    let (x, hz) = match self.flex {
                        Some(f) if self.flexure_at(row, g.end) => (face - into * (f.free + printer.gap + rw + 1.5 * printer.min_wall()), over_slit),
                        _ => (face + into * self.plate[2] / 2.0, z),
                    };
                    let hole = teardrop([x, hz], rw, 0.0);
                    let y = self.row_y(row);
                    let (plane, depth) = if low { (xz(y), y + oy + 0.5) } else { (xz(oy + 0.5), oy + 0.5 - y) };
                    extrude(run, name, &format!("wire exit {} row {}", g.end.name(), row + 1), plane, &hole, 0.0, depth, Op::Cut)?;
                }
            }
            Exit::Bottom => {
                let foot = self.zc - self.plate[1] / 2.0;
                extrude(run, name, "wire exits", Plane::Across(-0.5), &self.floor_exits(), 0.0, foot + 0.55, Op::Cut)?;
            }
        }
        Ok(())
    }

    /// The cells' mass, in g ([`CELL_DENSITY`]).
    fn cells_mass(&self) -> f64 {
        let d = self.cell.diameter;
        f64::from(self.series * self.parallel) * std::f64::consts::PI * d * d / 4.0 * self.cell.length * CELL_DENSITY / 1000.0
    }

    /// The stress across the layers at the foot of an end wall behind a contact, a spring of
    /// [`SPRING_FORCE`] pushing the plate's middle: the wall behind its slot a strip as wide as the
    /// plate, standing from the slot's foot.
    fn end_wall_stress(&self) -> f64 {
        let [w, h, t] = self.plate;
        let behind = self.slot + self.grown.as_ref().map_or(self.wall, |g| g.0).max(1.6) - t;
        layers::wall_stress(SPRING_FORCE / w, h / 2.0, behind)
    }

    /// Whether the turned lips flex the walls no more than the material takes again and again.
    fn lips_flex_within(&self, printer: &Printer) -> bool {
        self.turned.as_ref().is_none_or(|t| t.strain <= layers::snap_strain(&printer.material) + 1e-12)
    }

    /// Whether the outer walls' twist shears them along their layers no more than they hold.
    fn lips_twist_within(&self, printer: &Printer) -> bool {
        self.turned.as_ref().is_none_or(|t| layers::twist_holds(&printer.material).is_none_or(|h| t.shear <= h + 1e-9))
    }

    /// Whether the lips, with no cover, hold the cells against the knock.
    fn lips_hold(&self) -> bool {
        self.cover != Cover::None || self.turned.as_ref().is_none_or(|t| t.retention >= KNOCK)
    }

    /// The floor under each cell between the slits, pressed by its cell at the knock, bent along
    /// its layers: a channel, from the bed up to the cradle's floor, and its flat steps beside the
    /// slits. Held at both ends by the webs, simply supported; beside a printed spring, whose cavity
    /// takes the floor away at the end wall, a tongue held at its far end only.
    fn floor_strip(&self, printer: &Printer) -> Option<grain::Load> {
        let t = self.turned.as_ref()?;
        let m = printer.material.as_str();
        let along = grain::along(m)?;
        let (r, zc) = (self.r, self.zc);
        let inn = r - t.inset - t.slit;
        let meets = inn - t.step;
        let ledge = zc - (r * r - meets * meets).sqrt();
        let height = |y: f64| if y.abs() < meets { zc - (r * r - y * y).max(0.0).sqrt() } else { ledge };
        // The channel's second moment about its level middle line, and its farthest fibre.
        let n = 400;
        let dy = 2.0 * inn / f64::from(n);
        let at = |i: u32| height(-inn + (f64::from(i) + 0.5) * dy);
        let area: f64 = (0..n).map(|i| at(i) * dy).sum();
        let mid = (0..n).map(|i| at(i) * at(i) / 2.0 * dy).sum::<f64>() / area;
        let inertia: f64 = (0..n).map(|i| ((at(i) - mid).powi(3) + mid.powi(3)) / 3.0 * dy).sum();
        let fibre = (0..n).map(|i| at(i) - mid).fold(mid, f64::max);
        let d = self.cell.diameter;
        let per_mm = std::f64::consts::PI * d * d / 4.0 * CELL_DENSITY / 1e6 * GRAVITY * KNOCK;
        // A tongue beside a printed spring's cavity, from the cavity to the web at its far end.
        let cavity = self.flex.map_or(0.0, |f| f.free + printer.gap);
        let tongue = (self.flex.is_some() && !t.tied).then(|| {
            let first = t.stretches().next().map_or(0.0, |(_, b)| b);
            first - (self.face(End::A) + cavity)
        });
        let span = t.stretches().map(|(a, b)| b - a).fold(0.0, f64::max);
        let (moment, how) = match tongue {
            Some(l) if per_mm * l * l / 2.0 > per_mm * span * span / 8.0 => (per_mm * l * l / 2.0, format!("a tongue {} mm from its web to the printed spring's cavity", mm(round(l)))),
            _ => (per_mm * span * span / 8.0, format!("{} mm between the webs", mm(round(span)))),
        };
        let sigma = moment * fibre / inertia;
        let load = grain::bend("the floor under each cell between the slits, pressed by the cell", grain::X);
        let s = (sigma * 10.0).ceil() / 10.0;
        let how = format!("{s} MPa along its layers under its cell at {KNOCK} g, {how}");
        Some(if sigma <= along { load.sized(format!("{how}, under the {along} {m} holds along them")) } else { load.short(format!("{how}, more than the {along} {m} holds along them")) })
    }

    /// The holder's loads against its layers, as it prints, on its base.
    fn grain(&self, printer: &Printer) -> Grain {
        let m = printer.material.as_str();
        let mut g = layers::grain(printer, "on its base, open side up");
        if let Some(t) = &self.turned {
            let snap = grain::snap("the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", grain::X);
            let flexed = format!("{}% along its layers at the beams' roots, on the span the slits free", strain_pct(t.strain));
            let takes = format!("{}% {m} takes again and again", round(layers::snap_strain(m) * 100.0));
            let held = format!("the lips hold the cells to {} g", (t.retention * 10.0).floor() / 10.0);
            g = g.load(if !self.lips_flex_within(printer) {
                snap.short(format!("{flexed}, more than the {takes}"))
            } else if !self.lips_hold() {
                snap.short(format!("{held}, under the {KNOCK} g knock, with no cover"))
            } else if self.cover == Cover::None {
                snap.sized(format!("{flexed}, under the {takes}; {held}, over the {KNOCK} g knock"))
            } else {
                snap.sized(format!("{flexed}, under the {takes}"))
            });
            let twist = grain::twist("the side walls, twisted as their lips flex", grain::X);
            g = g.load(if t.shear > 0.0 { layers::sized_twist(twist, m, t.shear, "where the lipped stretch's end is nearest a web") } else { twist });
            if let Some(strip) = self.floor_strip(printer) {
                g = g.load(strip);
            }
        }
        let end = grain::bend("the end walls behind the contacts, pushed out by the cells' spring", grain::Z);
        g = g.load(layers::sized(end, m, self.end_wall_stress(), &format!("at the contact slots' foot under {SPRING_FORCE} N")));
        g = g.load(grain::press("the contact plates, pushed back into their slots by the cells", grain::X));
        if self.flex.is_some() {
            g = g.load(grain::snap("the printed springs' beams, flexed across the holder", grain::Y));
        }
        if let Some(lid) = &self.lid {
            g = g.load(lid.neck(self.wall, self.cells_mass(), m));
        }
        if self.cover == Cover::Strap {
            g = g.load(grain::bend("the strap slots' outer bars, pulled by the straps", grain::X));
        }
        if self.grid.is_some() {
            g = g.load(grain::press("the flanges, held on the grid by its pins", grain::Z));
        }
        g.load(grain::press("the wires, bearing on their exits' edges", grain::X))
    }

    fn describe(&self, printer: &Printer) -> Value {
        let [w, h, t] = self.plate;
        let groups = groups(self.series, self.parallel, self.inline);
        let mut plates = Vec::new();
        let mut hardware: Vec<String> = Vec::new();
        for g in &groups {
            let width = w + (g.rows.1 - g.rows.0) as f64 * self.pitch;
            let flexures = (g.rows.0..=g.rows.1).filter(|&i| self.flexure_at(i, g.end)).count();
            let role = match g.terminal {
                Some(true) => "pack +",
                Some(false) => "pack −",
                None => "bridge",
            };
            let fixed = g.rows.1 - g.rows.0 + 1 - flexures;
            // A plate across several rows, notched under the middle walls between them.
            let notch = self.notch.filter(|_| fixed > 1);
            let notched = notch.map_or(String::new(), |n| format!(", notched {} wide × {} deep from its bottom edge under each of the {} walls between its rows", mm(n.width), mm(n.depth), fixed - 1));
            if flexures > 0 {
                if fixed > 0 {
                    hardware.push(format!("1 × contact plate {} × {} × {}{notched} ({} at {}, wired to the plates on the printed springs beside it)", mm(round(w + (fixed - 1) as f64 * self.pitch)), mm(h), mm(t), role, g.end.name()));
                }
                hardware.push(format!("{flexures} × contact plate {} × {} × {} on a printed spring ({role} at {})", mm(w), mm(h), mm(t), g.end.name()));
            } else {
                hardware.push(format!("1 × contact plate {} × {} × {}{notched} ({role} at {})", mm(round(width)), mm(h), mm(t), g.end.name()));
            }
            let mut plate = json!({"end": g.end.name(), "rows": [g.rows.0, g.rows.1], "role": role, "width_mm": round(width), "height_mm": h, "thickness_mm": t});
            if let Some(n) = notch {
                plate["notches"] = json!({"count": fixed - 1, "width_mm": n.width, "depth_mm": n.depth});
            }
            plates.push(plate);
        }
        let minus_ends = self.rows;
        match self.contact {
            Contact::Spring { od, free, solid } => hardware.push(format!("{minus_ends} × coil spring Ø{} × {} free, {} solid, on its plate", mm(od), mm(free), mm(solid))),
            Contact::Leaf { free, travel } => hardware.push(format!("{minus_ends} × leaf contact standing {} out, {} of travel", mm(free), mm(travel))),
            Contact::Flexure { .. } => {}
        }
        hardware.push("2 × wire to the pack's + and − contacts".into());
        if self.cover == Cover::Strap {
            hardware.push(format!("{} × hook-and-loop strap {} mm wide round the holder and its cells", self.straps, mm(self.strap)));
        }
        let tr = &self.travel;
        let mut out = json!({
            "cell": self.cell.name,
            "cells": self.series * self.parallel,
            "series": self.series,
            "parallel": self.parallel,
            "layout": if self.inline { "end to end" } else { "side by side" },
            "volts": round(f64::from(self.series) * self.cell.volts),
            "contact": self.contact.name(),
            "spring_check": {
                "cells_in_line": self.in_line,
                "spread_mm": round(tr.spread),
                "preload_mm": PRELOAD,
                "needed_mm": round(tr.needed),
                "travel_mm": round(tr.travel),
                "slack_mm": round(tr.slack),
                "pressed_mm": [round(tr.pressed.0), round(tr.pressed.1)],
            },
            "plates": plates,
            "pocket": {"diameter_mm": round(2.0 * self.r), "length_mm": round(self.length), "axis_height_mm": round(self.zc), "slot_mm": round(self.slot)},
            "size_mm": [round(self.outside[0]), round(self.outside[1]), round(self.top)],
            "hardware": hardware,
            "cover": match self.cover {
                Cover::None => "snap lips",
                Cover::Lid => "slide lid",
                Cover::Strap => "strap",
            },
            "print": {"face": "the base, open side up", "material": printer.material, "walls_mm": self.wall, "floor_mm": self.floor},
        });
        if let Some(f) = self.flex {
            out["flexure"] = json!({"beams": 2, "beam_mm": round(f.beam), "gap_mm": round(f.gap), "stands_mm": round(f.free)});
        }
        let mut warnings = Vec::new();
        if let Some(tl) = &self.turned {
            let limit = layers::snap_strain(&printer.material);
            out["lips"] = json!({
                "reach_mm": round(tl.reach),
                "walls_give_mm": if self.rows > 1 { json!([round(tl.give[0]), round(tl.give[1])]) } else { json!(round(tl.give[0])) },
                "slits_mm": round(tl.slit),
                "slit_stretches_mm": tl.stretches().map(|(a, b)| [a, b]).collect::<Vec<_>>(),
                "lipped_mm": tl.zones.iter().map(|&(a, b)| round(b - a)).collect::<Vec<_>>(),
                "strain_pct": strain_pct(tl.strain),
                "material_takes_pct": round(limit * 100.0),
                "hold_cells_to_g": (tl.retention * 10.0).floor() / 10.0,
                "twist_shear_mpa": (tl.shear * 10.0).ceil() / 10.0,
            });
            // The walls that would fit, given; the holder grows them only up to GROWN_WALL.
            let walls = tl.holding_wall.map_or(String::new(), |w| format!("walls of {} mm, or ", mm(w)));
            if !self.lips_flex_within(printer) {
                warnings.push(format!(
                    "the lips flex the side walls {}% along the layers at each cell change, more than {} takes again and again ({}%): {walls}fewer degrees of lip and a lid or a strap to hold the cells",
                    strain_pct(tl.strain),
                    printer.material,
                    round(limit * 100.0)
                ));
            }
            if !self.lips_twist_within(printer) {
                warnings.push(format!(
                    "the lips twist the side walls {} MPa of shear across their layers at each cell change, more than the {} {} holds twisted across them: {walls}fewer degrees of lip and a lid or a strap to hold the cells",
                    (tl.shear * 10.0).ceil() / 10.0,
                    layers::twist_holds(&printer.material).map_or(0.0, |h| (h * 10.0).floor() / 10.0),
                    printer.material
                ));
            }
            if !self.lips_hold() {
                warnings.push(format!(
                    "the lips let the cells go at {} g (friction 0.2 counted), under the {KNOCK} g of a hard landing or a tumble: {walls}a lid or a strap",
                    (tl.retention * 10.0).floor() / 10.0,
                ));
            }
        }
        if !warnings.is_empty() {
            out["warnings"] = json!(warnings);
        }
        if let Some((g, hole)) = &self.grid {
            out["grid"] = g.describe(self.grid_name, hole - g.hole);
        }
        if let Some(base) = &self.base {
            out["base"] = base.describe();
        }
        // A plate stands flush with the face its cell bears on, within the cell's end: a lip in
        // front of it would take the cell's end instead.
        let mut notes = vec!["a drop of glue on each plate's back keeps it in its slot with the cells out: it stands flush with the face its cell bears on, where no lip can hold it".to_string()];
        if self.cell.chemistry == Chemistry::LithiumIon {
            notes.push("spring holders suit about 2 to 3 A a cell: above that the springs heat up and soften, so weld the cells into a pack with a BMS".to_string());
        }
        if matches!(self.contact, Contact::Flexure { .. }) {
            notes.push("glue or solder each pushed plate's wire with slack, so the printed spring stays free to move".into());
        }
        if let Some((typed, why)) = &self.grown {
            notes.push(format!(
                "the side walls are {} mm, not the {} mm asked: thinner, {why}; the end walls, the length and the base's holes stay where {} mm walls lay them",
                mm(self.wall),
                mm(*typed),
                mm(*typed)
            ));
        }
        note(&mut out, "notes", notes);
        out
    }
}

/// The printed flexure at the −X end face `face` of a row about `y`, `half` wide each side: from the
/// end wall, a link on the +y side, a beam across, a link on the −y side, a beam across, a link in
/// the middle and the pusher, whose face stands `f.free` from the wall. One outline, the links
/// reaching 0.5 into the wall.
fn flexure(f: &Flex, half: f64, face: f64, y: f64) -> Vec<P> {
    let (a, e, t, g, p) = (half, f.link, f.beam, f.gap, f.pusher);
    let pts = [
        [-0.5, a],
        [g + t, a],
        [g + t, -a + e],
        [2.0 * g + t, -a + e],
        [2.0 * g + t, a],
        [2.0 * g + 2.0 * t, a],
        [2.0 * g + 2.0 * t, e / 2.0],
        [3.0 * g + 2.0 * t, e / 2.0],
        [3.0 * g + 2.0 * t, a],
        [3.0 * g + 2.0 * t + p, a],
        [3.0 * g + 2.0 * t + p, -a],
        [3.0 * g + 2.0 * t, -a],
        [3.0 * g + 2.0 * t, -e / 2.0],
        [2.0 * g + 2.0 * t, -e / 2.0],
        [2.0 * g + 2.0 * t, -a],
        [g, -a],
        [g, a - e],
        [-0.5, a - e],
    ];
    pts.iter().map(|q| [round(face + q[0]), round(y + q[1])]).collect()
}

/// The contacts of `series` × `parallel` cells. Side by side, the parallel groups alternate, the
/// first group's + end at +X: a bridge joins each pair at +X, the next pair at −X, and the pack's
/// ends are the first group's − end and the last group's free end. End to end, the rows lie alike:
/// one contact across them at each end.
fn groups(series: u32, parallel: u32, inline: bool) -> Vec<Group> {
    let p = parallel as usize;
    if inline {
        return vec![Group { end: End::A, rows: (0, p - 1), terminal: Some(false) }, Group { end: End::B, rows: (0, p - 1), terminal: Some(true) }];
    }
    let s = series as usize;
    let span = |first: usize, groups: usize| (first * p, (first + groups) * p - 1);
    let mut out = vec![Group { end: End::A, rows: span(0, 1), terminal: Some(false) }];
    let mut k = 1;
    while k < s {
        if k + 1 < s {
            out.push(Group { end: End::A, rows: span(k, 2), terminal: None });
        } else {
            out.push(Group { end: End::A, rows: span(k, 1), terminal: Some(true) });
        }
        k += 2;
    }
    let mut k = 0;
    while k < s {
        if k + 1 < s {
            out.push(Group { end: End::B, rows: span(k, 2), terminal: None });
        } else {
            out.push(Group { end: End::B, rows: span(k, 1), terminal: Some(true) });
        }
        k += 2;
    }
    out
}

/// The base plate's thickness: 3 mm, or the holder's height when that is less. // proposal
fn base_thickness(top: f64) -> f64 {
    3.0_f64.min(top)
}

/// How many straps go round a body `length` long, `width` wide each: two along one longer than
/// 90 mm, one along a shorter one, and no more than fit with 4 mm beside each, as a tray's do, so
/// their slots stay within the body's length and apart. Refused when not one fits.
fn strap_count(length: f64, width: f64) -> Result<u32, Failure> {
    let fit = (length / (width + 4.0)).floor() as u32;
    if fit == 0 {
        return Err(Failure::Input("strap_width", format!("is {} mm: no strap that wide fits along the holder, {} mm long, with 4 mm beside it", mm(width), mm(round(length)))));
    }
    Ok(if length > 90.0 { 2 } else { 1 }.min(fit))
}

/// The base plate under a body `outside` long and wide: flanges at its ends with the grid's holes,
/// and at its sides with slots for `straps` straps ([`strap_count`]). None when it has neither.
/// The straps' slots keep 1.2 mm from the body, `beside` more.
fn base_plate(outside: [f64; 2], grid: Option<(Grid, f64)>, straps: u32, strap_width: f64, beside: f64) -> Option<Base> {
    if grid.is_none() && straps == 0 {
        return None;
    }
    let mut base = Base { half: [outside[0] / 2.0, outside[1] / 2.0], corner: 3.0, ..Base::default() };
    if let Some((g, hole)) = grid {
        let (holes, reach) = end_flanges(&g, outside, hole);
        base.holes = holes;
        base.hole = hole;
        base.half[0] = reach;
    }
    if straps > 0 {
        let (slots, reach) = strap_slots(&strap_places(outside[0], straps), outside[1] / 2.0 + beside, strap_width);
        base.slots = slots;
        base.half[1] = reach;
    }
    Some(base)
}

/// The room a 9V's snap clip takes at its terminals' end. // proposal: a clip stands about 8.5 out
const CLIP: f64 = 10.0;

/// A 9V block's mass, g: an alkaline one's (Duracell's 45.6), a lithium one's 34.
const NINE_VOLT: f64 = 46.0;

/// The force a coin holder's strip presses its stack with, N: a bound, as [`SPRING_FORCE`] is.
const STRIP_FORCE: f64 = SPRING_FORCE;

/// A holder of 9V blocks: a pocket each, side by side, lying on their wide face with their snaps
/// at +X, room for the snap clip, and a slot in the end wall for its wires.
fn nine_volt(host: &mut dyn Host, p: &Params, s: &Settings, cell: Cell) -> Result<Value, Failure> {
    let printer = &s.printer;
    let (series, parallel) = (p.int("series"), p.int("parallel"));
    let rows = (series * parallel) as usize;
    let (wall, floor) = (p.num("wall"), p.num("floor"));
    let room = pocket_room(printer);
    let (pl, pw, pd) = (cell.length + room + CLIP, cell.diameter + room, cell.depth + room);
    let pitch = pw + wall;
    let cover = cover_of(p);
    let half_width = rows as f64 * pitch / 2.0 - wall / 2.0;
    let outside = [pl + 2.0 * wall, 2.0 * half_width + 2.0 * wall];
    let (top, lid) = match cover {
        Cover::Lid => {
            let z = floor + pd + 0.5;
            let lid = Lid::new(half_width, (-pl / 2.0, outside[0] / 2.0), z, wall, printer).map_err(|why| Failure::Input("cover", why))?;
            (z + lid.thickness, Some(lid))
        }
        // Two thirds of the block stands in the pocket, the rest to take it out by.
        _ => (floor + 0.65 * pd, None),
    };
    let grid = Grid::of(p.choice("grid"), s.scale).map(|g| (g, g.drawn(printer.hole_comp)));
    let strap = p.num("strap_width");
    let straps = if cover == Cover::Strap { strap_count(outside[0], strap)? } else { 0 };
    let base = base_plate(outside, grid, straps, strap, 0.0);
    let what = format!("{rows}x9V");
    let stem = format!("Battery holder {what}");
    let lid_stem = format!("Battery lid {what}");
    let mut stems = vec![stem.clone()];
    if lid.is_some() {
        stems.push(lid_stem.clone());
    }
    let [ox, oy] = outside;
    // It prints on its base: well inside the walls, clear of the chamfer and the plate's holes.
    let bed = match &base {
        Some(b) => b.bed(printer, &[]),
        None => bed_face([ox / 2.0, oy / 2.0], wall.min(2.0), printer, &[]),
    };
    let face = face_point(&bed, base.as_ref().map_or(ox / 2.0, |b| b.half[0])).ok_or_else(|| Failure::Input("wall", "leaves the holder's base no flat face to print on".into()))?;
    let (mut run, preview) = super::start(host, &stems)?;
    let (holder, name) = run.part(&stem)?;
    extrude(&mut run, &name, "body", Plane::Across(0.0), &rounded([-ox / 2.0, -oy / 2.0], [ox / 2.0, oy / 2.0], wall.min(2.0)), 0.0, top, Op::New)?;
    if let Some(base) = &base {
        extrude(&mut run, &name, "base", Plane::Across(0.0), &base.outline(), 0.0, base_thickness(top), Op::Join)?;
    }
    let ys: Vec<f64> = (0..rows).map(|i| (i as f64 - (rows as f64 - 1.0) / 2.0) * pitch).collect();
    let pockets: Vec<Piece> = ys.iter().map(|&y| centred([0.0, y], [pl, pw])).collect();
    extrude(&mut run, &name, "pockets", Plane::Across(floor), &pockets, 0.0, top + 1.0 - floor, Op::Cut)?;
    // The clip's wires leave through a slot in the +X end wall, 3 mm above the floor.
    let wires: Vec<Piece> = ys.iter().map(|&y| rect([pl / 2.0 - 0.1, y - 3.0], [ox / 2.0 + 0.5, y + 3.0])).collect();
    extrude(&mut run, &name, "wire slots", Plane::Across(floor + 3.0), &wires, 0.0, top - floor - 2.0, Op::Cut)?;
    if let Some(lid) = &lid {
        lid.cut(&mut run, &name, top)?;
    }
    let half_y = base.as_ref().map_or(oy / 2.0, |b| b.half[1]);
    finish_part(&mut run, &name, &[[0.0, -half_y, 0.0]], face, printer, preview)?;
    // A knock along X throws a block against its pocket's end walls, the shortest it bears on; the
    // pushes on the side walls are spread over the pocket's length. The +X end wall has its wire
    // slot from 3 mm over the floor up: whole at its foot, 6 mm narrower at the slot's foot, where
    // the arm is 3 mm shorter.
    let push = NINE_VOLT / 1000.0 * KNOCK * GRAVITY;
    let arm = (top - floor).min(pd / 2.0);
    let sigma = layers::wall_stress(push / pw, arm, wall).max(layers::wall_stress(push / (pw - 6.0), (arm - 3.0).max(0.0), wall));
    let mut g = layers::grain(printer, "on its base, open side up").load(layers::sized(
        grain::bend("the pockets' walls, a block knocked against them", grain::Z),
        &printer.material,
        sigma,
        &format!("at their foot, a {NINE_VOLT} g block knocked at {KNOCK} g against an end"),
    ));
    if let Some(lid) = &lid {
        g = g.load(lid.neck(wall, NINE_VOLT * rows as f64, &printer.material));
    }
    if cover == Cover::Strap {
        g = g.load(grain::bend("the strap slots' outer bars, pulled by the straps", grain::X));
    }
    if grid.is_some() {
        g = g.load(grain::press("the flanges, held on the grid by its pins", grain::Z));
    }
    run.layers(g);
    let body = run.body();
    let mut lid_index = None;
    if let Some(lid) = &lid {
        lid_index = Some(lid.build(&mut run, &lid_stem, printer, preview)?);
    }
    // The lid slides on the holder, so it goes wherever the holder is moved.
    if let Some(i) = lid_index {
        run.slides_on(i, Some(holder), None);
    }
    let mut out = json!({
        "cell": cell.name,
        "cells": rows,
        "series": series,
        "parallel": parallel,
        "volts": round(f64::from(series) * cell.volts),
        "pocket": {"length_mm": round(pl), "width_mm": round(pw), "depth_mm": round(pd), "clip_room_mm": CLIP},
        "size_mm": [round(ox), round(oy), round(top)],
        "hardware": [format!("{rows} × 9V snap clip with wires; join the clips' wires in series or parallel")],
        "print": {"face": "the base, open side up", "material": printer.material},
        "notes": ["a 9V block's smaller, round snap is its + terminal: the clip's red wire"],
        "body": body,
    });
    if let Some(base) = &base {
        out["base"] = base.describe();
    }
    run.finish(&mut out)?;
    Ok(out)
}

/// How far a coin holder's lips reach in over each edge of its spring strip. // proposal
const STRIP_LIP: f64 = 1.5;

/// A coin holder's strip slot about `y` seen along X (u along Y, v up): `width` wide and `slot`
/// tall from `ends`, and over it two lips with 45° undersides reaching `lip` in over the strip's
/// edges, the channel between them rising through the top at `top`; or, when the lips would leave
/// no channel, a 45° roof meeting `width` / 2 over the slot. Either holds the strip's ends down
/// against its bow, and prints without support: a flat roof would bridge the strip's width.
fn strip_slot(y: f64, width: f64, ends: f64, slot: f64, lip: f64, top: f64) -> Piece {
    let (a, z) = (width / 2.0, ends + slot);
    if lip >= a - 1e-9 {
        return polygon(&[[y - a, ends], [y + a, ends], [y + a, z], [y, z + a], [y - a, z]]);
    }
    polygon(&[[y - a, ends], [y + a, ends], [y + a, z], [y + a - lip, z + lip], [y + a - lip, top], [y - a + lip, top], [y - a + lip, z + lip], [y - a, z]])
}

/// A holder of coin cells: `parallel` round pockets in a row, each a stack of `series` cells on a
/// contact plate, under a strip whose bow presses the stack (the leaf's height and travel) and whose
/// ends sit in slots through the rim, under 45° lips ([`strip_slot`]). A hole under each stack
/// pushes it out.
fn coin(host: &mut dyn Host, p: &Params, s: &Settings, cell: Cell) -> Result<Value, Failure> {
    let printer = &s.printer;
    let (series, parallel) = (p.int("series"), p.int("parallel"));
    let (wall, floor) = (p.num("wall"), p.num("floor"));
    let (free, travel) = (p.num("leaf_free"), p.num("leaf_travel"));
    if travel > free + 1e-9 {
        return Err(Failure::Input("leaf_travel", format!("is {} mm, more than the strip bows ({} mm)", mm(travel), mm(free))));
    }
    let check = cells::check(&cell, series, travel).map_err(|why| Failure::Input("leaf_travel", format!("the strip {why}")))?;
    let w = match p.num("plate_width") {
        x if x > 0.0 => x,
        _ => cell.plate(),
    };
    let t = p.num("plate_thickness");
    let r = (cell.diameter + pocket_room(printer)) / 2.0;
    if w + 0.2 > 2.0 * r {
        return Err(Failure::Input("plate_width", format!("is {} mm: the strip is wider than the pocket, {} mm across", mm(w), mm(round(2.0 * r)))));
    }
    let slot = t + 0.1 + printer.hole_comp;
    // The strip's ends rest where its bow, pushed up by the tallest stack, meets the stack's top,
    // under lips over its edges whose tips keep 0.8 of rim above them, or a 45° roof when the
    // lips would leave the channel between them less than a printed line either side.
    let stack = floor + t + f64::from(series) * cell.length;
    let ends = stack + free - check.pressed.1;
    let strip_w = w + 0.2;
    let lip = if strip_w / 2.0 - STRIP_LIP < printer.min_feature() { strip_w / 2.0 } else { STRIP_LIP };
    let top = ends + slot + lip + 0.8;
    let pitch = 2.0 * r + wall;
    let rows = parallel as usize;
    let ys: Vec<f64> = (0..rows).map(|i| (i as f64 - (rows as f64 - 1.0) / 2.0) * pitch).collect();
    let outside = [2.0 * r + 2.0 * wall, rows as f64 * pitch + wall];
    let grid = Grid::of(p.choice("grid"), s.scale).map(|g| (g, g.drawn(printer.hole_comp)));
    let base = base_plate(outside, grid, 0, 0.0, 0.0);
    let what = if parallel > 1 { format!("{series}S{parallel}P CR2032") } else { format!("{series}xCR2032") };
    let stem = format!("Battery holder {what}");
    let [ox, oy] = outside;
    // Under each stack a hole to push it out by and a slot for the bottom plate's tab.
    let under: Vec<Piece> = ys.iter().flat_map(|&y| [circle([0.0, y], (0.35 * r).min(4.0)), centred([-r + 1.0 + slot, y], [slot + 0.4, 3.2])]).collect();
    // It prints on its base: well inside the walls, clear of the chamfer and of those holes.
    let bed = match &base {
        Some(b) => b.bed(printer, &under),
        None => bed_face([ox / 2.0, oy / 2.0], r, printer, &under),
    };
    let face = face_point(&bed, base.as_ref().map_or(ox / 2.0, |b| b.half[0])).ok_or_else(|| Failure::Input("wall", "leaves the holder's base no flat face to print on".into()))?;
    let (mut run, preview) = super::start(host, std::slice::from_ref(&stem))?;
    let (_, name) = run.part(&stem)?;
    extrude(&mut run, &name, "body", Plane::Across(0.0), &rounded([-ox / 2.0, -oy / 2.0], [ox / 2.0, oy / 2.0], r), 0.0, top, Op::New)?;
    if let Some(base) = &base {
        extrude(&mut run, &name, "base", Plane::Across(0.0), &base.outline(), 0.0, base_thickness(top), Op::Join)?;
    }
    let pockets: Vec<Piece> = ys.iter().map(|&y| circle([0.0, y], r)).collect();
    extrude(&mut run, &name, "pockets", Plane::Across(floor), &pockets, 0.0, top + 1.0 - floor, Op::Cut)?;
    // The strip's slots along X, across the pocket and through the rim either side, so the strip
    // passes from the pocket into the rim at its whole width; and the holes under each stack.
    let strips: Vec<Piece> = ys.iter().map(|&y| strip_slot(y, strip_w, ends, slot, lip, top + 1.0)).collect();
    extrude(&mut run, &name, "strip slots", yz(), &strips, -ox / 2.0 - 0.5, ox + 1.0, Op::Cut)?;
    extrude(&mut run, &name, "push holes", Plane::Across(-0.5), &under, 0.0, floor + 1.0, Op::Cut)?;
    let half_y = base.as_ref().map_or(oy / 2.0, |b| b.half[1]);
    finish_part(&mut run, &name, &[[0.0, -half_y, 0.0]], face, printer, preview)?;
    // The strip's bow pushes its lips up: they lie in the layers. The rim beside each end of the
    // strip's slot takes their pull up across the layers: two pieces a wall square at each end.
    let rim = layers::sized(
        grain::pull("the rim beside the strip's slots, pulled up by its lips", grain::Z),
        &printer.material,
        STRIP_FORCE / (4.0 * wall * wall),
        &format!("under a strip pressing {STRIP_FORCE} N"),
    );
    let mut g = layers::grain(printer, "on its base, open side up").load(grain::bend("the strip's lips, pushed up by its bow", grain::Y)).load(rim).load(grain::press("the stacks on their plates", grain::Z));
    if grid.is_some() {
        g = g.load(grain::press("the flanges, held on the grid by its pins", grain::Z));
    }
    run.layers(g);
    let body = run.body();
    let mut out = json!({
        "cell": cell.name,
        "cells": series * parallel,
        "series": series,
        "parallel": parallel,
        "volts": round(f64::from(series) * cell.volts),
        "spring_check": {"cells_in_line": series, "spread_mm": round(check.spread), "preload_mm": PRELOAD, "needed_mm": round(check.needed), "travel_mm": round(check.travel), "slack_mm": round(check.slack), "pressed_mm": [round(check.pressed.0), round(check.pressed.1)]},
        "pocket": {"diameter_mm": round(2.0 * r), "strip_ends_mm": round(ends), "slot_mm": round(slot), "strip_lips_mm": round(lip)},
        "size_mm": [round(ox), round(oy), round(top)],
        "hardware": [format!("{rows} × contact plate {} wide × {} under each stack, its tab down through the floor", mm(w), mm(t)), format!("{rows} × spring strip {} wide × {}, about {} mm long, bowed {} mm down in its middle", mm(w), mm(t), mm((ox + 4.0).round()), mm(free))],
        "print": {"face": "the base, open side up", "material": printer.material},
        "body": body,
    });
    if let Some(base) = &base {
        out["base"] = base.describe();
    }
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn series_cells_side_by_side_are_bridged_at_alternate_ends() {
        // Two AA side by side: − at −X on row 0, a bridge at +X, + at −X on row 1.
        let g = groups(2, 1, false);
        assert_eq!(
            g,
            [Group { end: End::A, rows: (0, 0), terminal: Some(false) }, Group { end: End::A, rows: (1, 1), terminal: Some(true) }, Group { end: End::B, rows: (0, 1), terminal: None }]
        );
        // Three in series: bridges at +X (0, 1) and −X (1, 2), the + end at +X on row 2.
        let g = groups(3, 1, false);
        assert!(g.contains(&Group { end: End::A, rows: (1, 2), terminal: None }));
        assert!(g.contains(&Group { end: End::B, rows: (2, 2), terminal: Some(true) }));
        assert_eq!(g.iter().filter(|g| g.terminal.is_some()).count(), 2);
        // 2S2P: groups of two rows.
        let g = groups(2, 2, false);
        assert!(g.contains(&Group { end: End::B, rows: (0, 3), terminal: None }));
        assert!(g.contains(&Group { end: End::A, rows: (2, 3), terminal: Some(true) }));
        // End to end: one contact across the rows at each end.
        assert_eq!(groups(4, 2, true).len(), 2);
        // Every row has a contact at both ends.
        for (s, p, inline) in [(1, 1, false), (2, 1, false), (5, 1, false), (3, 2, false), (2, 3, true), (8, 4, false)] {
            let g = groups(s, p, inline);
            let rows = if inline { p } else { s * p } as usize;
            for end in [End::A, End::B] {
                for i in 0..rows {
                    assert_eq!(g.iter().filter(|x| x.end == end && x.rows.0 <= i && i <= x.rows.1).count(), 1, "{s} {p} {inline}: row {i} at {end:?}");
                }
            }
        }
    }

    /// The hold of one AA in line, worked by hand from the lipped stretch the plan chose: each outer
    /// wall a beam fixed at its webs, pushed by two forces P at the stretch's ends, the farther
    /// `a` from its web. Bending gives 2P over 12 E I L / (a³ (2L − 3a)); the twist about the
    /// shear centre, e below the lip, gives each P a rotation P e a / (G J) and the lip e times
    /// that, so for 2P the twist's give is e² a / (2 G J). The hold is the pull-out force at that
    /// stiffness over the cell's weight, and the twist's shear G t θ / a at the nearer end.
    #[test]
    fn a_holders_hold_counts_the_walls_twist_once() {
        let printer = Printer::default();
        let cell = cells::cell("aa").unwrap();
        let r = (cell.diameter + pocket_room(&printer)) / 2.0;
        let (wall, lips, floor): (f64, f64, f64) = (1.6, 20.0, 1.2);
        let zc = floor + r;
        let top = zc + r * lips.to_radians().sin() + 1.2;
        let at = TurnedAt {
            rows: 1,
            r,
            zc,
            top,
            wall,
            lips,
            length: cell.length + 2.0,
            in_line: 1,
            outer: false,
            slot_room: 0.3,
            rooms: [2.0, 0.0],
            cavities: [0.0, 0.0],
            holes: [0.0, 0.0],
            joined: None,
            hold: true,
        };
        let t = Turned::planned(&cell, &printer, &at, false).unwrap();
        // The beam and where the cell bears on it.
        let (a, b) = t.spans[0];
        // The stretch the plan chose, as the reply gives it: to a millionth.
        let (z0, z1) = t.zones[0];
        let beam = b - a - 2.0 * t.end;
        let (near, far) = ((z0 - a - t.end).min(b - t.end - z1), (z0 - a - t.end).max(b - t.end - z1));
        // The outer wall's section, bent and twisted.
        let (inertia, _) = wall_section(r, wall, t.inset, t.slit_top, zc, top, false);
        let (torsion, centre, thickest) = wall_torsion(r, wall, t.inset, t.slit_top, zc, top);
        let e_mod = layers::printed_modulus(&printer.material);
        let g_mod = e_mod / 2.7;
        let e = zc + cell.diameter / 2.0 * lips.to_radians().sin() - centre;
        let bend = 12.0 * e_mod * inertia * beam / (far.powi(3) * (2.0 * beam - 3.0 * far));
        let stiff = 1.0 / (1.0 / bend + e * e * far / (2.0 * g_mod * torsion));
        let mass = std::f64::consts::PI * cell.diameter * cell.diameter / 4.0 * cell.length * CELL_DENSITY / 1e6;
        let rp = (cell.diameter + printer.fit_sliding) / 2.0;
        let hold = layers::pull_out(cell.diameter, rp, lips, stiff) / (mass * GRAVITY);
        assert!((t.retention - hold).abs() < 1e-4, "{} against {hold} g", t.retention);
        // At the nearer end: the twist's share of the reach, its angle and its shear.
        let bend_near = 12.0 * e_mod * inertia * beam / (near.powi(3) * (2.0 * beam - 3.0 * near));
        let twist_near = e * e * near / (2.0 * g_mod * torsion);
        let share = twist_near / (1.0 / bend_near + twist_near);
        let shear = g_mod * thickest * (t.reach * share / e) / near;
        assert!((t.shear - shear).abs() < 1e-4, "{} against {shear} MPa", t.shear);
        // In PETG with 1.6 mm walls: over the knock with a quarter to spare, under twice it.
        assert!((25.0..40.0).contains(&t.retention), "{} g", t.retention);
    }

    #[test]
    fn a_flexure_is_one_outline_from_the_wall_to_its_pusher() {
        let f = Flex { beam: 0.84, link: 1.2, gap: 1.0, pusher: 2.4, free: 3.0 + 1.68 + 2.4, height: 14.0 };
        let pts = flexure(&f, 7.0, -30.0, 5.0);
        assert_eq!(pts.len(), 18);
        // It reaches into the wall and out to the pusher's face, f.free from the wall.
        let xs: Vec<f64> = pts.iter().map(|p| p[0]).collect();
        assert!((xs.iter().fold(f64::MAX, |a, &b| a.min(b)) + 30.5).abs() < 1e-9);
        assert!((xs.iter().fold(f64::MIN, |a, &b| a.max(b)) - (-30.0 + f.free)).abs() < 1e-9);
        // Its area: two beams, three links and the pusher.
        let area = crate::outline::area(&pts).abs();
        let want = 2.0 * 14.0 * 0.84 + (1.0 + 0.5) * 1.2 + 1.0 * 1.2 + 1.0 * 1.2 + 14.0 * 2.4;
        assert!((area - want).abs() < 1e-6, "{area} against {want}");
    }
}
