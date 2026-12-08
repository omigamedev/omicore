//! The bearing: printed bushings, roller and ball bearings printed in place, thrust washers, and
//! seats for the bought bearings of omicore's table; each in a pillow block, a flange or an
//! insert, with mounting holes on the building-block grid.
//!
//! Everything prints standing on its end face, the axis vertical: the rollers stand on the bed,
//! held in the races by a 45° ridge round their middle; printed balls stand on a flat where their
//! round leans 45°, in round grooves that close under them and lips over them; a bought bearing's
//! pocket opens upwards onto its backing lip.
//! A pillow block prints on its side face for the same reason, its mounting holes teardrops.

use super::{bore_fields, bore_of, check_flat, circle, extrude, place_fields, readme, revolve, revolve_pieces, round, scaled, shape_key, short, tidy, warn, BoreKeys, Ctx, Op};
use crate::{Failure, Host};
use omicore::bore::Bore;
use omicore::grain::{self, Grain};
use omicore::grid::{grid_field, Grid};
use omicore::hardware::{self, Bearing, Clearance, Size, BEARINGS};
use omicore::kit::{teardrop, Tip};
use omicore::model::{Place, Run};
use omicore::outline::{moved, polar, polygon, Move, Piece, P};
use omicore::schema::{choice, flag, num, opt, Entry, Opt, Params, When};
use omicore::sketch::Plane;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, SQRT_2};

const KINDS: [Opt; 5] = [
    opt("roller", "Roller bearing, printed in place").tip("Races and rollers printed together, each roller held by a 45° ridge in grooves: break it free and it turns").image("pictures/bearing-roller.png"),
    opt("ball", "Ball bearing, printed in place").tip("Races and balls printed together, each ball on a flat where it leans 45°, in round grooves that hold it in above and below: low, and larger round a shaft than rollers, its balls large against the gap").image("pictures/bearing-ball.png"),
    opt("bushing", "Plain bushing").tip("A sleeve the shaft turns in with a sliding fit: for slow pivots").image("pictures/bearing-bushing.png"),
    opt("thrust", "Thrust washer").tip("A flat washer between a turning part and a fixed one, taking the push along the shaft").image("pictures/bearing-thrust.png"),
    opt("seat", "Seat for a bought bearing").tip("A pocket a catalogue bearing presses into, on a backing lip: for motor-speed shafts").image("pictures/bearing-seat.png"),
];

const HOUSINGS: [Opt; 4] = [
    opt("none", "None").tip("The bearing alone; a seat on its own is an insert").image("pictures/housing-none.png"),
    opt("pillow", "Pillow block").tip("A block on a base with two grid holes: holds a shaft parallel to a plate").image("pictures/housing-pillow.png"),
    opt("flange", "Flange").tip("A plate square to the shaft with 2, 3 or 4 bolts: holds a shaft through a wall").image("pictures/housing-flange.png"),
    opt("insert", "Insert").tip("A plain ring to press into a case or a gearbox").image("pictures/housing-insert.png"),
];

const BOLTS: [Opt; 3] = [opt("2", "2"), opt("3", "3 (on a circle, off the grid)"), opt("4", "4")];

pub(crate) const BORE: BoreKeys = BoreKeys { size: "bore", shape: "bore_shape", flat: "bore_flat" };

/// The catalogue's bearings (omicore's table), each with its sizes: d × D × B, open (shielded).
/// An adaptor's bearing sleeve offers them too.
pub(crate) const BEARING_OPTS: [Opt; 18] = [
    opt("MR63", "MR63").tip("3 × 6 × 2 (2.5 shielded)"),
    opt("683", "683").tip("3 × 7 × 2 (3)"),
    opt("MR74", "MR74").tip("4 × 7 × 2 (2.5)"),
    opt("MR85", "MR85").tip("5 × 8 × 2 (2.5)"),
    opt("MR105", "MR105").tip("5 × 10 × 3 (4): the 1/10 car's wheel and gearbox bearing"),
    opt("MR115", "MR115").tip("5 × 11 × 4"),
    opt("MR128", "MR128").tip("8 × 12 × 2.5 (3.5)"),
    opt("623", "623").tip("3 × 10 × 4"),
    opt("624", "624").tip("4 × 13 × 5"),
    opt("684", "684").tip("4 × 9 × 2.5 (4)"),
    opt("686", "686").tip("6 × 13 × 3.5 (5)"),
    opt("688", "688").tip("8 × 16 × 4 (5)"),
    opt("608", "608").tip("8 × 22 × 7: the skateboard bearing"),
    opt("6700", "6700").tip("10 × 15 × 3 (4)"),
    opt("6701", "6701").tip("12 × 18 × 4"),
    opt("6800", "6800").tip("10 × 19 × 5"),
    opt("6802", "6802").tip("15 × 24 × 5"),
    opt("6900", "6900").tip("10 × 22 × 6"),
];

pub fn entry() -> Entry {
    let printed = When::NoneOf("kind", &["seat"]);
    let mut f = vec![
        choice("kind", "Kind", "roller", &KINDS).help("A bearing printed in place, a bushing or washer, or a seat for a bearing you buy").link(readme::BEARINGS).section("Bearing"),
        choice("bearing", "Bought bearing", "MR105", &BEARING_OPTS)
            .help("The catalogue bearing the seat takes: its pocket is its outside Ø with the hole compensation and the printer's press fit, its lip under the outer race")
            .when(When::Is("kind", "seat")),
        flag("shielded", "Shielded (ZZ or 2RS)", true).help("A shielded bearing is wider than an open one in most small sizes: the pocket takes its width").when(When::Is("kind", "seat")),
        num("outside", "Outside Ø (mm, 0 = from the scale)", 0.0, 0.0, 150.0)
            .help("The bearing's or washer's outside diameter, in mm. 0: 22 at 1/10, scaled, and at least the bore and 8; a printed ball bearing as large as holds its balls in at the gap, 30.5 round a 6 mm shaft at 0.4")
            .when(printed.clone()),
        num("width", "Width (mm, 0 = from the scale)", 0.0, 0.0, 40.0)
            .help("Along the shaft, in mm: a washer's thickness. 0: 7 at 1/10 scaled (a washer 1.5); a ball bearing is as wide as its balls need")
            .when(printed.clone()),
        num("rollers", "Rollers or balls (0 = as many as fit)", 0.0, 0.0, 32.0).help("How many rolling elements: as many as fit round the races when 0. 6 to 32").when(When::NoneOf("kind", &["bushing", "thrust", "seat"])),
        num("gap", "Print-in-place gap (mm, 0 = from the printer)", 0.0, 0.0, 0.6)
            .help("The gap between the races and the rollers or balls, in mm: the printer profile's when 0. 0.2 to 0.6; a roller's 45° faces get √2 of it radially, a ball has it all round")
            .link(readme::PRINTING)
            .when(When::NoneOf("kind", &["bushing", "thrust", "seat"])),
    ];
    f.extend(bore_fields(BORE, "Shaft (mm, 0 = from the scale)", "The shaft it carries, in mm: its diameter, or across its flats. A printed bearing's inner race takes its shape; a bushing and a washer turn on its round. 0: 6 at 1/10, scaled", "round").into_iter().enumerate().map(|(i, x)| {
        let x = if x.key == BORE.flat { x.when(printed.clone().and(super::flat_shown(BORE))) } else { x.when(printed.clone()) };
        if i == 0 {
            x.section("Shaft")
        } else {
            x
        }
    }));
    f.extend([
        choice("housing", "Housing", "none", &HOUSINGS).help("What holds the bearing: a pillow block, a flange, an insert, or nothing").link(readme::HOUSINGS).when(When::NoneOf("kind", &["thrust"])).section("Housing"),
        choice("bolts", "Bolts", "4", &BOLTS).help("The flange's bolts: 2 or 4 on the grid, 3 on a circle").when(When::All(vec![When::Is("housing", "flange"), When::NoneOf("kind", &["thrust"])])),
        grid_field().when(When::All(vec![When::OneOf("housing", &["pillow", "flange"]), When::NoneOf("kind", &["thrust"])])),
    ]);
    f.extend(place_fields(Some((
        "Joints: the inner race turns",
        "A printed bearing's inner race turns on its outer race, and the rollers or balls go round at their own speed, linked to it. Clear it to place them only",
    ))));
    super::entry("bearing", "Bearing", "Bearing", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Roller,
    Ball,
    Bushing,
    Thrust,
    Seat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Housing {
    None,
    Pillow,
    Flange,
    Insert,
}

/// The rolling elements of a printed bearing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rolling {
    /// Their circle's radius, each element's radius at its waist (a roller) or its ball's radius.
    pub pitch: f64,
    pub radius: f64,
    /// A roller's ridge, out from its waist; a ball's centre's height.
    pub ridge: f64,
    pub centre: f64,
    pub count: u32,
    /// A roller's gap measured radially at its 45° faces (√2 of the gap square to them); a ball's,
    /// square to its round.
    pub gap: f64,
}

impl Rolling {
    /// Where a ball's grooves, the gap off its round, meet the bed: this far either side of its
    /// middle.
    pub fn bed_reach(&self) -> f64 {
        ((self.radius + self.gap).powi(2) - self.centre * self.centre).sqrt()
    }

    /// How far either side of a ball's middle the lips over it stand: 0.75 of its radius, or
    /// where its groove's round leans 45°, when that is nearer.
    pub fn lip(&self) -> f64 {
        (0.75 * self.radius).min((self.radius + self.gap) * FRAC_1_SQRT_2)
    }
}

/// How much narrower than a printed ball the openings under and over it are, at the least, mm:
/// printing's error either side.
const HOLD: f64 = 0.2;

/// The least radius of a printed ball that its races hold in from below at the print-in-place
/// `gap`. It stands on the flat where its round leans 45°, its centre rb / √2 over the bed. A
/// groove the gap off its round meets the bed √((rb + gap)² − rb² / 2) from its middle, and no
/// groove that keeps the gap comes nearer it there; turning any way in its races, the ball is
/// narrowest across its flat, (1 + 1/√2) rb. The opening between the two grooves is `HOLD` less
/// than that from this radius on: the larger root of (k² − ½) rb² − (2 gap + k HOLD) rb − (gap² −
/// HOLD² / 4), k = (1 + 1/√2) / 2.
pub fn held_ball(gap: f64) -> f64 {
    let k = (1.0 + FRAC_1_SQRT_2) / 2.0;
    let a = k * k - 0.5;
    let b = 2.0 * gap + k * HOLD;
    let c = gap * gap - HOLD * HOLD / 4.0;
    (b + (b * b + 4.0 * a * c).sqrt()) / (2.0 * a)
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: Kind,
    pub housing: Housing,
    pub bore: Bore,
    /// The bearing's outside radius, its inner race's outside at the bore, and its width.
    pub radius: f64,
    pub width: f64,
    pub rolling: Option<Rolling>,
    pub bought: Option<Bearing>,
    pub bought_width: f64,
    pub pocket: f64,
    pub lip: f64,
    /// The housing's radius round the bearing, its thickness along the axis.
    pub boss: f64,
    pub thickness: f64,
    pub grid: Option<(String, Grid)>,
    pub holes: Vec<P>,
    pub hole: f64,
    pub bolts: u32,
    pub base: f64,
    pub centre_height: f64,
    pub flange: f64,
    pub layer: f64,
    pub comp: f64,
    /// The chamfer on a printed bearing's running edges at the bed, which the first layers would
    /// spread into the gap: twice the printer's elephant's foot.
    pub chamfer: f64,
    pub warnings: Vec<String>,
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let kind = match p.choice("kind") {
        "ball" => Kind::Ball,
        "bushing" => Kind::Bushing,
        "thrust" => Kind::Thrust,
        "seat" => Kind::Seat,
        _ => Kind::Roller,
    };
    let housing = match (kind, p.choice("housing")) {
        (Kind::Thrust, _) => Housing::None,
        (_, "pillow") => Housing::Pillow,
        (_, "flange") => Housing::Flange,
        (_, "insert") => Housing::Insert,
        (Kind::Seat, _) => Housing::Insert,
        _ => Housing::None,
    };
    let wall = (2.0 * pr.line).max(1.2);
    let mut warnings = Vec::new();
    // The shaft: a printed bearing's inner race holds it snugly in its own shape; a bushing and a
    // washer let it turn on its round.
    let shaft = bore_of(p, BORE, ctx.scale.size(6.0, 2.0, 0.5), pr.fit_snug + pr.hole_comp);
    check_flat(&shaft, BORE.flat)?;
    let turning = matches!(kind, Kind::Bushing | Kind::Thrust);
    let bore = if turning { Bore::round(2.0 * Bore { clearance: 0.0, ..shaft }.reach(), pr.fit_sliding + pr.hole_comp) } else { shaft };
    if turning && shaft.shape != omicore::bore::Shape::Round {
        warnings.push(format!("a {} shaft turns in a bushing or washer on its corners: the bore is round, {} across", shape_key(shaft.shape), short(2.0 * bore.reach())));
    }
    let mut plan = Plan {
        kind,
        housing,
        bore,
        radius: 0.0,
        width: 0.0,
        rolling: None,
        bought: None,
        bought_width: 0.0,
        pocket: 0.0,
        lip: 0.0,
        boss: 0.0,
        thickness: 0.0,
        grid: None,
        holes: Vec::new(),
        hole: 0.0,
        bolts: p.choice("bolts").parse().unwrap_or(4),
        base: 0.0,
        centre_height: 0.0,
        flange: 0.0,
        layer: pr.layer,
        comp: pr.hole_comp,
        chamfer: ctx.bed_chamfer(),
        warnings: Vec::new(),
    };
    let reach = bore.reach();
    match kind {
        Kind::Seat => {
            let b = *BEARINGS.iter().find(|b| b.name == p.choice("bearing")).unwrap_or(&BEARINGS[4]);
            plan.bought_width = if p.flag("shielded") { b.width_shielded } else { b.width };
            // The pocket: the outside Ø with the printer's press fit on top of the hole
            // compensation; the lip under the outer race, 1.25 in on small bearings, 2.5 on larger.
            plan.pocket = ctx.press(b.outer);
            plan.lip = b.outer - if b.outer <= 12.0 { 1.25 } else { 2.5 };
            plan.radius = plan.pocket / 2.0;
            plan.width = plan.bought_width;
            plan.bought = Some(b);
        }
        Kind::Thrust => {
            let od = scaled(p, "outside", ctx, 22.0, 2.0 * reach + 4.0, 0.5);
            if od < 2.0 * reach + 3.0 {
                return Err(Failure::Input("outside", format!("is {od} mm; the washer needs 1.5 round its {:.1} mm hole", 2.0 * reach)));
            }
            plan.radius = od / 2.0;
            plan.width = if p.num("width") > 0.0 { p.num("width") } else { ctx.layers(1.5) };
            if plan.width < 2.0 * pr.layer {
                return Err(Failure::Input("width", format!("is {} mm; a washer is two layers at least", plan.width)));
            }
        }
        Kind::Bushing => {
            let od = scaled(p, "outside", ctx, 22.0, 2.0 * reach + 2.0 * wall, 0.5).max(2.0 * reach + 2.0 * wall);
            if p.num("outside") > 0.0 && od < 2.0 * (reach + wall) {
                return Err(Failure::Input("outside", format!("is {od} mm; the bushing needs {:.1}", 2.0 * (reach + wall))));
            }
            plan.radius = od / 2.0;
            plan.width = scaled(p, "width", ctx, 7.0, 2.0, 0.5);
        }
        Kind::Roller | Kind::Ball => {
            let gap = if p.num("gap") > 0.0 { p.num("gap") } else { ctx.gap() };
            if gap < 0.15 {
                return Err(Failure::Input("gap", format!("is {gap} mm; parts printed together need at least 0.15 between them")));
            }
            let gr = gap * SQRT_2;
            // A roller's ridge reaches 0.2 into its races' grooves past the gap round it at least,
            // so that it cannot slide out: 0.8, or more at a wide gap.
            let ridge = 0.8f64.max(round(gr + 0.2));
            let given = p.num("outside");
            // What the rolling elements need round the shaft: rollers 2 mm across at least, balls
            // as large as their races hold in at this gap.
            let held = held_ball(gap).max(1.0);
            let needed = if kind == Kind::Roller { 2.0 * (reach + 2.0 * wall + 2.0 * (1.0 + gr + ridge)) } else { 2.0 * (reach + 2.0 * wall + 2.0 * (held + gap)) };
            let od = if given > 0.0 { given } else { (ctx.scale.size(22.0, 8.0, 0.5).max(shaft.size + 8.0).max(needed) * 2.0).ceil() / 2.0 };
            let r = od / 2.0;
            // Between the inner race's wall round the bore and the outer race's wall: the rolling
            // elements and their gaps.
            let room = r - wall - (reach + wall);
            let (rolling, width) = if kind == Kind::Roller {
                let rr = room / 2.0 - gr - ridge;
                if rr < 1.0 {
                    return Err(Failure::Input("outside", format!("is {od} mm; rollers 2 mm across need at least {:.1} round the {:.1} mm shaft", 2.0 * (reach + 2.0 * wall + 2.0 * (1.0 + gr + ridge)), 2.0 * reach)));
                }
                let width = scaled(p, "width", ctx, 7.0, 2.0 * ridge + 2.0, 0.5);
                if width < 2.0 * ridge + 2.0 {
                    return Err(Failure::Input("width", format!("is {width} mm; a roller's ridge needs {:.1}", 2.0 * ridge + 2.0)));
                }
                if ctx.bed_chamfer() > rr - 0.6 || ctx.bed_chamfer() > width / 2.0 - ridge - 0.5 {
                    return Err(Failure::Input("outside", format!("is {od} mm; its {:.1} mm rollers leave no room for the {:.1} mm chamfer the printer's elephant's foot needs", 2.0 * rr, ctx.bed_chamfer())));
                }
                let pitch = reach + wall + ridge + gr + rr;
                (Rolling { pitch, radius: rr, ridge, centre: width / 2.0, count: 0, gap: gr }, width)
            } else {
                // Each ball in round grooves the gap off it from the bed round to where it leans
                // 45°, roofed at 45° from there up to lips over it: the room takes the largest ball,
                // which the grooves' edges on the bed hold in from below when it is `held` at least.
                let rb = room / 2.0 - gap;
                if rb < held - 1e-9 {
                    return Err(Failure::Input("outside", format!("is {od} mm; balls their races hold in at a {gap} mm gap are {:.1} mm across at least, which need {:.1} round the {:.1} mm shaft", 2.0 * held, needed, 2.0 * reach)));
                }
                let centre = rb * FRAC_1_SQRT_2;
                let width = round(centre + rb + 0.8);
                if p.num("width") > 0.0 && (p.num("width") - width).abs() > 1e-6 {
                    warnings.push(format!("a printed ball bearing is as wide as its balls need: {width} mm"));
                }
                let pitch = reach + wall + rb + gap;
                (Rolling { pitch, radius: rb, ridge: 0.0, centre, count: 0, gap }, width)
            };
            let across = 2.0 * (rolling.radius + rolling.ridge) + gap.max(0.5);
            // Neighbours' centres are 2 × pitch × sin(π / n) apart, less than the arc between them:
            // as many fit as leave each element's span and the gap across that chord.
            let chord = |n: u32| 2.0 * rolling.pitch * (PI / f64::from(n)).sin();
            let fit = (3..1000).take_while(|&n| chord(n) >= across).last().unwrap_or(0);
            if fit < 3 {
                return Err(Failure::Input("outside", format!("is {od} mm; fewer than three rolling elements fit")));
            }
            let asked = p.num("rollers").round() as u32;
            let count = if asked == 0 { fit.min(32) } else { asked };
            if asked > 0 && (asked < 3 || asked > fit) {
                return Err(Failure::Input("rollers", format!("is {asked}; between 3 and the {fit} that fit round a {:.1} mm circle", 2.0 * rolling.pitch)));
            }
            plan.radius = r;
            plan.width = width;
            plan.rolling = Some(Rolling { count, ..rolling });
        }
    }
    // The housing round it: as thick as the bearing, a seat's with its lip under it.
    plan.boss = round(plan.radius + (2.0f64).max(0.2 * plan.radius));
    plan.thickness = match kind {
        Kind::Seat => round(plan.width + (2.0 * pr.layer).max(1.2)),
        _ => plan.width,
    };
    if housing == Housing::None {
        plan.boss = plan.radius;
    }
    // A flange's boss stands across its layers on the plate, twisted by the shaft: it grows half a
    // millimetre at a time until it carries across them what a printed shaft of its bore carries
    // along them ([`Ctx::hub_twist`]), as a seat's large pocket round a small shaft needs.
    if housing == Housing::Flange {
        if let Some((share, _)) = grain::across(&pr.material) {
            let (inner, shaft) = (flange_inner(&plan), flange_shaft(&plan));
            let most = 2.0 * plan.boss;
            while share * (plan.boss.powi(4) - inner.powi(4)) / (plan.boss * shaft.powi(3)) < 1.0 && plan.boss < most {
                plan.boss = round(plan.boss + 0.5);
            }
        }
    }
    if matches!(housing, Housing::Pillow | Housing::Flange) {
        let name = p.choice("grid").to_string();
        plan.grid = Grid::of(&name, ctx.scale).map(|g| (name, g));
        let screw = hardware::compensated(Size::M3.clearance(Clearance::Medium), pr.hole_comp);
        plan.hole = plan.grid.as_ref().map_or(screw, |(_, g)| g.drawn(pr.hole_comp));
        // Holes a millimetre clear of the boss: on a line, ±spacing/2 out; on a square's corners,
        // spacing/√2 out.
        let clear = plan.boss + plan.hole / 2.0 + 1.0;
        let span = if housing == Housing::Flange && plan.bolts == 4 { SQRT_2 * clear } else { 2.0 * clear };
        let spacing = plan.grid.as_ref().map_or(round(span), |(_, g)| g.whole(span));
        match housing {
            Housing::Pillow => {
                // Its holes run across its thickness: a wall either side of them.
                plan.thickness = plan.thickness.max(round(plan.hole + 2.4));
                plan.base = (0.4 * plan.boss).max(3.0);
                plan.centre_height = round(plan.boss + plan.base - 1.0);
                plan.holes = vec![[-spacing / 2.0, 0.0], [spacing / 2.0, 0.0]];
            }
            _ => {
                plan.flange = (0.25 * plan.boss).max(3.0);
                // The boss as thick as the plate at least, so what is cut through the bearing (its
                // races, its bore, a seat's pocket) goes through the plate too.
                plan.thickness = plan.thickness.max(plan.flange);
                plan.holes = match plan.bolts {
                    2 => vec![[-spacing / 2.0, 0.0], [spacing / 2.0, 0.0]],
                    3 => {
                        let r = plan.boss + plan.hole / 2.0 + 1.5;
                        warnings.push("three bolts sit on a circle, off the grid: use 2 or 4 to pin it to a grid plate".into());
                        (0..3).map(|k| polar(r, FRAC_PI_2 + 2.0 * PI / 3.0 * f64::from(k))).collect()
                    }
                    _ => vec![[-spacing / 2.0, -spacing / 2.0], [spacing / 2.0, -spacing / 2.0], [spacing / 2.0, spacing / 2.0], [-spacing / 2.0, spacing / 2.0]],
                };
            }
        }
    }
    plan.warnings = warnings;
    Ok(plan)
}

/// What is cut through a flange's boss, its radius: a seat's pocket, a bushing's bore, a printed
/// bearing's outer race.
fn flange_inner(plan: &Plan) -> f64 {
    match plan.kind {
        Kind::Seat => plan.pocket / 2.0,
        Kind::Bushing => plan.bore.reach(),
        _ => plan.radius,
    }
}

/// The radius of the shaft a flange holds: its bore, or a bought bearing's.
fn flange_shaft(plan: &Plan) -> f64 {
    plan.bore.size.max(plan.bought.map_or(0.0, |b| b.bore)) / 2.0
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let size = match plan.bought {
        Some(b) => b.name.to_string(),
        None => format!("{}x{}x{}", short(plan.bore.size), short(2.0 * plan.radius), short(plan.width)),
    };
    let what = match (plan.kind, plan.housing) {
        (_, Housing::Pillow) => "Pillow block",
        (_, Housing::Flange) => "Flange bearing",
        (Kind::Seat, _) => "Bearing seat",
        (Kind::Roller, _) => "Roller bearing",
        (Kind::Ball, _) => "Ball bearing",
        (Kind::Bushing, _) => "Bushing",
        (Kind::Thrust, _) => "Thrust washer",
    };
    let stem = format!("{what} {size}");
    let mut stems = vec![stem.clone()];
    if plan.rolling.is_some() {
        stems.push(format!("{} inner race {size}", if plan.kind == Kind::Roller { "Roller bearing" } else { "Ball bearing" }));
        stems.push(format!("{} {size}", if plan.kind == Kind::Roller { "Roller" } else { "Ball" }));
    }
    let mut run = ctx.start(host, &stems, p.choice("plane"))?;
    let mut out = json!({"kind": p.choice("kind"), "housing": p.choice("housing"), "settings": ctx.describe()});
    // The outer part: a housing, a bearing's outer race, a bushing, a washer or a seat.
    let (outer, outer_name) = run.part(&stem)?;
    build_outer(&mut run, &plan, &outer_name)?;
    run.layers(outer_grain(ctx, &plan));
    let mut inner_part = None;
    let mut elements = Vec::new();
    if let Some(r) = plan.rolling {
        run.progress(0.4, "inner race");
        let (inner, inner_name) = run.part(&stems[1])?;
        build_inner(&mut run, &plan, &r, &inner_name)?;
        run.layers(ctx.grain("standing on its end face").load(grain::hoop("the race", grain::Z)).load(grain::press("the race under the rollers or balls", grain::X)));
        inner_part = Some(inner);
        run.progress(0.6, "rollers");
        let (first, _) = run.part(&stems[2])?;
        build_element(&mut run, &plan, &r)?;
        run.layers(ctx.grain(if r.ridge > 0.0 { "standing on its end" } else { "on its flat" }).load(grain::press("the roller or ball between the races", grain::X)));
        run.place(first, Place::shift([r.pitch, 0.0, 0.0]));
        elements.push(first);
        for k in 1..r.count {
            let a = 2.0 * PI * f64::from(k) / f64::from(r.count);
            elements.push(run.again(first, Place::shift([r.pitch, 0.0, 0.0]).then(&Place::about_z(a)))?);
        }
    }
    if p.flag("joints") && !ctx.preview {
        if let (Some(inner), Some(r)) = (inner_part, plan.rolling) {
            run.fixed(outer);
            run.turns_on(inner, outer);
            for &e in &elements {
                // Each goes round the bearing's axis, which lies at −pitch along its own X.
                run.turns_about_own(e, Some(outer), [-r.pitch, 0.0, 0.0], [0.0, 0.0, 1.0]);
                // The cage's speed: the inner race's at the rollers' inner contact over twice
                // the pitch radius, the same way round.
                run.geared(inner, e, r.pitch - r.radius, 2.0 * r.pitch, true, false);
            }
        }
    }
    out["bearing"] = bearing_reply(&plan);
    if plan.housing != Housing::None {
        out["housing_mm"] = housing_reply(&plan);
    }
    out["print"] = json!({
        "orientation": match plan.housing {
            Housing::Pillow => "on the pillow block's side face, the bearing's axis vertical: its mounting holes are teardrops",
            _ => "standing on its end face, the axis vertical",
        },
        "together": if plan.rolling.is_some() { "the races and the rollers or balls print together, where they are: send them as they lie, not laid one by one on their print faces" } else { "one part" },
        "settings": "PETG or nylon; turn a printed bearing by hand to break it free",
    });
    let mut hw = Vec::new();
    if let Some(b) = plan.bought {
        hw.push(format!("1 × {}{} ball bearing, {} × {} × {}", b.name, if p.flag("shielded") { "ZZ" } else { "" }, short(b.bore), short(b.outer), short(plan.bought_width)));
    }
    if !plan.holes.is_empty() {
        let screw = match &plan.grid {
            Some((name, g)) => format!("{} grid pins or M{} screws through the {} mm holes", if name == "toy" { "toy" } else { "Omi" }, if g.hole >= 4.5 { 4 } else { 3 }, short(g.hole)),
            None => "M3 screws".to_string(),
        };
        hw.push(format!("{} × {screw}", plan.holes.len()));
    }
    if !hw.is_empty() {
        out["hardware"] = json!(hw);
    }
    run.finish(&mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!("drive the inner race's joint: the rollers or balls go round with it at their cage's speed");
    }
    warn(&mut out, &plan.warnings);
    Ok(out)
}

/// The outer part's grain: standing on its end, or a pillow block on its side, the bearing's axis
/// vertical either way. Its bore or seat is wrapped in whole lines; a pillow block's boss is held to
/// its base by a web in the layers, and its screws through the base lie in them; a flange's boss
/// stands on the flange, bent by the shaft's load across the layers.
fn outer_grain(ctx: &Ctx, plan: &Plan) -> Grain {
    let seat = match plan.kind {
        Kind::Seat => "the bearing's pocket",
        Kind::Bushing => "the bushing's bore",
        Kind::Thrust => "the washer",
        _ => "the outer race",
    };
    let on = match plan.housing {
        Housing::Pillow => "on its side face, the bearing's axis vertical",
        _ => "standing on its end face",
    };
    let mut g = ctx.grain(on).load(grain::hoop(seat, grain::Z));
    match plan.housing {
        Housing::Pillow => g = g.load(grain::pull("the boss off its base", grain::Y)).load(grain::press("the base under its screws", grain::Y)),
        Housing::Flange => {
            g = g.load(ctx.hub_twist(grain::bend("the boss on its flange", grain::Z), flange_inner(plan), plan.boss, flange_shaft(plan))).load(grain::press("the flange under its bolts", grain::Z));
        }
        _ => {}
    }
    if plan.kind == Kind::Thrust {
        g = g.load(grain::press("the washer between its faces", grain::Z));
    }
    g
}

/// The outer part: the housing's body with the outer race, bushing bore or pocket in it.
fn build_outer(run: &mut Run, plan: &Plan, name: &str) -> Result<(), Failure> {
    let t = plan.thickness;
    match plan.housing {
        Housing::Pillow => {
            extrude(run, name, "body", Plane::Across(0.0), &pillow_outline(plan), t, Op::New, json!({}))?;
        }
        Housing::Flange => {
            let reach = plan.holes.iter().map(|h| h[0].hypot(h[1])).fold(0.0, f64::max) + plan.hole;
            extrude(run, name, "flange", Plane::Across(0.0), &[circle([0.0, 0.0], reach.max(plan.boss + 2.0))], plan.flange, Op::New, json!({}))?;
            extrude(run, name, "boss", Plane::Across(0.0), &[circle([0.0, 0.0], plan.boss)], t, Op::Join, json!({}))?;
        }
        _ => {
            extrude(run, name, "body", Plane::Across(0.0), &[circle([0.0, 0.0], plan.boss)], t, Op::New, json!({}))?;
        }
    }
    // What the body holds.
    match (plan.kind, plan.rolling) {
        (Kind::Seat, _) => {
            // The pocket from the top down to the lip; the lip's hole through; a lead-in.
            let depth = plan.bought_width;
            extrude(run, name, "pocket", Plane::Across(t), &[circle([0.0, 0.0], plan.pocket / 2.0)], depth, Op::Cut, json!({"direction": "negative"}))?;
            extrude(run, name, "lip hole", Plane::Across(-0.5), &[circle([0.0, 0.0], plan.lip / 2.0)], t + 1.0, Op::Cut, json!({}))?;
            let r = plan.pocket / 2.0;
            revolve(run, name, "lead-in", &[[0.0, t - 0.4], [r, t - 0.4], [r + 0.4, t], [r + 0.4, t + 0.5], [0.0, t + 0.5]], Op::Cut)?;
        }
        (Kind::Bushing | Kind::Thrust, _) => {
            extrude(run, name, "bore", Plane::Across(-0.5), &plan.bore.outline([0.0, 0.0], 0.0), t + 1.0, Op::Cut, json!({}))?;
            if plan.kind == Kind::Bushing {
                let r = plan.bore.reach();
                let c = 0.4;
                revolve(run, name, "lead-ins", &[[0.0, -0.5], [r + c + 0.5, -0.5], [r, c], [r, t - c], [r + c + 0.5, t + 0.5], [0.0, t + 0.5]], Op::Cut)?;
            }
        }
        (_, Some(r)) => {
            // The outer race: everything inside its running surface goes, and over the bearing,
            // where the housing is thicker, all inside the race's widest.
            revolve_pieces(run, name, "race", &outer_race_cut(plan, &r), Op::Cut)?;
            if t > plan.width + 1e-9 {
                let widest = outer_race_cut(plan, &r).iter().flat_map(|q| q.sample(1e-3)).map(|q| q[0]).fold(0.0, f64::max);
                extrude(run, name, "over the race", Plane::Across(plan.width), &[circle([0.0, 0.0], widest)], t - plan.width + 0.5, Op::Cut, json!({}))?;
            }
        }
        _ => {}
    }
    // Mounting holes: a pillow block's through its base along Y, teardrops as it prints; a
    // flange's through it, upright.
    match plan.housing {
        Housing::Pillow => {
            let r = plan.hole / 2.0;
            let tip = if plan.hole < 5.0 { Tip::Pointed } else { Tip::Truncated };
            let pieces: Vec<Piece> = plan.holes.iter().flat_map(|h| moved(&teardrop(r, tip, plan.layer / 2.0), Move::at(0.0, [-h[0], t / 2.0]))).collect();
            let below = plan.centre_height + 1.0;
            extrude(run, name, "mounting holes", Plane::Facing(-FRAC_PI_2, below), &pieces, plan.base + 2.0, Op::Cut, json!({"direction": "negative"}))?;
        }
        Housing::Flange => {
            let pieces: Vec<Piece> = plan.holes.iter().map(|h| circle(*h, plan.hole / 2.0)).collect();
            extrude(run, name, "bolt holes", Plane::Across(-0.5), &pieces, plan.flange + 1.0, Op::Cut, json!({}))?;
        }
        _ => {}
    }
    run.print_face(outer_face_point(plan))?;
    Ok(())
}

/// The pillow block's side: a base under a boss round the bearing, joined by a web.
fn pillow_outline(plan: &Plan) -> Vec<Piece> {
    let (rb, hc, tb) = (plan.boss, plan.centre_height, plan.base);
    let half = plan.holes.iter().map(|h| h[0].abs()).fold(0.0, f64::max) + plan.hole;
    let top = -hc + tb;
    vec![
        Piece::Line(vec![[-rb, 0.0], [-rb, top], [-half, top], [-half, -hc], [half, -hc], [half, top], [rb, top], [rb, 0.0]]),
        Piece::Arc { c: [0.0, 0.0], a: [rb, 0.0], b: [-rb, 0.0] },
    ]
}

/// A point well inside the face the outer part prints on (z = 0): between the bore and the outside,
/// away from the mounting holes and the lead-ins.
pub fn outer_face_point(plan: &Plan) -> [f64; 3] {
    let inner = match (plan.kind, plan.rolling) {
        (Kind::Seat, _) => plan.lip / 2.0,
        (Kind::Bushing | Kind::Thrust, _) => plan.bore.reach() + 0.5,
        (_, Some(r)) => outer_race_bottom(&r, plan.chamfer),
        _ => 0.0,
    };
    match plan.housing {
        Housing::Pillow => [0.0, round(-plan.centre_height + plan.base / 2.0), 0.0],
        Housing::Flange => {
            // Between two bolts, halfway out from the boss's hole.
            let a = match plan.bolts {
                3 => -FRAC_PI_2,
                2 => FRAC_PI_2,
                _ => 0.0,
            };
            let r = (inner + plan.boss) / 2.0;
            [round(r * a.cos()), round(r * a.sin()), 0.0]
        }
        _ => [round((inner + plan.boss) / 2.0), 0.0, 0.0],
    }
}

/// The outer race's running surface at the bed: where the face the bearing stands on begins.
fn outer_race_bottom(r: &Rolling, chamfer: f64) -> f64 {
    if r.ridge > 0.0 {
        r.pitch + r.radius + r.gap + chamfer
    } else {
        // A ball's groove meets the bed.
        r.pitch + r.bed_reach()
    }
}

/// A ball's groove in one race, in the section through the ball and the axis, `side` +1 for the
/// outer race and −1 for the inner: from the bed (z = 0), a round the gap off the ball, about its
/// centre, out to where it leans 45° over the ball; a 45° roof from there; the lip over the ball;
/// and the race's top, `top`. Returns the round, and the run of lines from its upper end. Nothing
/// overhangs more than 45°, and the round's ends on the bed are as near the ball's middle as the
/// gap lets them come, so that the two races hold the ball in under it ([`held_ball`]).
fn ball_groove(r: &Rolling, side: f64, top: f64) -> (Piece, Vec<P>) {
    let g = r.radius + r.gap;
    let centre = [r.pitch, r.centre];
    let bed = [r.pitch + side * r.bed_reach(), 0.0];
    let lean = [r.pitch + side * g * FRAC_1_SQRT_2, r.centre + g * FRAC_1_SQRT_2];
    // The roof runs at 45° along x ± z = apex ± centre, apex where it would meet the ball's
    // middle height; it reaches the lip this far over the centre.
    let apex = r.pitch + side * SQRT_2 * g;
    let lip = r.pitch + side * r.lip();
    let rise = side * (apex - lip);
    let mut run = vec![lean];
    if r.centre + rise < top {
        run.extend([[lip, r.centre + rise], [lip, top]]);
    } else {
        run.push([apex - side * (top - r.centre), top]);
    }
    // Counter-clockwise: up the outer race's round, down the inner's.
    let round = if side > 0.0 { Piece::Arc { c: centre, a: bed, b: lean } } else { Piece::Arc { c: centre, a: lean, b: bed } };
    (round, run)
}

/// The section revolved and cut to make the outer race: from the axis out to its running
/// surface. A roller's: a groove for its ridge; a ball's: its round groove ([`ball_groove`]).
fn outer_race_cut(plan: &Plan, r: &Rolling) -> Vec<Piece> {
    let w = plan.width;
    if r.ridge > 0.0 {
        let s = r.pitch + r.radius + r.gap;
        let (z1, h, c) = (r.centre - r.ridge, r.ridge, plan.chamfer);
        vec![polygon(&tidy(&[[0.0, -0.5], [s + c + 0.5, -0.5], [s, c], [s, z1], [s + h, z1 + h], [s, z1 + 2.0 * h], [s, w + 0.5], [0.0, w + 0.5]]))]
    } else {
        let (round, mut run) = ball_groove(r, 1.0, w + 0.5);
        let bed = r.pitch + r.bed_reach();
        run.extend([[0.0, w + 0.5], [0.0, -0.5], [bed, -0.5], [bed, 0.0]]);
        vec![round, Piece::Line(run)]
    }
}

/// The inner race: revolved from the axis out to its running surface, its bore cut through.
fn build_inner(run: &mut Run, plan: &Plan, r: &Rolling, name: &str) -> Result<(), Failure> {
    let w = plan.width;
    // The section, and where its face on the bed ends.
    let (section, outer_edge) = if r.ridge > 0.0 {
        let s = r.pitch - r.radius - r.gap;
        let (z1, h, c) = (r.centre - r.ridge, r.ridge, plan.chamfer);
        (vec![polygon(&tidy(&[[0.0, 0.0], [s - c, 0.0], [s, c], [s, z1], [s - h, z1 + h], [s, z1 + 2.0 * h], [s, w], [0.0, w]]))], s - c)
    } else {
        let (round, mut lines) = ball_groove(r, -1.0, w);
        let bed = r.pitch - r.bed_reach();
        lines.extend([[0.0, w], [0.0, 0.0], [bed, 0.0]]);
        (vec![round, Piece::Line(lines)], bed)
    };
    revolve_pieces(run, name, "race", &section, Op::New)?;
    extrude(run, name, "bore", Plane::Across(-0.5), &plan.bore.outline([0.0, 0.0], 0.0), w + 1.0, Op::Cut, json!({}))?;
    let inner_edge = plan.bore.reach();
    // On −X, away from a D's flat or a keyway on +Y.
    run.print_face([-round((inner_edge + outer_edge) / 2.0), 0.0, 0.0])?;
    Ok(())
}

/// One rolling element, about its own axis, standing on the bed: a roller with its ridge, or a ball
/// on its flat.
fn build_element(run: &mut Run, plan: &Plan, r: &Rolling) -> Result<(), Failure> {
    let name = run.body();
    if r.ridge > 0.0 {
        let (rr, h, z1, w, c) = (r.radius, r.ridge, r.centre - r.ridge, plan.width, plan.chamfer);
        revolve(run, &name, "body", &[[0.0, 0.0], [rr - c, 0.0], [rr, c], [rr, z1], [rr + h, z1 + h], [rr, z1 + 2.0 * h], [rr, w], [0.0, w]], Op::New)?;
        // On its axis: the bed face is a disc, rr − c across.
        run.print_face([0.0, 0.0, 0.0])?;
    } else {
        let (rb, zc) = (r.radius, r.centre);
        let flat = rb * FRAC_1_SQRT_2;
        let pieces = [Piece::Line(vec![[0.0, 0.0], [flat, 0.0]]), Piece::Arc { c: [0.0, zc], a: [flat, 0.0], b: [0.0, zc + rb] }, Piece::Line(vec![[0.0, zc + rb], [0.0, 0.0]])];
        revolve_pieces(run, &name, "body", &pieces, Op::New)?;
        run.print_face([round(flat / 2.0), 0.0, 0.0])?;
    }
    Ok(())
}

fn bearing_reply(plan: &Plan) -> Value {
    let mut v = json!({"outside_diameter_mm": round(2.0 * plan.radius), "width_mm": round(plan.width)});
    let mut bore = plan.bore.describe();
    bore["shape"] = json!(shape_key(plan.bore.shape));
    v["bore"] = bore;
    if let Some(r) = plan.rolling {
        v["rolling"] = json!({
            "count": r.count, "pitch_diameter_mm": round(2.0 * r.pitch),
            "element_mm": if r.ridge > 0.0 { json!({"roller_diameter": round(2.0 * r.radius), "ridge": r.ridge}) } else { json!({"ball_diameter": round(2.0 * r.radius), "flat": round(2.0 * r.radius * FRAC_1_SQRT_2)}) },
            "gap_mm": round(if r.ridge > 0.0 { r.gap / SQRT_2 } else { r.gap }),
            "suits": "pivots, wheels and slow shafts: at motor speed a bought bearing's seat lasts",
        });
        if r.ridge == 0.0 {
            // A ball turns any way in its grooves: across its flat it is narrowest, and the races
            // close narrower than that under it and over it.
            v["rolling"]["held_in_mm"] = json!({"ball_across_its_flat": round((1.0 + FRAC_1_SQRT_2) * r.radius), "opening_under": round(2.0 * r.bed_reach()), "opening_over": round(2.0 * r.lip())});
        }
    }
    if let Some(b) = plan.bought {
        v["bought"] = json!({"name": b.name, "bore_mm": b.bore, "outside_mm": b.outer, "width_mm": plan.bought_width, "pocket_drawn_mm": round(plan.pocket), "lip_hole_mm": round(plan.lip), "press": "the printer's press fit, on top of the hole compensation"});
    }
    v
}

fn housing_reply(plan: &Plan) -> Value {
    let mut v = json!({"boss_diameter": round(2.0 * plan.boss), "thickness": round(plan.thickness)});
    match plan.housing {
        Housing::Pillow => {
            v["centre_height"] = json!(plan.centre_height);
            v["base"] = json!(round(plan.base));
        }
        Housing::Flange => {
            v["flange"] = json!(round(plan.flange));
            v["bolts"] = json!(plan.bolts);
        }
        _ => {}
    }
    if !plan.holes.is_empty() {
        v["holes"] = json!(plan.holes.iter().map(|h| [round(h[0]), round(h[1])]).collect::<Vec<_>>());
        v["hole_drawn"] = json!(round(plan.hole));
    }
    if let Some((name, g)) = &plan.grid {
        v["grid"] = g.describe(name, plan.comp);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_of(v: Value) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        plan(&p, &Ctx::defaults())
    }

    #[test]
    fn a_roller_bearing_keeps_its_gaps_and_walls() {
        let p = plan_of(json!({})).unwrap();
        let r = p.rolling.unwrap();
        // 6 x 22 x 7 at 1/10.
        assert_eq!((p.radius, p.width), (11.0, 7.0));
        let wall = 1.2 - 1e-9;
        // The inner race's groove floor stays a wall outside the bore, the outer race's a wall
        // inside its outside.
        assert!(r.pitch - r.radius - r.gap - r.ridge - p.bore.reach() >= wall);
        assert!(p.radius - (r.pitch + r.radius + r.gap + r.ridge) >= wall);
        // Rollers fit round the pitch circle with a gap between them.
        let chord = 2.0 * r.pitch * (PI / f64::from(r.count)).sin();
        assert!(chord >= 2.0 * (r.radius + r.ridge) + 0.4, "{chord}");
        assert!((6..=32).contains(&r.count), "{}", r.count);
        // At every gap the ridge reaches 0.2 past the gap round the roller into its races'
        // grooves, so the roller cannot slide out; 0.8 at the printer's own.
        for gap in [0.15, 0.3, 0.45, 0.6] {
            let r = plan_of(json!({"gap": gap, "outside": 30})).unwrap().rolling.unwrap();
            assert!(r.ridge - r.gap >= 0.2 - 1e-6, "gap {gap}: ridge {} over {}", r.ridge, r.gap);
        }
        assert_eq!(r.ridge, 0.8);
    }

    #[test]
    fn a_ball_bearing_stands_its_balls_on_their_45_degree_flat_in_grooves_that_hold_them() {
        let p = plan_of(json!({"kind": "ball"})).unwrap();
        let r = p.rolling.unwrap();
        assert!((r.centre - r.radius * FRAC_1_SQRT_2).abs() < 1e-12);
        // The grooves' bottoms lie the gap off the ball and leave each race its wall.
        let wall = 1.2 - 1e-9;
        assert!(r.pitch - r.radius - r.gap - p.bore.reach() >= wall);
        assert!(p.radius - (r.pitch + r.radius + r.gap) >= wall);
        // Under the ball the grooves meet the bed, over it the lips stand, both closer than the
        // ball is across its flat, by HOLD at least.
        let across = (1.0 + FRAC_1_SQRT_2) * r.radius;
        assert!(2.0 * r.bed_reach() + HOLD <= across + 1e-9 && 2.0 * r.lip() + HOLD <= across);
        assert!(p.width >= r.centre + r.radius);
        // At the printer's 0.4 mm gap the races hold balls 8.8 mm across: round a 6 mm shaft, a
        // bearing 30.5 across, which a typed 22 is refused for.
        assert!((held_ball(0.4) - 4.3965).abs() < 1e-4);
        let opening = 2.0 * ((held_ball(0.4) + 0.4).powi(2) - held_ball(0.4).powi(2) / 2.0).sqrt();
        assert!((opening + HOLD - (1.0 + FRAC_1_SQRT_2) * held_ball(0.4)).abs() < 1e-9);
        assert_eq!(p.radius, 15.25);
        assert!(matches!(plan_of(json!({"kind": "ball", "outside": 22})), Err(Failure::Input("outside", _))));
        assert!(plan_of(json!({"kind": "ball", "outside": 30.5})).is_ok());
        // A smaller gap holds smaller balls: 26.5 across at 0.3, 22.5 at 0.2.
        let at = |gap: f64| plan_of(json!({"kind": "ball", "gap": gap})).unwrap().radius;
        assert_eq!((at(0.3), at(0.2)), (13.25, 11.25));
    }

    #[test]
    fn a_seat_takes_the_bearing_with_the_press_fit_on_a_lip() {
        let p = plan_of(json!({"kind": "seat", "bearing": "MR105", "housing": "pillow"})).unwrap();
        assert!((p.pocket - (10.0 - 0.05 + 0.2)).abs() < 1e-12, "the press fit on top of the hole compensation");
        assert!((p.lip - 8.75).abs() < 1e-12);
        assert_eq!(p.bought_width, 4.0);
        // Two holes on the Omi grid, a whole number of pitches apart, clear of the boss.
        assert_eq!(p.holes.len(), 2);
        let spacing = p.holes[1][0] - p.holes[0][0];
        assert!((spacing / 10.0 - (spacing / 10.0).round()).abs() < 1e-9 && spacing / 2.0 > p.boss + p.hole / 2.0);
        let big = plan_of(json!({"kind": "seat", "bearing": "608", "housing": "flange", "grid": "toy"})).unwrap();
        assert!((big.lip - 19.5).abs() < 1e-12);
        assert_eq!(big.holes.len(), 4);
        assert!(big.holes.iter().all(|h| (h[0].abs() / 4.0).fract().abs() < 1e-9));
    }

    #[test]
    fn the_print_face_points_lie_on_solid_faces() {
        for v in [json!({}), json!({"kind": "ball"}), json!({"kind": "seat", "housing": "flange", "bolts": "3"}), json!({"kind": "bushing", "housing": "pillow"}), json!({"kind": "thrust"})] {
            let p = plan_of(v.clone()).unwrap();
            let [x, y, _] = outer_face_point(&p);
            let r = x.hypot(y);
            match p.housing {
                Housing::Pillow => assert!(y < -p.radius && y > -p.centre_height, "{v}"),
                _ => assert!(r < p.boss - 0.3, "{v}: {r} vs {}", p.boss),
            }
            // Clear of the mounting holes.
            for h in &p.holes {
                assert!((x - h[0]).hypot(y - h[1]) > p.hole / 2.0 + 0.5, "{v}");
            }
        }
    }

    #[test]
    fn the_catalogue_is_offered_whole() {
        assert_eq!(BEARING_OPTS.len(), BEARINGS.len());
        for (o, b) in BEARING_OPTS.iter().zip(BEARINGS.iter()) {
            assert_eq!(o.value, b.name);
            assert!(o.tip.starts_with(&format!("{} × {} × ", b.bore, b.outer)), "{}", o.tip);
        }
    }

    #[test]
    fn refusals_name_the_field() {
        let field = |v: Value| match plan_of(v) {
            Err(Failure::Input(f, _)) => f,
            other => panic!("{other:?}"),
        };
        assert_eq!(field(json!({"outside": 12})), "outside");
        assert_eq!(field(json!({"rollers": 32})), "rollers");
        assert_eq!(field(json!({"gap": 0.1})), "gap");
        assert_eq!(field(json!({"kind": "thrust", "outside": 7})), "outside");
        assert_eq!(field(json!({"bore_shape": "d", "bore_flat": 1})), "bore_flat");
    }

    #[test]
    fn neighbouring_elements_keep_their_span_and_the_gap_across_the_chord() {
        // Neighbours' centres are 2 × pitch × sin(π / n) apart, less than the arc between them:
        // as many as fit leave each element's span and the gap across that chord, and one more
        // would not. A 2 mm shaft in a 40 mm roller bearing takes three rollers, not four.
        let mut seen = 0;
        for kind in ["roller", "ball"] {
            for bore in [2.0, 3.0, 6.0, 10.0, 20.0] {
                for od in (0..=71).map(|k| 8.0 + 2.0 * f64::from(k)) {
                    let Ok(p) = plan_of(json!({"kind": kind, "bore": bore, "outside": od})) else { continue };
                    let r = p.rolling.unwrap();
                    let gap = if r.ridge > 0.0 { r.gap / SQRT_2 } else { r.gap };
                    let across = 2.0 * (r.radius + r.ridge) + gap.max(0.5);
                    let chord = |n: u32| 2.0 * r.pitch * (PI / f64::from(n)).sin();
                    assert!(chord(r.count) >= across - 1e-9, "{kind} {bore} x {od}: {} elements {:.3} apart, {across:.3} across", r.count, chord(r.count));
                    if r.count < 32 {
                        assert!(chord(r.count + 1) < across, "{kind} {bore} x {od}: {} fit", r.count + 1);
                    }
                    seen += 1;
                }
            }
        }
        assert!(seen > 200, "{seen}");
        let edge = plan_of(json!({"bore": 2, "outside": 40})).unwrap();
        assert_eq!(edge.rolling.unwrap().count, 3);
        assert!(matches!(plan_of(json!({"bore": 2, "outside": 40, "rollers": 4})), Err(Failure::Input("rollers", _))));
    }

    #[test]
    fn printed_balls_are_free_in_their_races_and_held_in_above_and_below() {
        // In the section through a ball and the axis, as the races are drawn: every point of both
        // races' running surfaces keeps the gap from the ball (its round over the flat it stands
        // on), and both under and over its middle the races close to an opening narrower than the
        // ball is across its flat, the narrowest it is whichever way it has turned, by 0.2 mm.
        use crate::tests::{build, Fake};
        use omicore::outline::loops;
        let mut seen = 0;
        for v in [json!({"kind": "ball"}), json!({"kind": "ball", "gap": 0.3}), json!({"kind": "ball", "gap": 0.6}), json!({"kind": "ball", "bore": 2}), json!({"kind": "ball", "bore": 20}), json!({"kind": "ball", "outside": 60}), json!({"kind": "ball", "housing": "flange", "bore": 10})] {
            let p = plan_of(v.clone()).unwrap_or_else(|e| panic!("{v}: {e:?}"));
            let r = p.rolling.unwrap();
            let mut h = Fake::default();
            build(&mut h, "bearing", v.clone()).unwrap();
            let section = |inner: bool| {
                let f = h.timeline.iter().find(|f| f.kind == "sketch" && f.name.ends_with(" race profile") && f.name.contains("inner race") == inner).unwrap();
                loops(&omicore::fake::sketch_pieces(&f.args), 0.002).swap_remove(0)
            };
            let (outer, inner) = (section(false), section(true));
            // How far out a section reaches at a height: the outer race's cut, the inner race's body.
            let out_at = |l: &[P], z: f64| (0..l.len()).filter_map(|i| {
                let (a, b) = (l[i], l[(i + 1) % l.len()]);
                ((a[1] - z) * (b[1] - z) <= 0.0 && (a[1] - b[1]).abs() > 1e-12).then(|| a[0] + (z - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
            }).fold(f64::MIN, f64::max);
            // The ball as drawn: its round, standing on its flat.
            let ball = h.sketch(&h.timeline.iter().find(|f| f.kind == "sketch" && f.name.starts_with("Ball ") && !f.name.starts_with("Ball bearing") && f.name.ends_with(" body profile")).unwrap().name).unwrap();
            let (rb, zc) = ball.iter().find_map(|q| match q { Piece::Arc { c, a, .. } => Some(((a[0] - c[0]).hypot(a[1] - c[1]), c[1])), _ => None }).unwrap();
            let flat = (rb * rb - zc * zc).sqrt();
            let across = zc + rb;
            let to_ball = |q: P| {
                let (dx, dz) = (q[0] - r.pitch, q[1] - zc);
                let d = dx.hypot(dz);
                let round = if zc + rb * dz / d >= 0.0 { d - rb } else { f64::MAX };
                let rim = |x: f64| (q[0] - x).hypot(q[1]);
                let floor = if (q[0] - r.pitch).abs() <= flat { q[1] } else { rim(r.pitch - flat).min(rim(r.pitch + flat)) };
                round.min(floor)
            };
            for (l, name) in [(&outer, "outer"), (&inner, "inner")] {
                for q in l.iter().filter(|q| q[1] >= 0.0 && q[1] <= p.width && q[0] > 1e-6) {
                    assert!(to_ball(*q) >= r.gap - 1e-6, "{v}: the {name} race at {q:?} is {:.3} from the ball", to_ball(*q));
                }
            }
            let opening = |z: f64| out_at(&outer, z) - out_at(&inner, z);
            let under = (0..=200).map(|k| opening(zc * f64::from(k) / 200.0)).fold(f64::MAX, f64::min);
            let over = (0..=200).map(|k| opening(zc + (p.width - zc) * f64::from(k) / 200.0)).fold(f64::MAX, f64::min);
            assert!(under + 0.2 <= across + 1e-6, "{v}: the races open {under:.3} under a ball {across:.3} across its flat");
            assert!(over + 0.2 <= across + 1e-6, "{v}: the races open {over:.3} over a ball {across:.3} across its flat");
            seen += 1;
        }
        assert_eq!(seen, 7);
    }

    #[test]
    fn a_flange_thicker_than_its_bearing_is_cut_through_over_it() {
        // The flange plate is a quarter of the boss and 3 mm at least: over a thinner bearing its
        // top closed the races, the rollers and the bore over.
        use crate::tests::{build, Fake};
        for v in [
            json!({"housing": "flange", "outside": 60}),
            json!({"housing": "flange", "outside": 50}),
            json!({"kind": "ball", "bore": 10, "housing": "flange"}),
            json!({"kind": "bushing", "width": 2, "housing": "flange"}),
        ] {
            let p = plan_of(v.clone()).unwrap();
            let mut h = Fake::default();
            build(&mut h, "bearing", v.clone()).unwrap();
            let extrudes = h.args("solid.extrude");
            let named = |end: &str| extrudes.iter().find(|a| a["name"].as_str().unwrap().ends_with(end)).map(|a| (a["name"].as_str().unwrap().to_string(), a["distance"].as_f64().unwrap()));
            let (plate, flange) = named(" flange").unwrap();
            let name = plate.strip_suffix(" flange").unwrap();
            let top = flange.max(named(" boss").unwrap().1);
            // What is cut out of the outer part's middle: the race's revolved section and the cut
            // over it, or the bore, each from under the bed.
            let distance = |what: &str| extrudes.iter().find(|a| a["name"] == json!(format!("{name} {what}"))).map(|a| a["distance"].as_f64().unwrap());
            let race = h.sketch(&format!("{name} race profile")).map_or(f64::MIN, |s| s.iter().flat_map(|q| q.sample(0.1)).map(|q| q[1]).fold(f64::MIN, f64::max));
            let over = distance("over the race").map_or(f64::MIN, |d| p.width + d);
            let bore = distance("bore").map_or(f64::MIN, |d| d - 0.5);
            let cut = race.max(over).max(bore);
            assert!(cut > top + 0.1, "{v}: the part stands {top} tall, its middle is cut to {cut}");
        }
    }
}
