//! The hub: a wheel hex, 7 to 24 mm across flats, that goes into a rim's pocket, held on its shaft
//! by a pin in a slot, a clamping collar or a set screw; a wheel adaptor that puts a hex wheel on a
//! motor shaft; or a hex that turns freely on a fixed axle. It prints flat, its axis vertical: the
//! hex on the bed, its bed edges chamfered, holes across it drawn as teardrops and nuts lying down
//! with a flat on top.

use super::{closed, entry, hex_field, place_fields, readme, round, short, tidy, warn, Ctx};
use crate::section::{hexagon, Class, Hex, CLASSES};
use crate::{Failure, Host};
use omicore::bore::{bore_fields, Bore, Shape, BORE};
use omicore::grain::{self, Grain};
use omicore::hardware::{self, Bearing, Clearance, Head, Nut, NutEntry, Size, BEARINGS};
use omicore::kit::{flat_top_hex, hanging_hole, teardrop_leaning, teardrop_top_leaning, Tip, Void};
use omicore::model::{Place, Run};
use omicore::outline::{Piece, P};
use omicore::schema::{choice, num, opt, Entry, Opt, Params, When};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Value};
use std::f64::consts::PI;

pub fn hub() -> Entry {
    const STYLES: [Opt; 5] = [
        opt("pinned", "Pinned hex").tip("A wheel hex for an RC axle: a pin through the axle sits in the slot across its inner face").image("pictures/hub-pinned.png"),
        opt("clamp", "Clamping hex").tip("A hex on a collar that a screw squeezes onto the shaft: no pin, no flat needed").image("pictures/hub-clamp.png"),
        opt("setscrew", "Set-screw hex").tip("A hex on a collar whose set screw bears on the shaft's flat").image("pictures/hub-setscrew.png"),
        opt("adaptor", "Wheel adaptor").tip("A motor shaft to a hex wheel: a long collar with a set screw, and a screw into the hex's end holds the wheel").image("pictures/hub-adaptor.png"),
        opt("free", "Free-turning hex").tip("A hex that turns on a fixed axle, on a printed bushing or a bought ball bearing: for wheels that are not driven").image("pictures/hub-free.png"),
    ];
    const PINS: [Opt; 2] = [opt("printed", "Printed pin").tip("A pin printed lying on a flat, as a part of its own"), opt("steel", "Steel pin").tip("A bought steel pin: the reply gives its size")];
    const SCREWS: [Opt; 6] = [
        opt("auto", "From the hex").tip("M2 on a 7 mm hex, M3 on 12 and 14, M4 on 17, M5 on 24"),
        opt("M2", "M2"),
        opt("M2.5", "M2.5"),
        opt("M3", "M3"),
        opt("M4", "M4"),
        opt("M5", "M5"),
    ];
    const NUTS: [Opt; 2] = [
        opt("tapped", "Thread in the print").tip("The screw cuts its own thread in the hub: nothing to buy but the screw"),
        opt("nut", "Bought nut").tip("A hex nut in a pocket or a slot: stronger, and it stands being taken apart"),
    ];
    const BEARINGS_OPTS: [Opt; 2] = [
        opt("printed", "Printed bushing").tip("The hex turns on the axle itself, a sliding fit"),
        opt("ball", "Ball bearings").tip("Two bought bearings in seats, one at each face: the largest from the table that fits the axle and the hex"),
    ];
    let styled = |styles: &'static [&'static str]| When::OneOf("style", styles);
    // The pin's fields show for the default style, pinned: written as none of the others, so
    // SolidCraft keeps them when a script leaves the style out.
    let pinned = || When::NoneOf("style", &["clamp", "setscrew", "adaptor", "free"]);
    let mut f = vec![
        choice("style", "Style", "pinned", &STYLES).help("What the hub is, and how it holds on its shaft").link(readme::HUBS).section("Hub"),
        hex_field("The hex across its flats; a rim's pocket of the same size takes it. Auto: the bought hex for the design's scale, 12 at 1/10"),
        num("thickness", "Hex thickness (mm, 0 = from the hex)", 0.0, 0.0, 40.0).help("How long the hex is along its axis, in mm: it sets how far out the wheel sits. 0: the hex's, 6 on a 12 mm"),
    ];
    let mut bore = bore_fields(&BORE, "Bore (mm, 0 = from the hex)");
    bore[0] = bore[0].clone().help("The shaft's diameter in mm, or its width across flats for a hexagon or a square; the printer's fit is added. 0: the hex's axle, 5 on a 12 mm hex; an adaptor's 6, a 37D gearmotor's").section("Bore");
    // A hub always has a bore, so its shape shows whatever its size.
    bore[1].when = None;
    bore[2].when = Some(When::OneOf("bore_shape", &["d", "double_d"]));
    f.extend(bore);
    f.extend([
        num("pin_diameter", "Pin Ø (mm, 0 = from the hex)", 0.0, 0.0, 8.0).help("The pin through the axle, in mm. 0: the hex's, 2 on a 12 mm").when(pinned()).section("Pin"),
        num("pin_length", "Pin length (mm, 0 = from the hex)", 0.0, 0.0, 40.0).help("The pin's length, in mm: no longer than the hex is across. 0: the hex's, 10 on a 12 mm").when(pinned()),
        choice("pin", "Pin", "printed", &PINS).help("Print the pin, or buy a steel one: steel is stronger, a printed one can be made at once").when(pinned()),
        choice("screw", "Screw", "auto", &SCREWS).help("The clamp's or set screw's size").when(styled(&["clamp", "setscrew", "adaptor"])).section("Screws"),
        choice("nut", "Screw holds in", "tapped", &NUTS).help("What the screw threads into").when(styled(&["clamp", "setscrew", "adaptor"])),
        num("collar", "Collar length (mm, 0 = from the screw)", 0.0, 0.0, 60.0)
            .help("The round collar on the hex that holds the screw, in mm along the axis. 0: as short as the screw allows; an adaptor's grips the shaft 1.6 times its diameter")
            .when(styled(&["clamp", "setscrew", "adaptor"])),
        num("wheel_hub", "Wheel's hub (mm, 0 = an OmiWheels rim's)", 0.0, 0.0, 40.0)
            .help("How thick the wheel is where its screw goes through, from the floor of its hex pocket to where the screw's washer sits (the wheel nut's recess), in mm: the screw is long enough to reach through it into the hex. 0: an OmiWheels rim's for the hex, 8 on a 12 mm")
            .when(styled(&["adaptor"])),
        choice("bearing", "Turns on", "printed", &BEARINGS_OPTS).help("A printed bushing, or bought ball bearings in seats").when(styled(&["free"])).section("Bearing"),
    ]);
    f.extend(place_fields(Some(("Joints: the pin is held in the hub", "A rigid joint holding the printed pin in its slot. Clear it to place them only", Some(pinned().and(When::NoneOf("pin", &["steel"])))))));
    entry("hub", "Wheel hub", "Hub", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Pinned,
    Clamp,
    SetScrew,
    Adaptor,
    Free,
}

/// A screw across the collar: its size, its height, and how it is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screw {
    pub size: Size,
    pub z: f64,
    pub nut: bool,
    /// For a clamp, how far from the axis it crosses the slit.
    pub x: f64,
    /// How far under the collar's middle a set screw with a nut sits, so that its clearance hole
    /// stays a layer under the collar's top (0: in the middle).
    pub drop: f64,
}

/// Everything a hub is built from, worked out and checked.
#[derive(Clone, Debug)]
pub struct HubPlan {
    pub style: Style,
    pub hex: Hex,
    pub thickness: f64,
    /// The shaft and the bore drawn for it.
    pub shaft: f64,
    pub bore: Bore,
    /// The pin: diameter, length, the slot's width and depth, and whether it is printed.
    pub pin: Option<(f64, f64, f64, f64, bool)>,
    /// The collar's radius and length over the hex, and how much of that length is the cone it
    /// stands on, from the hex's flats out to its radius.
    pub collar: Option<(f64, f64, f64)>,
    pub screw: Option<Screw>,
    /// The adaptor's wheel screw, into the hex's end: its size, the hole as drawn and its depth.
    pub wheel_screw: Option<(Size, f64, f64)>,
    /// The wheel screw as bought, through its washer and the wheel's hub.
    pub wheel_length: Option<WheelLength>,
    /// Ball bearings: the bearing, its seat as drawn and the hole between the seats.
    pub bearing: Option<(Bearing, f64, f64)>,
    pub warnings: Vec<String>,
}

impl HubPlan {
    fn height(&self) -> f64 {
        self.thickness + self.collar.map_or(0.0, |c| c.1)
    }

    /// The radius the hole through the hex opens on the bed with, before its chamfer: an
    /// adaptor's wheel screw, a bearing's seat, or the bore.
    fn mouth(&self) -> f64 {
        match (self.style, self.bearing, self.wheel_screw) {
            (Style::Adaptor, _, Some((_, hole, _))) => hole / 2.0,
            (_, Some((_, seat, _)), _) => seat / 2.0,
            _ => self.bore.reach(),
        }
    }

    /// A hexagon or square bore through the hex, which opens on the bed as itself, larger by the
    /// chamfer ([`build`]'s foot).
    fn polygon_mouth(&self) -> bool {
        self.style != Style::Adaptor && self.bearing.is_none() && matches!(self.bore.shape, Shape::Hex | Shape::Square) && self.bore.is_some()
    }

    /// How far from the axis the hole's mouth on the bed reaches, with its chamfer: a circle the
    /// chamfer wider than [`HubPlan::mouth`], or a hexagon or square bore's polygon larger by the
    /// chamfer, out to its corners (which come out by the chamfer over the cosine of half the angle
    /// between them, not by the chamfer).
    fn mouth_reach(&self, ce: f64) -> f64 {
        if self.polygon_mouth() {
            let sides = if self.bore.shape == Shape::Hex { 6.0 } else { 4.0 };
            ((self.bore.size + self.bore.clearance) / 2.0 + ce) / (PI / sides).cos()
        } else {
            self.mouth() + ce
        }
    }

    /// Where the hex's print face is marked, on the flat ring of its foot, and how deep in it
    /// ([`omicore::kit::print_point`]); none when the chamfers leave no ring to print on. The ring
    /// is taken outside the mouth's farthest reach, a polygon mouth's corners included.
    pub fn print_point(&self, ce: f64) -> Option<(P, f64)> {
        foot_point(self.hex.af, self.mouth_reach(ce) - ce, ce)
    }
}

/// The foot of a hex `af` across flats whose hole opens on the bed `mouth` from the axis: its
/// outline drawn in by the bed chamfer `ce`, and the hole's mouth widened by it. The flat ring
/// between them is the face the hex prints on.
fn foot(af: f64, mouth: f64, ce: f64) -> Vec<Piece> {
    vec![closed(&tidy(&hexagon(af - 2.0 * ce, [0.0, 0.0]))), Piece::Circle { c: [0.0, 0.0], r: round(mouth + ce) }]
}

/// The deepest point of that ring towards a corner of the foot (+X), where it is widest.
fn foot_point(af: f64, mouth: f64, ce: f64) -> Option<(P, f64)> {
    omicore::kit::print_point(&foot(af, mouth, ce), [0.0, 0.0], [(af - 2.0 * ce) / 3f64.sqrt(), 0.0])
}

/// How far inside the hex's flats a collar's cone starts on the hex's top: a circle as far out as
/// the flats would touch all six of them, a boolean SolidCraft can only just resolve.
pub const CONE_INSET: f64 = 0.1;

/// The width of a clamping hub's slit.
pub const SLIT: f64 = 1.0;

/// A flat washer: its inside and outside diameters, what it is sold as, and its thickness.
pub type Washer = (f64, f64, &'static str, f64);

/// An adaptor's wheel screw as bought: its length, the wheel's hub it goes through under its
/// washer, and how much of its thread is in the hex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelLength {
    pub length: f64,
    pub hub: f64,
    pub engaged: f64,
}

/// The socket head screws' lengths sold (ISO 4762), mm.
const WHEEL_SCREWS: [f64; 16] = [4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0];

/// The wheel screw of `size` through a washer `washer` mm thick and a wheel's hub `hub` mm thick
/// into the hex's end, whose thread's hole is `depth` deep (2 d): the longest screw sold that
/// stops at least `END_ROOM` short of the hole's end (a washer or hub a few tenths thinner than
/// nominal must not bottom it) and holds at least 1.5 d of thread in it; when no length sold falls
/// between, the shortest that holds 1.5 d, its hole deepened to its end and `END_ROOM` more. Only
/// the lengths ISO 4762 sells for the size count: up to 10 d (M2 × 20, M4 × 40), 60 at most. Its
/// length and the hole's depth; none when even the longest sold is too short.
pub fn wheel_screw_length(size: Size, washer: f64, hub: f64, depth: f64) -> Option<(f64, f64)> {
    let under = washer + hub;
    let least = under + 1.5 * size.diameter();
    let most = (10.0 * size.diameter()).min(60.0);
    let sold = || WHEEL_SCREWS.iter().copied().filter(|l| *l <= most + 1e-9);
    if let Some(l) = sold().rev().find(|l| *l >= least - 1e-9 && *l <= under + depth - END_ROOM + 1e-9) {
        return Some((l, depth));
    }
    sold().find(|l| *l >= least - 1e-9).map(|l| (l, (l - under + END_ROOM).max(depth)))
}

/// How far short of its hole's end a wheel screw stops.
const END_ROOM: f64 = 0.5;

/// The wheel's hub under an adaptor's wheel screw when the form leaves it at 0: an OmiWheels
/// rim's for this hex at an offset of 0, of the design's scale's class when that takes the hex,
/// else of the class whose hex is nearest it ([`super::rim::RimPlan::under_pocket`]).
pub fn rim_hub(af: f64, ctx: &Ctx) -> Option<f64> {
    let classes = std::iter::once(Class::of("scale", ctx.scale)).chain(CLASSES);
    let class = classes.min_by(|a, b| (a.hex - af).abs().total_cmp(&(b.hex - af).abs()))?;
    let form = super::rim::rim();
    let values = json!({"class": class.key, "hex": format!("{}", af as u32)});
    let p = Params::check(&form, &values).ok()?;
    super::rim::plan(&p, ctx).ok()?.under_pocket()
}

/// The washer under an adaptor's wheel screw `size`, for a wheel whose centre hole is `hole`
/// across: the smallest of omicore's flat washers ([`hardware::WASHERS`]) that spans the hole with
/// a ring round it at least a quarter of the screw's diameter wide, 0.75 mm at least, to bear on. A
/// plain washer does on 7 to 14 mm hexes; the 17 and 24 mm ones' wheels have their M12 and M17
/// nuts' clearance holes, 13 and 18 mm across, which only a fender washer spans. A size the table
/// has none of takes a washer twice the screw across and a fifth of it thick.
pub fn washer(size: Size, hole: f64) -> Washer {
    let ring = (size.diameter() / 4.0).max(0.75);
    let sized = || hardware::WASHERS.iter().filter(|w| w.thread == size);
    sized().find(|w| w.outer >= hole + 2.0 * ring - 1e-9).or_else(|| sized().next_back()).map_or((size.diameter() + 0.3, 2.0 * size.diameter(), "washer", 0.2 * size.diameter()), |w| (w.inner, w.outer, w.standard, w.thickness))
}

/// How far the sides of a hub's teardrops lean from vertical, radians: 45°, or a quarter degree
/// inside the printer's overhang limit when that is less, so that a flat side never reads past the
/// limit by the mesh's rounding. 45° on the default profile (its limit 46.4°) and on a limit of
/// 45° itself, as main drew them: the quarter degree applies only under 45°.
pub fn hole_lean(ctx: &Ctx) -> f64 {
    if ctx.printer.overhang < 45.0 - 1e-9 {
        ctx.lean().min((ctx.printer.overhang - HOLE_LEAN_INSIDE).to_radians())
    } else {
        ctx.lean()
    }
}

/// How far from the axis a set screw's hole `r` wide each side, coming along -Y into `bore` (drawn
/// turned half a turn, as the hub draws it), has met the bore across its whole width: the least
/// distance from the axis of the bore's edge on the -Y side over |x| <= r. A flat as wide as the
/// hole gives its own distance; a round bore its radius's chord, √(R² - r²). The hole's half-width
/// is taken at most 0.9 of the bore's round radius (the inscribed one), so a hole wider than the
/// bore never runs to its middle.
///
/// Only a round bore and a D's or double D's curving away beside the hole leave the crescent of
/// skin this runs past. A hexagon or square bore turns a flat to the screw, and a keyway its slot:
/// their corners beside it come nearer the axis, so running past them would take the hole on
/// towards (or past) the axis and cut the corners the shaft and key bear on. Those stop 0.3 mm past
/// the wall straight ahead, as main had them.
pub fn set_screw_reach(bore: &Bore, r: f64) -> f64 {
    let ahead = bore.wall(-PI / 2.0, PI);
    if !matches!(bore.shape, Shape::Round | Shape::D | Shape::DoubleD) {
        return ahead;
    }
    let half = r.min(0.9 * (bore.size + bore.clearance) / 2.0);
    let mut least = ahead;
    for piece in bore.outline([0.0, 0.0], PI) {
        let mut pts = piece.sample(0.01);
        if matches!(piece, Piece::Closed(_) | Piece::Circle { .. }) {
            if let Some(&first) = pts.first() {
                pts.push(first);
            }
        }
        // Each segment clipped to |x| <= half: its nearest point is an end of what is left.
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let dx = b[0] - a[0];
            let (mut t0, mut t1) = (0.0f64, 1.0f64);
            if dx.abs() < 1e-12 {
                if a[0].abs() > half + 1e-9 {
                    continue;
                }
            } else {
                let (u, v) = ((-half - a[0]) / dx, (half - a[0]) / dx);
                t0 = t0.max(u.min(v));
                t1 = t1.min(u.max(v));
                if t0 > t1 {
                    continue;
                }
            }
            for t in [t0, t1] {
                let y = a[1] + t * (b[1] - a[1]);
                if y < 0.0 {
                    least = least.min(-y);
                }
            }
        }
    }
    least
}

/// How far inside the overhang limit a teardrop's sides stay, degrees.
pub const HOLE_LEAN_INSIDE: f64 = 0.25;

/// A set screw's nut slot, dropped in from the collar's top: its width across the screw and its
/// thickness along it, as drawn.
fn nut_slot(size: Size, hole_comp: f64) -> (f64, f64) {
    let d = size.diameter();
    let nut = Nut::Iso4032.dims(size).unwrap_or(hardware::NutDims { across_flats: 2.0 * d, height: 0.8 * d });
    (hardware::pocket_width(nut.across_flats, NutEntry::Slot) + hole_comp, nut.height + 0.3 + hole_comp)
}

/// The screw a hex takes, unless the form names one.
fn screw_size(p: &Params, hex: &Hex) -> Size {
    Size::from_name(p.choice("screw")).unwrap_or(match hex.af as u32 {
        0..=8 => Size::M2,
        9..=15 => Size::M3,
        16..=20 => Size::M4,
        _ => Size::M5,
    })
}

/// The hub's plan from its form.
pub fn plan(p: &Params, ctx: &Ctx) -> Result<HubPlan, Failure> {
    let pr = &ctx.printer;
    let style = match p.choice("style") {
        "clamp" => Style::Clamp,
        "setscrew" => Style::SetScrew,
        "adaptor" => Style::Adaptor,
        "free" => Style::Free,
        _ => Style::Pinned,
    };
    let hex = match p.choice("hex") {
        "auto" => Hex::for_scale(ctx.scale),
        s => Hex::find(s.parse().unwrap_or(12.0)).unwrap_or(crate::section::HEXES[1]),
    };
    let af = hex.af;
    let thickness = if p.num("thickness") > 0.0 { p.num("thickness") } else { hex.thickness };
    if thickness < 2.0 {
        return Err(Failure::Input("thickness", format!("is {thickness} mm; a hex needs at least 2")));
    }
    let shaft = match p.num("bore") {
        b if b > 0.0 => b,
        _ if style == Style::Adaptor => ctx.scale.size(6.0, 3.0, 0.5),
        _ => hex.axle,
    };
    let shape = match p.choice("bore_shape") {
        "d" => Shape::D,
        "double_d" => Shape::DoubleD,
        "hex" => Shape::Hex,
        "square" => Shape::Square,
        "keyway" => Shape::Keyway,
        _ => Shape::Round,
    };
    let fit = match style {
        Style::Free => pr.fit_sliding,
        _ => pr.fit_snug,
    };
    let bore = Bore { shape, size: shaft, flat: p.num("bore_flat"), clearance: fit + pr.hole_comp };
    if style == Style::Free && shape != Shape::Round {
        return Err(Failure::Input("bore_shape", "must be round on a free-turning hex: it turns on its axle".into()));
    }
    let mut plan = HubPlan { style, hex, thickness, shaft, bore, pin: None, collar: None, screw: None, wheel_screw: None, wheel_length: None, bearing: None, warnings: Vec::new() };
    match style {
        Style::Pinned => {
            let d = if p.num("pin_diameter") > 0.0 { p.num("pin_diameter") } else { hex.pin.0 };
            let l = if p.num("pin_length") > 0.0 { p.num("pin_length") } else { hex.pin.1 };
            if d >= shaft {
                return Err(Failure::Input("pin_diameter", format!("is {d} mm; a pin through a {shaft} mm axle must be thinner than it")));
            }
            if l > af + 1e-9 {
                return Err(Failure::Input("pin_length", format!("is {l} mm, longer than the {af} mm hex is across: its ends would stand out of the slot")));
            }
            if l < shaft + 1.0 {
                return Err(Failure::Input("pin_length", format!("is {l} mm; it must stand out of the {shaft} mm axle each side: at least {}", shaft + 1.0)));
            }
            // At least as deep as the pin is thick, so the wheel nut can't drive the hex onto the bearing.
            let depth = ctx.layers(d + 0.1);
            if depth > thickness - 1.0 {
                return Err(Failure::Input("thickness", format!("is {thickness} mm, and the pin's slot is {depth} deep: at least {}", depth + 1.0)));
            }
            plan.pin = Some((d, l, d + pr.fit_snug + pr.hole_comp, depth, p.choice("pin") != "steel"));
            bore.check(&BORE, af / 2.0)?;
        }
        Style::Free => {
            if p.choice("bearing") == "ball" {
                // The largest bearing on the axle whose seat leaves a wall at the hex's flats and a
                // flat ring on the bed between the chamfers to print on, two of them and a lip
                // between in the hex's thickness.
                let fits = |b: &&Bearing| {
                    let seat = b.outer + pr.fit_press + pr.hole_comp;
                    (b.bore - shaft).abs() < 1e-9 && (af - seat) / 2.0 >= 0.8 && 2.0 * b.width_shielded + 1.0 <= thickness + 1e-9 && foot_point(af, seat / 2.0, ctx.bed_chamfer()).is_some()
                };
                let Some(b) = BEARINGS.iter().filter(fits).max_by(|a, b| a.outer.total_cmp(&b.outer)) else {
                    let sizes: Vec<String> = BEARINGS.iter().filter(|b| (b.bore - shaft).abs() < 1e-9).map(|b| format!("{} ({} × {} × {})", b.name, b.bore, b.outer, b.width_shielded)).collect();
                    return Err(Failure::Input("bearing", format!("finds no bearing for a {shaft} mm axle that fits a {af} mm hex {thickness} mm thick{}: a printed bushing, or a thicker or larger hex", if sizes.is_empty() { String::new() } else { format!(" ({} need more room)", sizes.join(", ")) })));
                };
                plan.bearing = Some((*b, b.outer + pr.fit_press + pr.hole_comp, shaft + pr.fit_loose + pr.hole_comp));
            } else {
                bore.check(&BORE, af / 2.0)?;
            }
        }
        Style::Clamp | Style::SetScrew | Style::Adaptor => {
            let size = screw_size(p, &hex);
            let d = size.diameter();
            let nut = p.choice("nut") == "nut";
            let reach = bore.reach();
            let nut_dims = Nut::Iso4032.dims(size).unwrap_or(hardware::NutDims { across_flats: 2.0 * d, height: 0.8 * d });
            let corners = af / 3f64.sqrt() + 0.5;
            // The collar's radius, the least length its screw needs over the cone, and the radius
            // the collar had before the nut's slot kept two lines at its corners (a collar typed
            // for that one is raised, not refused).
            let (radius, least, before) = match style {
                Style::Clamp => {
                    let hole = hardware::compensated(size.clearance(Clearance::Medium), pr.hole_comp) / 2.0;
                    let x = reach + 1.0 + hole;
                    let head = hardware::counterbore(size, Head::Iso4762).map_or(2.0 * d, |c| c.diameter) + pr.hole_comp;
                    plan.screw = Some(Screw { size, z: 0.0, nut, x, drop: 0.0 });
                    let radius = (x + head / 2.0 + 1.0).max(corners);
                    (radius, head + 2.0, radius)
                }
                _ => {
                    let wall = if nut { 0.8 + nut_dims.height + 0.3 + 1.2 } else { 1.5 * d + 0.8 };
                    plan.screw = Some(Screw { size, z: 0.0, nut, x: 0.0, drop: 0.0 });
                    let least = if nut { nut_dims.across_flats + 2.6 } else { 2.0 * d + 3.0 };
                    // The nut's slot is square: its outer corners, not its middle, come nearest
                    // the collar's side, and keep two lines of wall there.
                    let slot = if nut {
                        let (w, th) = nut_slot(size, pr.hole_comp);
                        (w / 2.0).hypot(reach + 0.8 + th) + pr.min_wall()
                    } else {
                        0.0
                    };
                    let before = (reach + wall).max(corners);
                    (before.max(slot), least, before)
                }
            };
            // The collar is wider than the hex it stands on, which prints under it: it rises from
            // just inside the hex's flats on a cone leaning as the slopes do (45°, or the
            // printer's overhang limit when that is less), and its screw goes across it above the
            // cone.
            let cone_for = |radius: f64| (round(radius) - (af / 2.0 - CONE_INSET)) / ctx.lean().tan();
            let radius = round(radius);
            let cone = cone_for(radius);
            let least_before = least + cone_for(before);
            let least = least + cone;
            // An adaptor's wheel screw goes into the hex's end, M4 on a 12 mm hex as Pololu's adaptors
            // have it, 2 d deep, through its washer and the wheel's hub (the hole deeper when no
            // screw sold ends inside it); the shaft's bore comes down from the collar's top, 1.6
            // times the shaft deep, and a floor of 1 mm over the screw's cone parts them.
            let wheel = match style {
                Style::Adaptor => {
                    let ws = match af as u32 {
                        0..=8 => Size::M2,
                        9..=15 => Size::M4,
                        16..=20 => Size::M5,
                        _ => Size::M6,
                    };
                    let hole = hardware::machine_screw_cad_hole(ws, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(ws.diameter());
                    let hub = if p.num("wheel_hub") > 0.0 { p.num("wheel_hub") } else { rim_hub(af, ctx).unwrap_or(hex.thickness) };
                    let (.., washer_t) = washer(ws, hex.axle_hole);
                    let Some((length, depth)) = wheel_screw_length(ws, washer_t, hub, 2.0 * ws.diameter()) else {
                        return Err(Failure::Input("wheel_hub", format!("is {hub} mm; no {} screw sold reaches through it and its washer into the hex", ws.name())));
                    };
                    plan.wheel_length = Some(WheelLength { length, hub, engaged: length - washer_t - hub });
                    Some((ws, hole, ctx.layers(depth)))
                }
                _ => None,
            };
            let wanted = match wheel {
                Some((_, hole, depth)) => least.max(depth + hole / 2.0 + 1.0 + 1.6 * shaft - thickness),
                None => least,
            };
            let mut length = if p.num("collar") > 0.0 { p.num("collar") } else { ctx.layers(wanted) };
            // A collar typed long enough for the narrower collar a nut's slot had before its
            // corners kept two lines (a design or a script recorded then) is raised to the length
            // the wider one's taller cone needs, and said so.
            if length < least - 1e-9 && length >= least_before - 1e-9 {
                let raised = (10.0 * least - 1e-9).ceil() / 10.0;
                plan.warnings.push(format!("collar was {length} mm; the nut's slot now keeps two lines of wall at its corners, so the collar is {} mm across and its cone taller: raised to {raised} mm", short(2.0 * radius)));
                length = raised;
            }
            if length < least - 1e-9 {
                return Err(Failure::Input("collar", format!("is {length} mm, too short for an {} screw across it over the {cone:.2} mm cone it stands on: at least {:.1}", size.name(), (10.0 * least - 1e-9).ceil() / 10.0)));
            }
            if let Some((ws, hole, depth)) = wheel {
                let bore_depth = thickness + length - (depth + hole / 2.0 + 1.0);
                if bore_depth < shaft {
                    return Err(Failure::Input("collar", format!("is {length} mm, which leaves the shaft {bore_depth:.1} mm of bore over the wheel's {} screw: at least {:.1}", ws.name(), length + shaft - bore_depth)));
                }
                plan.wheel_screw = Some((ws, hole, depth));
            }
            plan.collar = Some((radius, length, cone));
            // The screw across the middle of the collar over its cone, or of the shaft's bore in
            // an adaptor when that starts higher.
            let bottom = wheel.map_or(thickness, |(_, hole, depth)| (depth + hole / 2.0 + 1.0).max(thickness)).max(thickness + cone);
            if let Some(s) = plan.screw.as_mut() {
                s.z = (bottom + thickness + length) / 2.0;
                // A set screw's clearance for its nut stays a layer under the collar's top. On a
                // steep profile (sides under 45°) it is pointed (a flat-topped one reads as a 90°
                // overhang where its roof meets the collar's side), its point rising r / sin(lean):
                // the screw comes down as far as that needs, while all of the hole stays over the
                // bottom (0.38 mm on a 24 mm adaptor on 0.28 mm layers). Where even that is not
                // enough, a collar left at 0 grows by what is missing, to whole layers; a typed one
                // keeps its length, and the reply says by how much the hole rises too high.
                let lean = hole_lean(ctx);
                if nut && style != Style::Clamp {
                    let clear = hardware::compensated(size.clearance(Clearance::Medium), pr.hole_comp) / 2.0;
                    let steep = lean < std::f64::consts::FRAC_PI_4 - 1e-9;
                    let tip = if steep || clear < 2.5 { Tip::Pointed } else { Tip::Truncated };
                    let rise = teardrop_top_leaning(clear, tip, pr.layer / 2.0, lean);
                    let fits = |length: f64| thickness + length - pr.layer - rise;
                    if fits(length) < s.z - 1e-9 {
                        let short = bottom + clear - fits(length);
                        if short > 1e-9 {
                            let need = ctx.layers(length + short);
                            if p.num("collar") > 0.0 {
                                let top = thickness + length;
                                let over = bottom + clear + rise - top;
                                let how = if over > 1e-9 { format!("rises {over:.2} mm through the collar's top") } else { format!("comes within {:.2} mm of the collar's top, under a layer ({} mm)", -over, pr.layer) };
                                plan.warnings.push(format!("collar is {length} mm: the set screw's clearance for its nut, its top leaning {:.1}°, {how}; a collar of {need} mm keeps it a layer under", lean.to_degrees()));
                            } else {
                                length = need;
                                plan.collar = Some((radius, length, cone));
                                s.z = (bottom + thickness + length) / 2.0;
                            }
                        }
                        let lowest = bottom + clear;
                        let at = if fits(length) >= lowest { (fits(length) * 1e6).floor() / 1e6 } else { lowest };
                        if at < s.z {
                            s.drop = s.z - at;
                            s.z = at;
                            plan.warnings.push(format!(
                                "the set screw sits {:.2} mm under the collar's middle, at {:.2} mm from the hex's end: its nut's clearance hole, its top leaning {:.1}° for the printer's overhang limit, stays a layer under the collar's top",
                                s.drop,
                                s.z,
                                lean.to_degrees()
                            ));
                        }
                    }
                }
            }
            bore.check(&BORE, radius)?;
            // Wherever the bore shares a height with the hex, the hex's flats must leave it a wall
            // too: a clamp's or a set screw's bore runs through the hex, and an adaptor's comes down
            // to the floor over its wheel screw, inside the hex when the hex is thicker than that.
            let from = wheel.map_or(0.0, |(_, hole, depth)| depth + hole / 2.0 + 1.0);
            if from < thickness {
                let runs = if wheel.is_some() { format!("which the shaft's bore comes down into, to {from:.2} mm from the hex's end: a hex at most that thick keeps it out, or a smaller shaft fits") } else { "which the bore runs through".into() };
                bore.check(&BORE, af / 2.0).map_err(|e| match e {
                    Failure::Input(field, why) => Failure::Input(field, format!("{why} at the {af} mm hex's flats, {runs}")),
                    other => other,
                })?;
            }
        }
    }
    plan.bore = bore;
    // The hex prints on the flat ring between its foot's chamfer and its hole's: a hole that
    // leaves none would take the print face onto a chamfer.
    let ce = ctx.bed_chamfer();
    if plan.print_point(ce).is_none() {
        let (field, what) = if style == Style::Adaptor { ("hex", "is too small for its wheel screw's hole") } else { ("bore", "is too large") };
        let mouth = 2.0 * plan.mouth_reach(ce);
        return Err(Failure::Input(field, format!("{what}: the hole's mouth on the bed is {mouth:.2} mm across with its {ce} mm chamfer, and leaves the {af} mm hex's foot ({:.2} across its flats) no flat ring to print on", af - 2.0 * ce)));
    }
    Ok(plan)
}

/// The hub's loads against its layers ([`omicore::grain`]): it prints on the hex's end, the axis
/// vertical, so its bore, seats and pockets stand in whole lines, the torque the shaft gives it at
/// the top (the pin's slot, the collar's screw) crosses the layers down to the hex's flats, and a
/// screw across the collar lies in them.
fn hub_grain(plan: &HubPlan, ctx: &Ctx) -> Grain {
    let mut g = ctx.grain("on the hex's end, the axis vertical");
    let reach = plan.bore.reach();
    match plan.style {
        Style::Free => {
            g = match plan.bearing {
                Some(_) => g.load(grain::hoop("the bearings' seats, loaded through the bearings by the wheel", grain::Z)).load(grain::press("the lip between the seats, pressed along the axle", grain::Z)),
                None => g.load(grain::hoop("the bore, turning on its axle under the wheel's load", grain::Z)),
            };
            return g.load(grain::press("the hex's flats, pressed by the wheel's pocket", grain::X));
        }
        Style::Pinned => {
            // From the pin's slot at the top down to the flats in the wheel's pocket, through the hex.
            g = g.load(ctx.hub_twist(grain::twist("the hex, carrying the axle's torque from the pin's slot down to its flats", grain::Z), reach, plan.hex.af / 2.0, plan.shaft));
            g = g.load(grain::press("the slot's walls, pressed by the axle's pin", grain::X));
        }
        Style::Clamp => {
            // The jaws grip the shaft, and the slit collar carries its torque down to the cone as
            // an open ring; the slit stops at the cone's top, so the cone's neck, just inside the
            // hex's flats, carries it on into the hex as a closed one. (Through the neck too, the
            // slit would leave it 0.2 to 0.3 of a printed shaft at 1/16: see the tests.)
            let collar = plan.collar.map_or(plan.hex.af / 2.0, |c| c.0);
            g = g.load(ctx.slit_twist(grain::twist("the collar, carrying the shaft's torque from its jaws down to the cone", grain::Z), reach, collar, SLIT, plan.shaft));
            g = g.load(ctx.hub_twist(grain::twist("the cone's neck under the slit, carrying it on into the hex", grain::Z), reach, plan.hex.af / 2.0 - CONE_INSET, plan.shaft));
        }
        Style::SetScrew => {
            // From the screw in the collar down through the cone's neck, just inside the hex's flats.
            g = g.load(ctx.hub_twist(grain::twist("the collar, carrying the shaft's torque from its screw down to the hex", grain::Z), reach, plan.hex.af / 2.0 - CONE_INSET, plan.shaft));
        }
        Style::Adaptor => {
            // Down the collar round the shaft's bore to its floor, then through the cone's neck
            // round the wheel screw's hole, or round the bore where that comes down into the hex.
            let neck = plan.hex.af / 2.0 - CONE_INSET;
            let (inner, from) = plan.wheel_screw.map_or((reach, 0.0), |(_, hole, depth)| (hole / 2.0, depth + hole / 2.0 + 1.0));
            let inner = if from < plan.thickness { reach } else { inner };
            let collar = plan.collar.map_or(neck, |c| c.0);
            g = g.load(ctx.hub_twist(grain::twist("the collar round the shaft, carrying its torque from the screw down to the floor", grain::Z), reach, collar, plan.shaft));
            g = g.load(ctx.hub_twist(grain::twist("the neck between the collar and the hex", grain::Z), inner, neck, plan.shaft));
        }
    }
    g = g.load(grain::hoop("the bore, wedged open by its shaft", grain::Z));
    if let Some(sc) = plan.screw {
        if plan.style == Style::Clamp {
            g = g.load(grain::bend("the jaws, squeezed together by the screw", grain::X));
        }
        g = g.load(match (plan.style, sc.nut) {
            (Style::Clamp, true) => grain::press("the nut's pocket, pulled by the clamp screw", grain::Y),
            (Style::Clamp, false) => grain::thread("the clamp screw's thread, cut in the jaw", grain::Y),
            (_, true) => grain::press("the set screw's nut in its slot, pulled as the screw bears on the shaft", grain::Y),
            (_, false) => grain::thread("the set screw's thread, cut in the collar", grain::Y),
        });
    }
    if plan.wheel_screw.is_some() {
        g = g.load(grain::thread("the wheel screw's thread, in the hex's end", grain::Z));
    }
    g.load(grain::press("the hex's flats, pressed by the wheel's pocket", grain::X))
}

/// A pin printed lying on its side: a circle with flats top and bottom (0.8 of its radius from
/// its axis), its bottom flat at z = 0, drawn across X.
fn pin_section(d: f64) -> Vec<Piece> {
    pin_section_at(d, 0.8)
}

/// A pin printed lying on its side, its flats `flat` of its radius from its axis: at 0.7 or less,
/// the round left under it leans at most 45° from vertical where it meets the bottom flat. A
/// track's printed pins take 0.7.
pub(crate) fn pin_section_at(d: f64, flat: f64) -> Vec<Piece> {
    let r = d / 2.0;
    let f = flat * r;
    let x = (r * r - f * f).sqrt();
    let c = [0.0, f];
    vec![
        Piece::Line(vec![[-x, 0.0], [x, 0.0]]),
        Piece::Arc { c, a: [x, 0.0], b: [x, 2.0 * f] },
        Piece::Line(vec![[x, 2.0 * f], [-x, 2.0 * f]]),
        Piece::Arc { c, a: [-x, 2.0 * f], b: [-x, 0.0] },
    ]
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let pr = &ctx.printer;
    let ce = ctx.bed_chamfer();
    let (af, t) = (plan.hex.af, plan.thickness);
    let label = match plan.style {
        Style::Pinned => "Hex hub",
        Style::Clamp => "Clamping hub",
        Style::SetScrew => "Set-screw hub",
        Style::Adaptor => "Wheel adaptor",
        Style::Free => "Free hub",
    };
    let stem = format!("{label} {} x {}", short(af), short(t));
    let pin_stem = plan.pin.map(|(d, l, ..)| format!("Hub pin {} x {}", short(d), short(l)));
    let mut stems = vec![stem.clone()];
    if let (Some(s), Some((.., true))) = (&pin_stem, plan.pin) {
        stems.push(s.clone());
    }
    let mut run = Run::start(host, &stems, p.choice("plane"))?.previewing(ctx.preview);
    run.progress(0.1, "hub");
    let (hub, name) = run.part(&stem)?;
    // What the hex's first layers have round their hole, and the hole the hex goes on with: the
    // bore through, or nothing where the hub is bored from its ends.
    let through: Vec<Piece> = match (plan.style, plan.bearing) {
        (Style::Adaptor, _) | (_, Some(_)) => Vec::new(),
        _ => plan.bore.outline([0.0, 0.0], PI),
    };
    // The hex's foot: its outline smaller by the chamfer, rising at 45° to full size; and the
    // hole's mouth on the bed, round (a tapered extrude takes no corner where an arc meets a
    // line), its chamfer wider, narrowing to the hole as the foot rises. Then the hex.
    // A hexagon or square bore opens as itself, larger by the chamfer: a round mouth narrows to a
    // circle round the bore's corners, under which the hex's first layer over the bore's flats
    // hung flat beside the chamfer, an overhang the print check reads at 90° where the chamfer
    // is past the limit (0.28 mm layers, a 35° limit). All lines, it tapers to the bore exactly.
    let mut foot_pieces = foot(af, plan.mouth(), ce);
    if plan.polygon_mouth() {
        foot_pieces.truncate(1);
        foot_pieces.extend(Bore { size: plan.bore.size + 2.0 * ce, ..plan.bore }.outline([0.0, 0.0], PI));
    }
    let s = run.sketch(&Sketch::of(format!("{name} foot profile"), Plane::Across(0.0), &foot_pieces))?;
    let body = run.feature("solid.extrude", json!({"sketch": s, "distance": round(ce), "taper": "45 deg", "operation": "new", "name": format!("{name} foot"), "body_name": name}))?;
    let mut hex_pieces = vec![closed(&tidy(&hexagon(af, [0.0, 0.0])))];
    hex_pieces.extend(through.iter().cloned());
    let s = run.sketch(&Sketch::of(format!("{name} profile"), Plane::Across(ce), &hex_pieces))?;
    run.feature("solid.extrude", json!({"sketch": s, "distance": round(t - ce), "operation": "join", "targets": [body], "name": name}))?;
    let cut = |run: &mut Run, label: &str, plane: Plane, pieces: &[Piece], distance: f64, extra: Value| -> Result<(), Failure> {
        let feature = format!("{name} {label}");
        let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), plane, pieces))?;
        let mut args = json!({"sketch": sketch, "distance": round(distance), "operation": "cut", "targets": [body], "name": feature});
        if let (Some(a), Value::Object(e)) = (args.as_object_mut(), extra) {
            a.extend(e);
        }
        run.feature("solid.extrude", args)?;
        Ok(())
    };
    let mut out = json!({
        "style": p.choice("style"),
        "hex_mm": af,
        "thickness_mm": t,
        "shaft_mm": plan.shaft,
        "bore": plan.bore.describe(),
        "settings": ctx.describe(),
    });
    let mut hardware: Vec<String> = Vec::new();
    // The collar, on the cone that carries it out from the hex's flats, and the screw across it.
    if let Some((radius, length, cone)) = plan.collar {
        run.progress(0.3, "collar");
        // The cone: a circle just inside the hex's flats on its top, tapered out to the collar.
        // The bore through the hex goes on through it, cut after (a taper would narrow it too).
        let s = run.sketch(&Sketch::of(format!("{name} collar cone profile"), Plane::Across(t), &[Piece::Circle { c: [0.0, 0.0], r: round(af / 2.0 - CONE_INSET) }]))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(cone), "taper": format!("{} deg", round(ctx.lean().to_degrees())), "operation": "join", "targets": [body], "name": format!("{name} collar cone")}))?;
        if !through.is_empty() {
            cut(&mut run, "collar cone bore", Plane::Across(t), &through, cone + 0.5, json!({}))?;
        }
        let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r: radius }];
        if plan.style != Style::Adaptor {
            pieces.extend(through.iter().cloned());
        }
        let s = run.sketch(&Sketch::of(format!("{name} collar profile"), Plane::Across(t + cone), &pieces))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(length - cone), "operation": "join", "targets": [body], "name": format!("{name} collar")}))?;
        out["collar_mm"] = json!({"diameter": round(2.0 * radius), "length": length, "cone": round(cone)});
    }
    if let Some(sc) = plan.screw {
        let (radius, length, _) = plan.collar.unwrap_or((af, t, 0.0));
        let size = sc.size;
        let d = size.diameter();
        let clear = hardware::compensated(size.clearance(Clearance::Medium), pr.hole_comp) / 2.0;
        let pilot = hardware::machine_screw_cad_hole(size, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(d) / 2.0;
        let tip = |r: f64| if r < 2.5 { Tip::Pointed } else { Tip::Truncated };
        // Teardrops whose sides lean 45°, or a quarter degree inside the printer's overhang limit
        // when that is less (36.6° on 0.28 mm layers), where a 45° side and the flat it holds
        // overhang: a flat side at the limit itself reads past it by a hair once meshed (36.9°
        // against 36.87° on a 17 mm hex's M4 pilot).
        let lean = hole_lean(ctx);
        let tear = |r: f64, at: P| -> Vec<Piece> { omicore::outline::moved(&teardrop_leaning(r, tip(r), pr.layer / 2.0, lean), omicore::outline::Move::at(0.0, at)) };
        // A screw's clearance teardrop that goes on into a wider void (its head's counterbore, its
        // nut's pocket) whose roof is `roof` over its centre: pointed where its tip stays under
        // that roof, else flat at its top, so that it never notches the roof into two shelves each
        // held on one side (on steep profiles, where the pointed tip rises r / sin(lean)).
        let tear_under = |r: f64, at: P, roof: Option<f64>| -> Vec<Piece> {
            let tip = match (tip(r), roof) {
                (Tip::Pointed, Some(roof)) if teardrop_top_leaning(r, Tip::Pointed, pr.layer / 2.0, lean) > roof - 1e-9 => Tip::Truncated,
                (tip, _) => tip,
            };
            omicore::outline::moved(&teardrop_leaning(r, tip, pr.layer / 2.0, lean), omicore::outline::Move::at(0.0, at))
        };
        // A set screw's clearance, out through the collar's side: on a steep profile (sides under
        // 45°) pointed wherever its point stays a layer under the collar's top, not flat-topped.
        // The flat roof meets the collar's round side in an edge SolidCraft meshes up to 0.013 mm
        // off the roof's plane, a facet leaning 52.8° that the print check joins to the roof and
        // reads as a 90° overhang (a 24 mm hex's M5 on 0.28 mm layers); a point has no such edge.
        // At 45° the hole is as main drew it.
        let tear_out = |r: f64, at: P, roof: f64| -> Vec<Piece> {
            let tip = match tip(r) {
                Tip::Truncated if lean < std::f64::consts::FRAC_PI_4 - 1e-9 && teardrop_top_leaning(r, Tip::Pointed, pr.layer / 2.0, lean) <= roof + 1e-9 => Tip::Pointed,
                tip => tip,
            };
            omicore::outline::moved(&teardrop_leaning(r, tip, pr.layer / 2.0, lean), omicore::outline::Move::at(0.0, at))
        };
        let nut = Nut::Iso4032.dims(size).unwrap_or(hardware::NutDims { across_flats: 2.0 * d, height: 0.8 * d });
        if plan.style == Style::Clamp {
            // The slit, from the bore out through the collar along +X, down to the cone's top: the
            // cone's neck, where the torque crosses the layers into the hex, stays a closed ring
            // (an open one there carries a fraction of it; [`hub_grain`]).
            let cone = plan.collar.map_or(0.0, |c| c.2);
            let rect = [[0.0, -SLIT / 2.0], [radius + 1.0, -SLIT / 2.0], [radius + 1.0, SLIT / 2.0], [0.0, SLIT / 2.0]];
            cut(&mut run, "slit", Plane::Across(t + cone), &[closed(&tidy(&rect))], length - cone + 0.5, json!({}))?;
            // The screw along Y at x: clear through the +Y jaw, its head's counterbore from the
            // collar's side; in the -Y jaw a nut's pocket, or the thread.
            let x = sc.x;
            let side = (radius * radius - x * x).sqrt();
            let head = hardware::counterbore(size, Head::Iso4762).unwrap_or(hardware::Counterbore { diameter: 2.0 * d, depth: d });
            let jaw = side - SLIT / 2.0;
            let sink = (jaw - 1.5 * d).max(0.0);
            let head_r = hardware::compensated(head.diameter, pr.hole_comp) / 2.0;
            let head_roof = (sink > 0.0).then(|| teardrop_top_leaning(head_r, tip(head_r), pr.layer / 2.0, lean));
            cut(&mut run, "screw hole", Plane::Facing(PI / 2.0, radius + 0.5), &tear_under(clear, [-x, sc.z], head_roof), radius + 0.5 + SLIT, json!({"direction": "negative"}))?;
            if sink > 0.0 {
                cut(&mut run, "screw head", Plane::Facing(PI / 2.0, radius + 0.5), &tear(head_r, [-x, sc.z]), radius + 0.5 - side + sink, json!({"direction": "negative"}))?;
            }
            if sc.nut {
                let pocket = hardware::pocket_width(nut.across_flats, NutEntry::Face) + pr.hole_comp;
                let depth = hardware::pocket_depth(nut.height, 0.0) + 0.0;
                cut(&mut run, "nut pocket", Plane::Facing(-PI / 2.0, radius + 0.5), &omicore::outline::moved(&flat_top_hex(pocket), omicore::outline::Move::at(0.0, [x, sc.z])), radius + 0.5 - side + depth, json!({"direction": "negative"}))?;
                // The pocket's flat top lies half its width over the screw's axis.
                cut(&mut run, "screw clearance", Plane::Axial, &tear_under(clear, [x, sc.z], Some(pocket / 2.0)), radius + 0.5, json!({}))?;
                hardware.push(format!("1 × {} hex nut (ISO 4032)", size.name()));
            } else {
                // The thread, round (a teardrop would leave the screw nothing to cut at its top).
                cut(&mut run, "screw thread", Plane::Axial, &[Piece::Circle { c: [x, sc.z], r: round(pilot) }], radius + 0.5, json!({}))?;
            }
            let screw = (2.0 * side + if sc.nut { 0.0 } else { -1.0 } - sink).max(2.0 * d);
            let l = [6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0, 25.0, 30.0].into_iter().find(|l| *l >= screw - 1e-9).unwrap_or(30.0);
            hardware.push(format!("1 × {} × {l} socket head screw (ISO 4762)", size.name()));
            out["screw"] = json!({"size": size.name(), "length_mm": l, "holds_in": if sc.nut { "nut" } else { "the print" }});
        } else {
            // A set screw along -Y into the bore; its nut in a slot from the collar's top.
            let from = radius + 0.5;
            // The bore is drawn turned half a turn, so its flat faces -Y, where the screw comes from.
            // The hole runs 0.3 mm past where the bore's edge meets it across its whole width, not
            // only at its middle: a round bore curves away beside the hole, and a hole that stops
            // 0.3 mm past its nearest point left a crescent of skin each side (0.02 mm thick where
            // it was read, 0.14 at its widest, on a 24 mm hex's M5 into a 12 mm bore).
            let into = |r: f64| from - set_screw_reach(&plan.bore, r) + 0.3;
            if sc.nut {
                cut(&mut run, "set screw hole", Plane::Facing(-PI / 2.0, from), &tear_out(clear, [0.0, sc.z], plan.height() - sc.z - pr.layer), into(clear), json!({"direction": "negative"}))?;
                let (w, th) = nut_slot(size, pr.hole_comp);
                let y = plan.bore.reach() + 0.8 + th / 2.0;
                let bottom = sc.z - w / 2.0;
                let rect = [[-w / 2.0, -y - th / 2.0], [w / 2.0, -y - th / 2.0], [w / 2.0, -y + th / 2.0], [-w / 2.0, -y + th / 2.0]];
                cut(&mut run, "nut slot", Plane::Across(bottom), &[closed(&tidy(&rect))], t + length - bottom + 0.5, json!({}))?;
                hardware.push(format!("1 × {} hex nut (ISO 4032)", size.name()));
            } else {
                cut(&mut run, "set screw thread", Plane::Facing(-PI / 2.0, from), &[Piece::Circle { c: [0.0, sc.z], r: round(pilot) }], into(round(pilot)), json!({"direction": "negative"}))?;
            }
            let l = [3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0].into_iter().find(|l| *l >= radius - plan.shaft / 2.0 - 0.5).unwrap_or(12.0);
            hardware.push(format!("1 × {} × {l} set screw, cup point (ISO 4029)", size.name()));
            out["set_screw"] = json!({"size": size.name(), "length_mm": l, "holds_in": if sc.nut { "nut" } else { "the print" }});
            if sc.drop > 0.0 {
                out["set_screw"]["drop_mm"] = json!(round(sc.drop));
            }
        }
    }
    // An adaptor is bored from its ends: the shaft from the collar's top, the wheel's screw from the
    // hex's end, which ends in a 90° cone (it faces the bed).
    if let Some((ws, hole, depth)) = plan.wheel_screw {
        let top = plan.height();
        let floor = depth + hole / 2.0 + 1.0;
        cut(&mut run, "shaft bore", Plane::Across(floor), &plan.bore.outline([0.0, 0.0], PI), top - floor + 0.5, json!({}))?;
        cut(&mut run, "wheel screw", Plane::Across(ce), &[Piece::Circle { c: [0.0, 0.0], r: round(hole / 2.0) }], depth - ce, json!({}))?;
        // The cone leans as the collar's does: 45°, or the overhang limit when that is less; where
        // that steeper cone would leave less floor under the bore than two layers, 0.6 mm at
        // least, it stops there, a small flat roof (main's 45° cone left 1.05 mm).
        let lean = ctx.lean();
        let floor_least = (2.0 * pr.layer).max(0.6);
        let cone = if lean < std::f64::consts::FRAC_PI_4 { round(((hole / 2.0 - 0.05) / lean.tan()).min(floor - depth - floor_least)) } else { round(hole / 2.0 - 0.05) };
        cut(&mut run, "wheel screw end", Plane::Across(depth), &[Piece::Circle { c: [0.0, 0.0], r: round(hole / 2.0) }], cone, json!({"taper": format!("-{} deg", round(lean.min(std::f64::consts::FRAC_PI_4).to_degrees()))}))?;
        let WheelLength { length: l, hub, engaged } = plan.wheel_length.unwrap_or(WheelLength { length: depth, hub: 0.0, engaged: depth });
        hardware.push(format!("1 × {} × {l} socket head screw (ISO 4762) through the wheel's centre: its washer and {} mm hub, then {} mm into the hex", ws.name(), short(hub), short(engaged)));
        // Under its head, a washer that spans the wheel's centre hole: the axle's clearance hole
        // for the hex's wheel nut, which a plain washer falls through on the larger hexes.
        let centre = plan.hex.axle_hole;
        let (inside, outside, kind, _) = washer(ws, centre);
        let what = if kind == "fender washer" { kind.to_string() } else { format!("washer ({kind})") };
        hardware.push(format!("1 × {} {what}, {} × {} mm, under its head: it spans the wheel's {} mm centre hole, the clearance for an {} axle", ws.name(), short(inside), short(outside), short(centre), plan.hex.nut));
        out["wheel_screw"] = json!({
            "size": ws.name(), "length_mm": l, "wheel_hub_mm": round(hub), "thread_engaged_mm": round(engaged), "thread_depth_mm": round(depth), "shaft_bore_depth_mm": round(top - floor),
            "washer": {"inside_mm": inside, "outside_mm": outside, "kind": kind, "spans_mm": centre},
        });
    }
    // The pin's slot across the hex's top, along Y.
    if let Some((_, _, slot, depth, _)) = plan.pin {
        let long = af;
        let rect = [[-slot / 2.0, -long], [slot / 2.0, -long], [slot / 2.0, long], [-slot / 2.0, long]];
        cut(&mut run, "pin slot", Plane::Across(t - depth), &[closed(&tidy(&rect))], depth + 0.5, json!({}))?;
    }
    // Bearings' seats at both faces. The lower one's roof is on the layer boundary nearest the
    // bearing's width, so the bearing pressed home stands at most half a layer proud of the hex's
    // end or sunk in it (0.1 mm on 0.2 mm layers, where rounding up left it a whole layer sunk), and no
    // sliver of a layer is left under the roof. It is bridged by a hanging hole from there, and
    // the hole goes on round from the bridges' top to the upper seat: the hex itself is drawn with
    // no hole through.
    if let Some((b, seat, hole)) = plan.bearing {
        let w = b.width_shielded;
        let roof = ctx.layers(w - pr.layer / 2.0);
        let upper = t - w;
        cut(&mut run, "lower seat", Plane::Across(ce), &[Piece::Circle { c: [0.0, 0.0], r: round(seat / 2.0) }], roof - ce, json!({}))?;
        cut(&mut run, "upper seat", Plane::Across(upper), &[Piece::Circle { c: [0.0, 0.0], r: round(seat / 2.0) }], w + 0.5, json!({}))?;
        let mut from = roof;
        if !ctx.preview {
            for (k, layer) in hanging_hole([0.0, 0.0], hole / 2.0, &Void::Circle { c: [0.0, 0.0], r: seat / 2.0 }, roof, pr.layer).iter().enumerate() {
                if !layer.outline.is_empty() && layer.z.0 < upper - 1e-9 {
                    // A layer that would leave less than a layer under the upper seat goes on up
                    // into it: else a sliver that thin is left round the next one (0.14 mm on 0.28
                    // mm layers under a 12 mm hex's MR85 seats), too thin to print.
                    let last = upper - layer.z.1 < pr.layer - 1e-9;
                    let top = if last { upper.max(layer.z.1) } else { layer.z.1 };
                    cut(&mut run, &format!("seat bridge {}", k + 1), Plane::Across(layer.z.0), &layer.outline, top - layer.z.0, json!({}))?;
                    from = top;
                    if last {
                        break;
                    }
                }
            }
        }
        if from < upper - 1e-9 {
            cut(&mut run, "axle hole", Plane::Across(from), &[Piece::Circle { c: [0.0, 0.0], r: round(hole / 2.0) }], upper - from + 0.5, json!({}))?;
        }
        hardware.push(format!("2 × bearing {} ({} × {} × {}, shielded)", b.name, b.bore, b.outer, w));
        out["bearings"] = json!({"bearing": b.name, "seat_mm": round(seat), "note": "press them in, one at each face"});
    }
    // On the foot's flat ring, where it is widest: the plan made sure there is one.
    if let Some((at, _)) = plan.print_point(ce) {
        run.print_face([round(at[0]), round(at[1]), 0.0])?;
    }
    run.layers(hub_grain(&plan, ctx));
    let mut bodies = vec![run.body()];
    // The printed pin, lying in its slot.
    if let (Some((d, l, slot, depth, true)), Some(pin_stem)) = (plan.pin, &pin_stem) {
        run.progress(0.7, "pin");
        let (pin, pin_name) = run.part(pin_stem)?;
        let s = run.sketch(&Sketch::of(format!("{pin_name} section"), Plane::Facing(0.0, -l / 2.0), &pin_section(d)))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(l), "operation": "new", "name": pin_name, "body_name": pin_name}))?;
        run.print_face([0.0, 0.0, 0.0])?;
        run.layers(ctx.grain("lying on its flat").load(grain::shear("the pin, sheared in the slot by the drive torque", grain::X)));
        bodies.push(run.body());
        // Across Y, resting on the slot's floor.
        let _ = slot;
        run.place(pin, Place::about_z(PI / 2.0).then(&Place::shift([0.0, 0.0, t - depth])));
        if p.flag("joints") && !ctx.preview {
            run.fixed_on(pin, hub);
        }
        out["pin"] = json!({"part": pin_name, "diameter_mm": d, "length_mm": l, "print": "lying on its flat; PETG or nylon. A steel pin is stronger"});
    } else if let Some((d, l, ..)) = plan.pin {
        hardware.push(format!("1 × steel pin Ø{d} × {l}"));
        out["pin"] = json!({"steel": true, "diameter_mm": d, "length_mm": l});
    }
    if let Some((_, _, slot, depth, _)) = plan.pin {
        out["pin_slot_mm"] = json!({"width": round(slot), "depth": depth});
    }
    if !hardware.is_empty() {
        out["hardware"] = json!(hardware);
    }
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    out["print"] = json!({
        "orientation": "flat on the hex's end, the axis vertical: holes across it are teardrops, nuts lie with a flat on top",
        "material": "PETG, nylon or PC: a hub carries the wheel's torque",
        "settings": "4 walls, 50 % infill or more",
    });
    run.finish(&mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!("the pin is held in its slot by a rigid joint: move the hub and the pin goes with it");
    }
    warn(&mut out, &plan.warnings);
    Ok(out)
}
