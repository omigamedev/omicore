//! Bores, hubs and fits: what holds a gear on its shaft, and the room a 3D printer needs.

use crate::outline::{arc, polar, polygon, Move, Outline, Piece, P};
use crate::schema::{choice, num, opt, Field, Opt, Params, When, FAR};
use crate::settings::Printer;
use crate::Failure;
use serde_json::{json, Value};
use std::f64::consts::PI;

/// How a part is made, which sets the room left between mating surfaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// Taken off each tooth's thickness at the pitch circle, mm.
    pub backlash: f64,
    /// Added to the size of a bore that holds the part on its shaft (its diameter, or its width
    /// across flats), and to the other printed outlines that fit a bought part, mm: a printed
    /// part's is the printer's hole compensation and its snug fit.
    pub clearance: f64,
    /// Added to the hole of a part that turns on a pin or a shaft (a planet on its pin, a pawl on
    /// its pivot, a gear running free), mm: a printed part's is the hole compensation and the
    /// sliding fit, a machined or custom part's its bore clearance and 0.1 mm.
    pub running: f64,
    /// Added to the seat a bearing or a dowel is pressed into, mm: a printed part's is the hole
    /// compensation and the press fit, a machined or custom part's its bore clearance.
    pub seat: f64,
    pub name: &'static str,
}

/// A printed tooth comes out a little thick and a printed hole a little small: FDM outlines grow
/// by 0.05 to 0.1 mm a side. These make a printed pair run. A printed hole takes the printer
/// profile's hole compensation (`Printer::hole_comp`) and on top of it the fit class it needs
/// (plan, section 4.4): a bore on its shaft the snug fit, 0.35 mm on the P2S; a hole a part
/// turns on the sliding fit, 0.55 mm. `PRINT_CLEARANCE` is the Custom fit's starting value.
pub const PRINT_BACKLASH: f64 = 0.1;
pub const PRINT_BACKLASH_PER_MODULE: f64 = 0.04;
pub const PRINT_CLEARANCE: f64 = 0.2;

/// What a machined or a custom part adds to its bore clearance for a hole it turns on, mm.
const RUNNING_EXTRA: f64 = 0.1;

/// How a part is made. Its pictures are omicore's (`crates/omicore/pictures/fit-*.png`): build.sh
/// copies them into every package whose forms show them.
const MADE_BY: [Opt; 3] = [
    opt("print", "3D printing (FDM)")
        .tip("Teeth 0.1 mm thinner (0.04 × module on coarse teeth). Bores larger by the printer profile's hole compensation and its snug fit, and the holes parts turn on by the hole compensation and its sliding fit: 0.35 and 0.55 mm unless the design's print_* parameters say otherwise. Printed parts come out a little fat")
        .image("pictures/fit-print.png"),
    opt("exact", "Machining (exact size)").tip("The nominal sizes: no backlash and no bore clearance").image("pictures/fit-exact.png"),
    opt("custom", "Custom").tip("Your own backlash and bore clearance, for a printer that prints tighter or looser").image("pictures/fit-custom.png"),
];

/// The fields of the Fit section. `backlash` names the gear's backlash field, or `None` for parts
/// without teeth in mesh.
pub fn fit_fields(backlash: Option<&'static str>) -> Vec<Field> {
    let mut fields = vec![choice("fit", "Made by", "print", &MADE_BY)
        .help("How the part will be made, which sets the room left between parts that mate: the teeth's backlash and the bores' clearance")
        .section("Fit")];
    if let Some(title) = backlash {
        fields.push(
            num("backlash", title, PRINT_BACKLASH, 0.0, 5.0)
                .help("Taken off each tooth's thickness at the pitch circle, in mm, so a pair runs without binding. 0.1 suits most printers")
                .when(When::Is("fit", "custom")),
        );
    }
    fields.push(
        num("clearance", "Bore clearance (mm)", PRINT_CLEARANCE, 0.0, 2.0)
            .help("Added to a bore's diameter or its width across flats, in mm, so the shaft goes in. 0.2 suits most printers")
            .when(When::Is("fit", "custom")),
    );
    fields
}

impl Fit {
    /// The fit an entry's inputs ask for. `module` scales a printed gear's backlash. A printed
    /// part's clearances are `printer`'s hole compensation and a fit class on top of it: snug for a
    /// bore, sliding for a hole a part turns on, press for a seat. Read the printer with
    /// [`crate::settings::read`] when [`Fit::printed`] says the part is printed.
    pub fn of(p: &Params, module: f64, printer: &Printer) -> Fit {
        let has_backlash = p.entry().field("backlash").is_some();
        let made = |backlash: f64, clearance: f64, name: &'static str| Fit { backlash, clearance, running: round_um(clearance + RUNNING_EXTRA), seat: clearance, name };
        match p.choice("fit") {
            "exact" => made(0.0, 0.0, "exact"),
            "custom" => made(if has_backlash { p.num("backlash") } else { 0.0 }, p.num("clearance"), "custom"),
            _ => Fit {
                backlash: print_backlash(module),
                clearance: round_um(printer.hole_comp + printer.fit_snug),
                running: round_um(printer.hole_comp + printer.fit_sliding),
                seat: round_um(printer.hole_comp + printer.fit_press),
                name: "print",
            },
        }
    }

    /// Whether the inputs ask for a printed part, whose fit depends on the printer profile.
    pub fn printed(p: &Params) -> bool {
        !matches!(p.choice("fit"), "exact" | "custom")
    }

    /// Whether the part is 3D printed, so its shape must print without supports: with the
    /// printer profile's fits, or with a custom fit for a printer of one's own. A machined part
    /// (Exact) keeps the shapes that only print over air.
    pub fn made_by_printing(&self) -> bool {
        self.name != "exact"
    }

    pub fn describe(&self) -> Value {
        json!({"made_by": self.name, "backlash_mm": self.backlash, "bore_clearance_mm": self.clearance, "running_clearance_mm": self.running})
    }
}

/// `x` to the micrometre: 0.2 + 0.15 is 0.35, not 0.35000000000000003.
fn round_um(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// A printed gear's backlash: 0.1 mm, more on coarse teeth (0.04 x module).
pub fn print_backlash(module: f64) -> f64 {
    let b = PRINT_BACKLASH.max(PRINT_BACKLASH_PER_MODULE * module);
    (b * 1000.0).round() / 1000.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Round,
    /// Round with one flat: a motor's D shaft.
    D,
    /// Round with two flats opposite each other.
    DoubleD,
    Hex,
    Square,
    /// Round with a keyway for a parallel key (DIN 6885-1).
    Keyway,
}

/// A hole through a part, for its shaft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bore {
    pub shape: Shape,
    /// The shaft's size: its diameter, or its width across flats for a hex or square. 0: no bore.
    pub size: f64,
    /// For D and double D: the shaft measured across its flat, or between its flats. 0: automatic.
    pub flat: f64,
    /// Room added to the size.
    pub clearance: f64,
}

/// The bore's shapes, each with a picture of what the bore's size measures. The pictures are
/// omicore's (`crates/omicore/pictures/bore-*.png`), copied into each package by build.sh.
const SHAPES: [Opt; 6] = [
    opt("round", "Round").tip("A plain hole, the shaft's diameter: the shaft is held by a set screw, glue or a press fit").image("pictures/bore-round.png"),
    opt("d", "D (one flat)").tip("Round with one flat, as stepper and gear motor shafts have: a NEMA 17's 5 mm shaft is 4.5 across the flat").image("pictures/bore-d.png"),
    opt("double_d", "Double D (two flats)").tip("Round with two flats opposite each other: a 28BYJ-48's 5 mm shaft is 3 between them").image("pictures/bore-double-d.png"),
    opt("hex", "Hexagon").tip("Sized across its flats: a hex shaft, or a nut pressed in").image("pictures/bore-hex.png"),
    opt("square", "Square").tip("Sized across its flats: a square shaft").image("pictures/bore-square.png"),
    opt("keyway", "Round with a keyway").tip("Round, with a slot for a parallel key whose width and depth DIN 6885 gives for the diameter").image("pictures/bore-keyway.png"),
];

/// The fields of a bore, their keys starting with `prefix` (`""` for the gear's own, `"mate_"`…).
/// `title` names the part in the first field's title.
pub fn bore_fields(keys: &BoreKeys, title: &'static str) -> Vec<Field> {
    vec![
        num(keys.size, title, 0.0, 0.0, FAR)
            .help("The shaft's diameter in mm, or its width across flats for a hexagon or a square; the fit adds its clearance. 0: no bore. A NEMA 17 motor's is 5"),
        choice(keys.shape, "Bore shape", "round", &SHAPES).help("The shaft's section. The pictures show what the bore's size measures").when(When::NonZero(keys.size)),
        num(keys.flat, "Across the flat (mm, 0 = auto)", 0.0, 0.0, FAR)
            .help("A D shaft from its flat to the far side, or a double D between its flats, in mm. Automatic: 0.5 mm off a D, as motor shafts have (5 mm: 4.5), and 0.7 of a double D")
            .when(When::NonZero(keys.size).and(When::OneOf(keys.shape, &["d", "double_d"]))),
    ]
}

/// The keys of one bore's fields.
#[derive(Clone, Copy, Debug)]
pub struct BoreKeys {
    pub size: &'static str,
    pub shape: &'static str,
    pub flat: &'static str,
}

pub const BORE: BoreKeys = BoreKeys { size: "bore", shape: "bore_shape", flat: "bore_flat" };
pub const MATE_BORE: BoreKeys = BoreKeys { size: "mate_bore", shape: "mate_bore_shape", flat: "mate_bore_flat" };
pub const PINION_BORE: BoreKeys = BoreKeys { size: "pinion_bore", shape: "pinion_bore_shape", flat: "pinion_bore_flat" };

impl Bore {
    pub const NONE: Bore = Bore { shape: Shape::Round, size: 0.0, flat: 0.0, clearance: 0.0 };

    pub fn round(diameter: f64, clearance: f64) -> Bore {
        Bore { shape: Shape::Round, size: diameter, flat: 0.0, clearance }
    }

    /// The bore an entry's inputs ask for under `keys`, with the fit's clearance.
    pub fn of(p: &Params, keys: &BoreKeys, fit: &Fit) -> Bore {
        let shape = match p.choice(keys.shape) {
            "d" => Shape::D,
            "double_d" => Shape::DoubleD,
            "hex" => Shape::Hex,
            "square" => Shape::Square,
            "keyway" => Shape::Keyway,
            _ => Shape::Round,
        };
        Bore { shape, size: p.num(keys.size), flat: p.num(keys.flat), clearance: fit.clearance }
    }

    pub fn is_some(&self) -> bool {
        self.size > 0.0
    }

    /// A D shaft's flat, measured to the far side, when none is given: 0.5 mm off the diameter,
    /// as stepper and gear motors have it (3: 2.5, 4: 3.5, 5: 4.5, 6.35: 5.85, 8: 7.5); a shaft
    /// under 2 mm keeps three quarters of its diameter, one over 10 mm 0.95 of it.
    pub fn d_flat(size: f64) -> f64 {
        if size > 10.0 {
            0.95 * size
        } else {
            (size - 0.5).max(0.75 * size)
        }
    }

    /// The size as drawn: with the clearance.
    fn drawn(&self) -> f64 {
        self.size + self.clearance
    }

    /// The shaft across its flat (D) or between its flats (double D), as drawn.
    fn flat_drawn(&self) -> f64 {
        let nominal = if self.flat > 0.0 {
            self.flat
        } else if self.shape == Shape::D {
            Self::d_flat(self.size)
        } else {
            0.7 * self.size
        };
        nominal + self.clearance
    }

    /// The key's width and the depth of its seat in the hub, for the shaft's diameter (DIN 6885-1;
    /// below 6 mm, a quarter of the diameter wide and an eighth deep).
    pub fn key(&self) -> (f64, f64) {
        const KEYS: [(f64, f64, f64); 15] = [
            (8.0, 2.0, 1.0),
            (10.0, 3.0, 1.4),
            (12.0, 4.0, 1.8),
            (17.0, 5.0, 2.3),
            (22.0, 6.0, 2.8),
            (30.0, 8.0, 3.3),
            (38.0, 10.0, 3.3),
            (44.0, 12.0, 3.3),
            (50.0, 14.0, 3.8),
            (58.0, 16.0, 4.3),
            (65.0, 18.0, 4.4),
            (75.0, 20.0, 4.9),
            (85.0, 22.0, 5.4),
            (95.0, 25.0, 5.4),
            (110.0, 28.0, 6.4),
        ];
        let d = self.size;
        if d < 6.0 {
            return (d / 4.0, d / 8.0);
        }
        KEYS.iter().find(|(up_to, _, _)| d <= *up_to).map_or((d / 4.0, d / 16.0), |&(_, b, t)| (b, t))
    }

    /// The largest distance from the bore's centre to its edge: what the part around it must clear.
    pub fn reach(&self) -> f64 {
        let s = self.drawn();
        match self.shape {
            Shape::Round | Shape::D | Shape::DoubleD => s / 2.0,
            Shape::Hex => s / 3f64.sqrt(),
            Shape::Square => s / 2f64.sqrt(),
            Shape::Keyway => {
                let (b, t) = self.key();
                ((s / 2.0 + t + self.clearance / 2.0).powi(2) + ((b + self.clearance) / 2.0).powi(2)).sqrt()
            }
        }
    }

    /// How far the bore's wall is from its centre along `toward`, an angle in radians from +X in
    /// the drawing's plane, for an outline turned by `turn` (as `outline` takes it). A set screw
    /// bears here, so its hole must reach this far, not the bore's `reach`: a flat, a hexagon's
    /// flat and a keyway's top are nearer the centre than the bore's farthest point.
    ///
    /// For a keyway, a direction that enters the slot's mouth but meets its side wall before its top
    /// returns the round radius: deeper than the wall it hits, which is safe for a set screw.
    pub fn wall(&self, toward: f64, turn: f64) -> f64 {
        let r = self.drawn() / 2.0;
        let a = toward - turn;
        let (s, c) = a.sin_cos();
        // The line y = `at` hit along the direction, when it is hit inside the round.
        let flat = |at: f64, along: f64| if along > 1e-12 && at / along < r { at / along } else { r };
        match self.shape {
            Shape::Round => r,
            Shape::D => flat((self.flat_drawn() - r).min(r * 0.999), s),
            Shape::DoubleD => flat((self.flat_drawn() / 2.0).min(r * 0.999), s.abs()),
            Shape::Hex => r / (a.rem_euclid(PI / 3.0) - PI / 6.0).cos(),
            Shape::Square => r / s.abs().max(c.abs()),
            Shape::Keyway => {
                let (b, t) = self.key();
                let top = r + t + self.clearance / 2.0;
                let half = (b + self.clearance) / 2.0;
                if s > 1e-12 && (top * c / s).abs() <= half {
                    top / s
                } else {
                    r
                }
            }
        }
    }

    /// Refuses a bore that is not a shape (a flat outside the shaft), or that reaches within a
    /// tenth of `room` of it: `room` is the radius the part has for it, such as its root circle.
    pub fn check(&self, keys: &BoreKeys, room: f64) -> Result<(), Failure> {
        if !self.is_some() {
            return Ok(());
        }
        if matches!(self.shape, Shape::D | Shape::DoubleD) && self.flat > 0.0 {
            let least = if self.shape == Shape::D { 0.5 * self.size } else { 0.2 * self.size };
            if !(self.flat > least && self.flat < self.size) {
                return Err(Failure::Input(keys.flat, format!("must be 0 (automatic) or between {least:.3} and {:.3} mm, the shaft's diameter", self.size)));
            }
        }
        let most = 0.9 * room;
        if self.reach() >= most {
            let what = match self.shape {
                Shape::Hex | Shape::Square => "its corners reach",
                Shape::Keyway => "its keyway reaches",
                _ => "it reaches",
            };
            return Err(Failure::Input(keys.size, format!("is too large: {what} {:.3} mm from the centre, and {most:.3} mm is the most that leaves a wall", self.reach())));
        }
        Ok(())
    }

    /// The bore's outline about `centre`, turned by `turn` radians; nothing when there is no bore.
    /// A flat, a hexagon's flat and a keyway face +Y before the turn.
    pub fn outline(&self, centre: P, turn: f64) -> Outline {
        if !self.is_some() {
            return Vec::new();
        }
        let r = self.drawn() / 2.0;
        let pieces: Outline = match self.shape {
            Shape::Round => vec![Piece::Circle { c: [0.0, 0.0], r }],
            Shape::D => {
                // The flat lies at y = flat - r above the centre.
                let y = (self.flat_drawn() - self.drawn() / 2.0).min(r * 0.999);
                let a = (y / r).asin();
                vec![arc(r, PI - a, 2.0 * PI + a), Piece::Line(vec![polar(r, a), polar(r, PI - a)])]
            }
            Shape::DoubleD => {
                let y = (self.flat_drawn() / 2.0).min(r * 0.999);
                let a = (y / r).asin();
                vec![arc(r, -a, a), Piece::Line(vec![polar(r, a), polar(r, PI - a)]), arc(r, PI - a, PI + a), Piece::Line(vec![polar(r, PI + a), polar(r, -a)])]
            }
            Shape::Hex => {
                let corner = self.drawn() / 3f64.sqrt();
                vec![polygon(&(0..6).map(|k| polar(corner, PI / 3.0 * f64::from(k))).collect::<Vec<_>>())]
            }
            Shape::Square => vec![polygon(&[[r, r], [-r, r], [-r, -r], [r, -r]])],
            Shape::Keyway => {
                let (b, t) = self.key();
                let half = (b + self.clearance) / 2.0;
                let top = r + t + self.clearance / 2.0;
                // Where the keyway's sides leave the bore.
                let a = (half / r).min(0.999).acos();
                vec![arc(r, PI - a, 2.0 * PI + a), Piece::Line(vec![polar(r, a), [half, top], [-half, top], polar(r, PI - a)])]
            }
        };
        crate::outline::moved(&pieces, Move::at(turn, centre))
    }

    /// The bore's outline about `centre` in a part split in two along a plane through the bore's
    /// axis, each half printed lying on its cut: the cut along X, one half's print direction +Y
    /// and the other's −Y. So no roof leans more than 45° from vertical, either way up:
    /// - a round bore is a teardrop both ways ([`crate::kit::teardrop`]): pointed under 5 mm,
    ///   flat-topped from 5 mm, a bridge 0.83 × its radius wide; one of 3 mm or less stays round;
    /// - a flat stays a flat roof, a bridge, where the circle meets it within 45° of vertical;
    ///   past that the circle runs on to it at 45°: a D's flat (+Y) and a double D's;
    /// - a keyway (+Y) keeps its slot, the circle's shoulders beside it rising to it at 45°;
    /// - a hexagon already lies with a flat on top, and a square is turned 45°, a diamond.
    ///
    /// The flats and the keyway face +Y, as [`Bore::outline`] draws them unturned. Nothing when
    /// there is no bore.
    pub fn lying_outline(&self, centre: P) -> Outline {
        if !self.is_some() {
            return Vec::new();
        }
        let r = self.drawn() / 2.0;
        if self.drawn() <= LYING_ROUND {
            return self.outline(centre, 0.0);
        }
        // A round roof's height: a point under 5 mm, flat-topped from 5 mm.
        let round = Roof::Up(if self.drawn() < LYING_POINTED { std::f64::consts::SQRT_2 * r } else { r });
        let pieces = match self.shape {
            Shape::Round => lying_round(r, round, round),
            Shape::D => lying_round(r, Roof::Up((self.flat_drawn() - self.drawn() / 2.0).min(r * 0.999)), round),
            Shape::DoubleD => {
                let flat = Roof::Up((self.flat_drawn() / 2.0).min(r * 0.999));
                lying_round(r, flat, flat)
            }
            Shape::Keyway => {
                let (b, t) = self.key();
                lying_round(r, Roof::Slot { half: (b + self.clearance) / 2.0, top: r + t + self.clearance / 2.0 }, round)
            }
            Shape::Hex => return self.outline(centre, 0.0),
            Shape::Square => return self.outline(centre, PI / 4.0),
        };
        crate::outline::moved(&pieces, Move::at(0.0, centre))
    }

    pub fn describe(&self) -> Value {
        if !self.is_some() {
            return Value::Null;
        }
        let shape = match self.shape {
            Shape::Round => "round",
            Shape::D => "d",
            Shape::DoubleD => "double_d",
            Shape::Hex => "hex",
            Shape::Square => "square",
            Shape::Keyway => "keyway",
        };
        let mut out = json!({"shape": shape, "size_mm": self.size, "drawn_mm": self.drawn()});
        match self.shape {
            Shape::D | Shape::DoubleD => out["across_flat_mm"] = json!(((self.flat_drawn() - self.clearance) * 1e6).round() / 1e6),
            Shape::Keyway => {
                let (b, t) = self.key();
                out["key_width_mm"] = json!(b);
                out["keyway_depth_mm"] = json!(t);
            }
            _ => {}
        }
        out
    }
}

/// A bore lying flat of this drawn size or less prints round (the plan, section 5.1).
const LYING_ROUND: f64 = 3.0;
/// A teardrop under this drawn size is pointed; one of it or more is flat-topped
/// ([`crate::kit::Tip`]).
const LYING_POINTED: f64 = 5.0;

/// What closes a lying bore's circle on one side, as if that side were on top (+Y).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Roof {
    /// A flat this high, or a point at √2 r: the circle runs on to it at 45° from where it would
    /// lean further, or meets it within 45° of vertical.
    Up(f64),
    /// A keyway's slot, `half` wide each side of the axis, its top this high.
    Slot { half: f64, top: f64 },
}

/// Where the circle of radius `r` stops below `roof`, as an angle from +X up to at most 45°, and
/// the run over the top from there to its mirror image, right to left.
fn roof_run(r: f64, roof: Roof) -> (f64, Vec<P>) {
    let corner = std::f64::consts::FRAC_PI_4;
    // Where a 45° side from the circle's 45° point reaches height `h`: x = √2 r − h.
    let across = |h: f64| std::f64::consts::SQRT_2 * r - h;
    match roof {
        Roof::Up(h) if h <= r * corner.sin() => {
            let a = (h / r).asin();
            (a, vec![polar(r, a), polar(r, PI - a)])
        }
        Roof::Up(h) if across(h) < 1e-9 => (corner, vec![polar(r, corner), [0.0, h], polar(r, PI - corner)]),
        Roof::Up(h) => (corner, vec![polar(r, corner), [across(h), h], [-across(h), h], polar(r, PI - corner)]),
        Roof::Slot { half, top } if half >= r * corner.cos() => {
            let a = (half / r).acos();
            (a, vec![polar(r, a), [half, top], [-half, top], polar(r, PI - a)])
        }
        Roof::Slot { half, top } if across(half) <= top => {
            (corner, vec![polar(r, corner), [half, across(half)], [half, top], [-half, top], [-half, across(half)], polar(r, PI - corner)])
        }
        Roof::Slot { top, .. } => roof_run(r, Roof::Up(top)),
    }
}

/// A circle of radius `r` about the origin closed by `top` on +Y and `bottom` on −Y: the two
/// arcs at its sides, each within 45° of vertical, and the runs over its top and under its bottom.
fn lying_round(r: f64, top: Roof, bottom: Roof) -> Outline {
    let (a_top, over) = roof_run(r, top);
    let (a_bottom, under) = roof_run(r, bottom);
    // The run under the bottom, mirrored from the top, left to right: its ends exactly the arcs'.
    let mut under: Vec<P> = under.iter().rev().map(|p| [p[0], -p[1]]).collect();
    let last = under.len() - 1;
    (under[0], under[last]) = (polar(r, PI + a_bottom), polar(r, -a_bottom));
    vec![arc(r, -a_bottom, a_top), Piece::Line(over), arc(r, PI - a_top, PI + a_bottom), Piece::Line(under)]
}

/// A boss on a gear's face, round the bore, for a set screw or simply more grip on the shaft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hub {
    pub height: f64,
    pub diameter: f64,
}

pub fn hub_fields() -> Vec<Field> {
    vec![
        num("hub", "Hub height (mm, 0 = none)", 0.0, 0.0, FAR)
            .help("A boss this many mm high on the top face, round the bore, for a set screw or more grip on the shaft. 0: none; 5 to 8 is usual"),
        num("hub_diameter", "Hub diameter (mm, 0 = auto)", 0.0, 0.0, FAR).help("The boss's diameter in mm. Automatic: twice the bore, at least the bore plus 6 mm").when(When::NonZero("hub")),
    ]
}

impl Hub {
    /// The hub an entry's inputs ask for, round `bore`, on a part whose face has `room` mm of
    /// radius for it (its root circle).
    pub fn of(p: &Params, bore: &Bore, room: f64) -> Result<Option<Hub>, Failure> {
        let height = p.num("hub");
        if height <= 0.0 {
            return Ok(None);
        }
        let given = p.num("hub_diameter");
        let least = 2.0 * bore.reach() + 2.0;
        let diameter = if given > 0.0 { given } else { (2.0 * bore.size).max(bore.size + 6.0).max(least).min(2.0 * room) };
        if diameter < least || diameter > 2.0 * room + 1e-9 {
            return Err(Failure::Input("hub_diameter", format!("must be 0 (automatic) or {least:.3} to {:.3} mm: a wall round the bore, within the gear's root circle", 2.0 * room)));
        }
        Ok(Some(Hub { height, diameter }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{enclosed_area, loops, reach};

    fn bore(shape: Shape, size: f64) -> Bore {
        Bore { shape, size, flat: 0.0, clearance: 0.0 }
    }

    #[test]
    fn every_shape_is_one_closed_loop_of_the_right_size() {
        let r: f64 = 2.5;
        let cases = [
            (bore(Shape::Round, 5.0), PI * r * r),
            // A hexagon 5 across flats: 6 triangles of height 2.5.
            (bore(Shape::Hex, 5.0), 2.0 * 3f64.sqrt() * r * r),
            (bore(Shape::Square, 5.0), 25.0),
        ];
        for (b, want) in cases {
            let o = b.outline([0.0, 0.0], 0.0);
            assert_eq!(loops(&o, 0.01).len(), 1, "{:?}", b.shape);
            assert!((enclosed_area(&o, 0.0005) - want).abs() < 1e-3, "{:?}: {}", b.shape, enclosed_area(&o, 0.0005));
            assert!((reach(&o) - b.reach()).abs() < 1e-6, "{:?}", b.shape);
        }
        // A 5 mm D shaft 4.5 across its flat: the circle less a segment 0.5 deep.
        let d = Bore { flat: 4.5, ..bore(Shape::D, 5.0) };
        let segment = |h: f64| r * r * ((r - h) / r).acos() - (r - h) * (2.0 * r * h - h * h).sqrt();
        let o = d.outline([0.0, 0.0], 0.0);
        assert_eq!(loops(&o, 0.01).len(), 1);
        assert!((enclosed_area(&o, 0.0005) - (PI * r * r - segment(0.5))).abs() < 1e-3);
        // The flat faces +Y: the highest point is 2 above the centre.
        let top = o.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
        assert!((top - 2.0).abs() < 1e-9);
        // A double D 3 between its flats.
        let dd = Bore { flat: 3.0, ..bore(Shape::DoubleD, 5.0) };
        let o = dd.outline([0.0, 0.0], 0.0);
        assert_eq!(loops(&o, 0.01).len(), 1);
        assert!((enclosed_area(&o, 0.0005) - (PI * r * r - 2.0 * segment(1.0))).abs() < 1e-3);
        // A keyway on an 8 mm bore: 2 wide, 1 deep above the bore (DIN 6885).
        let k = bore(Shape::Keyway, 8.0);
        assert_eq!(k.key(), (2.0, 1.0));
        let o = k.outline([0.0, 0.0], 0.0);
        assert_eq!(loops(&o, 0.01).len(), 1);
        let top = o.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
        assert!((top - 5.0).abs() < 1e-9);
        assert_eq!(bore(Shape::Keyway, 20.0).key(), (6.0, 2.8));
        assert_eq!(bore(Shape::Keyway, 4.0).key(), (1.0, 0.5));
    }

    #[test]
    fn the_wall_along_a_direction_is_the_flat_for_a_screw_facing_it() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} vs {b}");
        let up = PI / 2.0;
        near(bore(Shape::Round, 5.0).wall(up, 0.0), 2.5);
        // A 5 mm D, 4.5 across its flat: the flat is 2 above the centre, the round 2.5 below it.
        let d = Bore { flat: 4.5, ..bore(Shape::D, 5.0) };
        near(d.wall(up, 0.0), 2.0);
        near(d.wall(-up, 0.0), 2.5);
        near(d.wall(0.0, 0.0), 2.5);
        // Turned half a turn, as OmiWheels' hub does: the flat faces -Y.
        near(d.wall(-up, PI), 2.0);
        near(d.wall(up, PI), 2.5);
        // A quarter turn either way: turned by -90° the flat faces +X, by +90° it faces -X, so a
        // screw along +X meets the flat for -90° and the round for +90° (a flipped sign fails here).
        near(d.wall(0.0, -PI / 2.0), 2.0);
        near(d.wall(0.0, PI / 2.0), 2.5);
        // Clearance moves the flat out by half of it.
        near(Bore { clearance: 0.2, ..d }.wall(up, 0.0), 2.1);
        // A double D 3 between its flats: 1.5 up or down, the round across.
        let dd = Bore { flat: 3.0, ..bore(Shape::DoubleD, 5.0) };
        near(dd.wall(up, 0.0), 1.5);
        near(dd.wall(-up, 0.0), 1.5);
        near(dd.wall(0.0, 0.0), 2.5);
        // A hexagon 5 across flats: 2.5 to a flat (up), the corner radius to a corner (along X).
        let h = bore(Shape::Hex, 5.0);
        near(h.wall(up, 0.0), 2.5);
        near(h.wall(0.0, 0.0), 5.0 / 3f64.sqrt());
        near(h.wall(0.0, 0.0), h.reach());
        // A square 5 across: 2.5 to a side, the half diagonal to a corner.
        let q = bore(Shape::Square, 5.0);
        near(q.wall(up, 0.0), 2.5);
        near(q.wall(PI / 4.0, 0.0), q.reach());
        // A keyway on 8 mm: its top is 5 above the centre; away from it, the round.
        let k = bore(Shape::Keyway, 8.0);
        near(k.wall(up, 0.0), 5.0);
        near(k.wall(-up, 0.0), 4.0);
        near(k.wall(0.0, 0.0), 4.0);
    }

    #[test]
    fn clearance_grows_every_shape_and_placement_moves_it() {
        let tight = bore(Shape::Hex, 5.0);
        let loose = Bore { clearance: 0.2, ..tight };
        assert!((loose.reach() - 5.2 / 3f64.sqrt()).abs() < 1e-12);
        let d = Bore { clearance: 0.2, flat: 4.5, ..bore(Shape::D, 5.0) };
        let top = d.outline([0.0, 0.0], 0.0).iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
        // The flat moves out by half the clearance, as the round part does.
        assert!((top - 2.1).abs() < 1e-9, "{top}");
        // Turned a quarter and shifted: the flat faces -X about (10, 0).
        let turned = d.outline([10.0, 0.0], PI / 2.0);
        let left = turned.iter().flat_map(|p| p.sample(0.01)).map(|p| p[0]).fold(f64::MAX, f64::min);
        assert!((left - 7.9).abs() < 1e-9, "{left}");
        assert!(Bore::NONE.outline([0.0, 0.0], 0.0).is_empty());
    }

    #[test]
    fn a_bore_lying_down_has_no_roof_past_45_degrees_either_way_up() {
        use crate::outline::clearance;
        let shapes = [
            bore(Shape::Round, 5.0),
            bore(Shape::Round, 4.0),
            bore(Shape::Round, 12.0),
            Bore { flat: 4.5, ..bore(Shape::D, 5.0) },
            Bore { flat: 4.0, ..bore(Shape::D, 8.0) },
            bore(Shape::DoubleD, 5.0),
            Bore { flat: 4.6, ..bore(Shape::DoubleD, 5.0) },
            bore(Shape::Keyway, 8.0),
            bore(Shape::Keyway, 20.0),
            bore(Shape::Hex, 5.0),
            bore(Shape::Square, 5.0),
        ];
        for b in shapes.map(|b| Bore { clearance: 0.35, ..b }) {
            let lying = b.lying_outline([0.0, 0.0]);
            let pts = &loops(&lying, 0.01)[..];
            assert_eq!(pts.len(), 1, "{b:?}: one closed loop");
            let pts = &pts[0];
            // The shaft goes in: the bore as drawn lies within it (a square turned 45°).
            let turn = if b.shape == Shape::Square { PI / 4.0 } else { 0.0 };
            for q in b.outline([0.0, 0.0], turn).iter().flat_map(|p| p.sample(0.01)) {
                assert!(clearance(&lying, q) > -1e-6, "{b:?}: {q:?} lies outside");
            }
            // Each side of the loop either leans 45° from vertical or less, or is the flat at the
            // very top or bottom: a bridge.
            let (top, bottom) = pts.iter().fold((f64::MIN, f64::MAX), |(t, l), p| (t.max(p[1]), l.min(p[1])));
            for k in 0..pts.len() {
                let (p, q) = (pts[k], pts[(k + 1) % pts.len()]);
                let (dx, dy) = ((q[0] - p[0]).abs(), (q[1] - p[1]).abs());
                let flat = dy < 1e-9 && ((p[1] - top).abs() < 1e-9 || (p[1] - bottom).abs() < 1e-9);
                assert!(flat || dx <= dy * (1.0 + 1e-6) + 1e-9, "{b:?}: {p:?} to {q:?} leans {:.2} degrees", dx.atan2(dy).to_degrees());
            }
        }
        // A round bore of 5 mm and more is flat-topped, its flat 0.83 × its radius wide; under
        // 5 mm it comes to a point √2 × its radius up; 3 mm or less stays round.
        let lying = |b: Bore| b.lying_outline([0.0, 0.0]);
        let top = |o: &Outline| o.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
        let r = 5.35 / 2.0;
        let five = lying(Bore { clearance: 0.35, ..bore(Shape::Round, 5.0) });
        assert!((top(&five) - r).abs() < 1e-9);
        let flat: Vec<P> = five.iter().flat_map(|p| p.sample(0.01)).filter(|p| (p[1] - r).abs() < 1e-9).collect();
        let width = flat.iter().map(|p| p[0]).fold(f64::MIN, f64::max) - flat.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
        assert!((width - crate::kit::teardrop_flat(r)).abs() < 1e-9, "{width}");
        let four = lying(Bore { clearance: 0.35, ..bore(Shape::Round, 4.0) });
        assert!((top(&four) - std::f64::consts::SQRT_2 * 4.35 / 2.0).abs() < 1e-9);
        assert_eq!(lying(Bore { clearance: 0.35, ..bore(Shape::Round, 2.5) }), vec![Piece::Circle { c: [0.0, 0.0], r: 2.85 / 2.0 }]);
        // A D keeps its flat on top, wider where the circle met it past 45°, and its round side
        // flat-topped too, 5.35 mm across; a 4 mm D's comes to a point.
        let d = lying(Bore { clearance: 0.35, flat: 4.5, ..bore(Shape::D, 5.0) });
        let bottom = |o: &Outline| o.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MAX, f64::min);
        assert!((top(&d) - (4.85 - r)).abs() < 1e-9 && (bottom(&d) + r).abs() < 1e-9);
        let small = lying(Bore { clearance: 0.35, flat: 3.5, ..bore(Shape::D, 4.0) });
        assert!((bottom(&small) + std::f64::consts::SQRT_2 * 4.35 / 2.0).abs() < 1e-9);
        // Placed about a centre, and nothing without a bore.
        let moved = Bore { clearance: 0.35, ..bore(Shape::Round, 5.0) }.lying_outline([10.0, 0.0]);
        assert!((reach(&moved) - (10.0 + r)).abs() < 1e-6);
        assert!(Bore::NONE.lying_outline([0.0, 0.0]).is_empty());
    }

    #[test]
    fn a_bore_must_leave_a_wall_and_a_flat_must_be_on_the_shaft() {
        assert!(bore(Shape::Round, 8.0).check(&BORE, 10.0).is_ok());
        assert!(matches!(bore(Shape::Round, 18.0).check(&BORE, 10.0), Err(Failure::Input("bore", _))));
        // A hexagon's corners reach further than its flats.
        assert!(bore(Shape::Round, 15.0).check(&BORE, 10.0).is_ok());
        assert!(matches!(bore(Shape::Hex, 16.0).check(&MATE_BORE, 10.0), Err(Failure::Input("mate_bore", _))));
        for flat in [5.0, 6.0, 2.0] {
            assert!(matches!(Bore { flat, ..bore(Shape::D, 5.0) }.check(&BORE, 10.0), Err(Failure::Input("bore_flat", _))), "{flat}");
        }
        assert!(Bore { flat: 4.5, ..bore(Shape::D, 5.0) }.check(&BORE, 10.0).is_ok());
        assert!(Bore::NONE.check(&BORE, 0.1).is_ok());
    }

    #[test]
    fn printing_leaves_room() {
        assert_eq!(print_backlash(2.0), 0.1);
        assert_eq!(print_backlash(5.0), 0.2);
        assert_eq!(print_backlash(0.5), 0.1);
    }

    #[test]
    fn a_printed_hole_takes_the_hole_compensation_and_its_fit_class() {
        use crate::schema::Entry;
        let e = Entry { name: "t", title: "T", ribbon: "T", group: "Gears", icon: "icons/t.svg", job: false, read: false, hook: false, fields: fit_fields(Some("Backlash (mm)")) };
        let fit = |values: Value, printer: &Printer| Fit::of(&Params::check(&e, &values).unwrap(), 2.0, printer);
        let loose = Printer { hole_comp: 0.35, ..Printer::default() };
        // The P2S: a bore on its shaft 0.2 + 0.15 (snug), a hole a part turns on 0.2 + 0.35
        // (sliding), a bearing's seat 0.2 − 0.05 (press).
        assert_eq!(fit(json!({}), &Printer::default()), Fit { backlash: 0.1, clearance: 0.35, running: 0.55, seat: 0.15, name: "print" });
        assert_eq!(fit(json!({}), &loose), Fit { backlash: 0.1, clearance: 0.5, running: 0.7, seat: 0.3, name: "print" });
        // A slicer that compensates its holes still leaves each fit its room.
        let compensated = Printer { hole_comp: 0.0, ..Printer::default() };
        assert_eq!(fit(json!({}), &compensated), Fit { backlash: 0.1, clearance: 0.15, running: 0.35, seat: -0.05, name: "print" });
        // Machined and custom fits never look at the printer: their bore clearance, and 0.1 more
        // for a part that turns.
        assert_eq!(fit(json!({"fit": "exact"}), &loose), Fit { backlash: 0.0, clearance: 0.0, running: 0.1, seat: 0.0, name: "exact" });
        assert_eq!(fit(json!({"fit": "custom", "backlash": 0.05, "clearance": 0.1}), &loose), Fit { backlash: 0.05, clearance: 0.1, running: 0.2, seat: 0.1, name: "custom" });
        assert_eq!(fit(json!({"fit": "custom"}), &loose).clearance, PRINT_CLEARANCE);
        assert_eq!(fit(json!({}), &Printer::default()).describe(), json!({"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.35, "running_clearance_mm": 0.55}));
        let printed = |values: Value| Fit::printed(&Params::check(&e, &values).unwrap());
        assert!(printed(json!({})) && printed(json!({"fit": "print"})));
        assert!(!printed(json!({"fit": "exact"})) && !printed(json!({"fit": "custom"})));
        // A custom fit is a printer's of one's own: its part prints as a printed one does.
        let made = |values: Value| fit(values, &Printer::default()).made_by_printing();
        assert!(made(json!({})) && made(json!({"fit": "custom"})) && !made(json!({"fit": "exact"})));
    }
}
