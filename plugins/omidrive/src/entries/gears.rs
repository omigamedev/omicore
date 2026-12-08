//! The gears the differentials, gearboxes and axles are made of, each built as a part of its own
//! from omicore's tooth geometry (`omicore::gear`, `omicore::tooth`): straight bevel gears and spur
//! gears. Nothing here draws a tooth: it turns omicore's outlines into features, as OmiGears does.
//!
//! A bevel gear's teeth are omicore's section lofted to the cone's apex, then cut to the gear's
//! turned blank. One whose pitch cone leans more than 45° from its axis (a side gear, a ring)
//! prints on its back face, as OmiGears prints bevel gears: its back cone then leans less than 45°
//! from vertical. A flatter one (a spider, a pinion) would hang its back cone out past 45° there,
//! so its blank is cut flat across its toe, just past the tips, and it prints on that, upside
//! down: its flanks and tips then lean at the pitch cone's angle, and its back cone faces up.

use super::{extrude, round, Op};
use crate::Failure;
use omicore::bore::{Bore, Shape};
use omicore::gear::{BevelGear, Blank, SpurGear};
use omicore::grain::{self, Load};
use omicore::model::{Run, V3};
use omicore::outline::{polygon, Piece, P};
use omicore::sketch::{Plane, Sketch};
use serde_json::json;

/// The points a preview draws each bevel flank through: straight flanks, one face each, which
/// SolidCraft cuts to the blank several times faster (OmiGears' choice).
const PREVIEW_FLANK_POINTS: u32 = 2;

/// The flattest pitch cone, degrees from the axis, whose straight teeth a preview lofts to a
/// section beyond the toe rather than to the apex point (OmiGears' choice).
const PREVIEW_STOPPED_LOFT: f64 = 60.0;

/// A refusal of omicore's gear geometry, blamed on the entry's own field for it.
pub type Blame = fn(&'static str) -> &'static str;

/// A straight bevel gear, checked and ready to build.
#[derive(Clone, Debug)]
pub struct Bevel {
    pub stem: String,
    pub gear: BevelGear,
    pub blank: Blank,
    /// The blank's half section as it is cut: omicore's, or cut flat across the toe.
    pub corners: Vec<P>,
    /// Whether it prints on the flat across its toe, upside down.
    pub toe_down: bool,
    section: Vec<Piece>,
    toe: Option<Vec<Piece>>,
    /// Its bore: a round one is part of the turned blank, any other shape is cut through it.
    pub bore: Bore,
}

impl Bevel {
    /// Checks the gear and its bore, `wall` at least round the bore, and draws its teeth's section,
    /// before any command. `blame` names the entry's field for each of omicore's refusals; `field`
    /// is the bore's. A preview draws the flanks straight.
    pub fn of(stem: String, mut gear: BevelGear, bore: Bore, blame: Blame, field: &'static str, wall: f64, preview: bool) -> Result<Bevel, Failure> {
        let refuse = |(f, why): (&'static str, String)| Failure::Input(blame(f), why);
        gear.validate().map_err(refuse)?;
        let points = gear.auto_points();
        gear.flank_points = if preview { points.min(PREVIEW_FLANK_POINTS) } else { points };
        let in_blank = if bore.shape == Shape::Round { 2.0 * bore.reach() } else { 0.0 };
        let blank = gear.blank(in_blank).map_err(refuse)?;
        let toe_down = gear.pitch_angle().to_degrees() < 45.0;
        let corners = if toe_down {
            // Across the toe at the height of the corner beyond the toe's tips.
            let c = &blank.corners;
            vec![[c[0][0], c[2][1]], c[2], c[3], c[4], c[5]]
        } else {
            blank.corners.clone()
        };
        let mut b = Bevel { stem, gear, blank, corners, toe_down, section: Vec::new(), toe: None, bore };
        let room = b.room();
        if bore.reach() + wall > room + 1e-9 {
            return Err(Failure::Input(field, format!("is {} mm: the {} has {:.2} mm from its axis to its roots there, which leaves no {wall} mm wall round it", bore.size, b.stem.to_lowercase(), room)));
        }
        let (from, to) = b.blank.sweep;
        b.section = b.gear.section_pieces(b.blank.apex_height - from, 0.0).map_err(refuse)?;
        let stopped = preview && b.gear.pitch_angle().to_degrees() <= PREVIEW_STOPPED_LOFT;
        if stopped {
            b.toe = Some(b.gear.section_pieces(b.blank.apex_height - to, 0.0).map_err(refuse)?);
        }
        Ok(b)
    }

    /// The cone's apex above the back face, on the axis: where the mating gears' axes meet.
    pub fn apex(&self) -> f64 {
        self.blank.apex_height
    }

    /// The gear's height, from its back face to its highest point: the toe's flat, or the corner
    /// beyond the toe's tips.
    pub fn height(&self) -> f64 {
        self.corners.iter().map(|c| c[1]).fold(0.0, f64::max)
    }

    /// The flat across the toe's height above the back face, for a gear that prints on it.
    pub fn toe_z(&self) -> f64 {
        self.corners[0][1]
    }

    /// The radius of the teeth's roots `z` above the back face.
    pub fn root_at(&self, z: f64) -> f64 {
        (self.apex() - z).max(0.0) * self.gear.root_angle().tan()
    }

    /// The back face's outer radius: the flat ring the back cone starts from.
    pub fn back_radius(&self) -> f64 {
        self.corners[self.corners.len() - 2][0]
    }

    /// The heel's tip radius: the gear's outside.
    pub fn outside(&self) -> f64 {
        self.blank.heel_tip[0]
    }

    /// The front face's radius, inside the toe, of a gear that prints on its back face: what a hub
    /// on it may reach.
    pub fn front_radius(&self) -> f64 {
        if self.toe_down {
            self.root_at(self.toe_z())
        } else {
            self.blank.corners[1][0]
        }
    }

    /// The front face's height above the back face, of a gear printed on its back face.
    pub fn front_z(&self) -> f64 {
        self.blank.corners[1][1]
    }

    /// How far from the axis a bore may reach: the thinnest of the faces it runs between.
    pub fn room(&self) -> f64 {
        if self.toe_down {
            self.root_at(self.toe_z()).min(self.back_radius())
        } else {
            self.blank.face_radius
        }
    }

    /// A point well inside the face it prints on, in its own frame: on the toe's flat, or on the
    /// back face, midway between the bore and the face's edge, at angle `at` from +X.
    pub fn print_point(&self, at: f64) -> V3 {
        let inner = if self.bore.is_some() { self.bore.reach() } else { 0.0 };
        let (r, z) = if self.toe_down { ((inner + self.room()) / 2.0, self.toe_z()) } else { ((inner + self.back_radius()) / 2.0, 0.0) };
        [round(r * at.cos()), round(r * at.sin()), round(z)]
    }

    /// Its teeth, bent by their mate's push: a tooth stands out of the pitch cone, square to it,
    /// leaning the pitch angle from the layers of a gear printed on either face. A flat cone's teeth
    /// lie in them; a steep one's (a ring's, a side gear's) stand.
    pub fn teeth(&self) -> Load {
        let d = self.gear.pitch_angle();
        grain::bend("the teeth", [d.cos(), 0.0, d.sin()])
    }

    /// Builds it as a part of its own, about its own origin, standing on its back face with a tooth
    /// on +X at the heel: the teeth lofted to the apex (or, in a preview, to a section beyond the
    /// toe), cut to the blank, and a bore of any shape but round cut through. Its print face is the
    /// caller's to mark, once what it adds is cut. Returns the part's index and name.
    pub fn build(&self, run: &mut Run) -> Result<(usize, String), Failure> {
        let (part, name) = run.part(&self.stem)?;
        let (from, to) = self.blank.sweep;
        let section = run.sketch(&Sketch::of(format!("{name} section"), Plane::Across(from), &self.section))?;
        let end = match &self.toe {
            Some(toe) => json!({"sketch": run.sketch(&Sketch::of(format!("{name} apex"), Plane::Across(to), toe))?}),
            None => json!({"sketch": run.sketch(&Sketch::new(format!("{name} apex"), Plane::Across(self.blank.apex_height)))?, "point": "origin"}),
        };
        run.feature("solid.loft", json!({"sections": [{"sketch": section}, end], "operation": "new", "name": format!("{name} teeth"), "body_name": name}))?;
        let outline = run.sketch(&Sketch::of(format!("{name} blank"), Plane::Axial, &[polygon(&self.corners)]))?;
        let body = run.body();
        run.feature("solid.revolve", json!({"sketch": outline, "axis": "y", "operation": "intersect", "targets": [body], "name": name}))?;
        if self.bore.is_some() && self.bore.shape != Shape::Round {
            extrude(run, &name, "bore", Plane::Across(-0.5), &self.bore.outline([0.0, 0.0], 0.0), self.height() + 1.0, Op::Cut, json!({}))?;
        }
        Ok((part, name))
    }
}

/// A spur gear, checked and ready to build: straight teeth with a 0.3 module root fillet, as
/// OmiGears' trains have them.
#[derive(Clone, Debug)]
pub struct Spur {
    pub stem: String,
    pub gear: SpurGear,
    pub face: f64,
    pub bore: Bore,
}

impl Spur {
    /// A gear of `teeth` at `module` (normal, 20°), `face` wide, the printer's `backlash`.
    pub fn new(stem: String, teeth: u32, module: f64, pressure_angle: f64, backlash: f64, face: f64, bore: Bore) -> Spur {
        let gear = SpurGear { teeth, module, pressure_angle, helix_angle: 0.0, backlash, flank_points: 8, mods: omicore::gear::Mods { root_fillet: 0.3, ..Default::default() } };
        Spur { stem, gear, face, bore }
    }

    /// The root circle's radius.
    pub fn root(&self) -> f64 {
        self.gear.circles().root
    }

    /// The tip circle's radius.
    pub fn tip(&self) -> f64 {
        self.gear.circles().tip
    }

    pub fn pitch(&self) -> f64 {
        self.gear.circles().pitch
    }

    /// Refuses teeth omicore cannot draw, blaming `teeth`, and a bore with less than `wall` to the
    /// roots, blaming `field`.
    pub fn check(&self, teeth: &'static str, field: &'static str, wall: f64) -> Result<(), Failure> {
        self.gear.outline(0.0).map_err(|(_, why)| Failure::Input(teeth, why))?;
        if self.bore.is_some() && self.bore.reach() + wall > self.root() + 1e-9 {
            return Err(Failure::Input(field, format!("is {} mm: the {} has {:.2} mm from its axis to its roots, which leaves no {wall} mm wall round it", self.bore.size, self.stem.to_lowercase(), self.root())));
        }
        Ok(())
    }

    /// Builds it as a part of its own, lying flat on its own origin, a tooth on +X turned by
    /// `turn`: its teeth and bore extruded `face` up. Its print face is the caller's to mark.
    pub fn build(&self, run: &mut Run, turn: f64) -> Result<(usize, String), Failure> {
        let (part, name) = run.part(&self.stem)?;
        let points = if run.preview()? { omicore::tooth::LEAST_FIT_POINTS as u32 } else { self.gear.flank_points };
        let mut pieces = SpurGear { flank_points: points, ..self.gear.clone() }.outline(turn).map_err(|(f, why)| Failure::Input(f, why))?;
        pieces.extend(self.bore.outline([0.0, 0.0], 0.0));
        extrude(run, &name, "teeth", Plane::Across(0.0), &pieces, self.face, Op::New, json!({}))?;
        Ok((part, name))
    }

    /// Its teeth, bent by their mate's push: lying flat, each stands out from the axis in the layers.
    pub fn teeth(&self) -> Load {
        grain::bend("the teeth", grain::X)
    }

    /// A point on the face it lies on, midway between the bore and the roots, at angle `at`.
    pub fn print_point(&self, at: f64) -> V3 {
        let inner = if self.bore.is_some() { self.bore.reach() } else { 0.0 };
        let r = (inner + self.root()) / 2.0;
        [round(r * at.cos()), round(r * at.sin()), 0.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bevel(teeth: u32, mate: u32, module: f64, bore: f64) -> Result<Bevel, Failure> {
        let g = BevelGear { teeth, mate_teeth: mate, module, pressure_angle: 20.0, backlash: 0.1, flank_points: 8, face_width: 0.0, back_thickness: 0.0 };
        Bevel::of("Spider".into(), g, Bore::round(bore, 0.55), |f| f, "pin", 0.9, false)
    }

    #[test]
    fn flat_cones_print_on_their_toe_and_steep_ones_on_their_back() {
        // A 10 tooth spider on 16 tooth sides leans 32°: cut flat across its toe, above its tips.
        let s = bevel(10, 16, 1.25, 3.0).unwrap();
        assert!(s.toe_down);
        assert!((s.toe_z() - s.height()).abs() < 1e-12);
        let tips = s.blank.toe_tip[1];
        assert!(s.toe_z() > tips, "the flat stays clear of the tips: {} {tips}", s.toe_z());
        // Its root at the flat, round a 3.55 mm bore, leaves the wall asked for.
        assert!(s.room() - s.bore.reach() >= 0.9);
        let p = s.print_point(0.0);
        assert_eq!(p[2], round(s.toe_z()));
        assert!(p[0] > s.bore.reach() + 0.2 && p[0] < s.room() - 0.2);
        // The side gear leans 58°: it keeps omicore's blank and prints on its back face.
        let d = bevel(16, 10, 1.25, 5.0).unwrap();
        assert!(!d.toe_down && d.corners == d.blank.corners && d.print_point(0.0)[2] == 0.0);
        // A 4 mm pin in a 10 tooth spider of module 1 leaves no wall: refused by the pin's field.
        assert!(matches!(bevel(10, 16, 1.0, 4.0), Err(Failure::Input("pin", _))));
    }

    #[test]
    fn a_spur_gear_refuses_a_bore_past_its_roots() {
        let s = Spur::new("Top gear".into(), 20, 1.0, 20.0, 0.1, 6.0, Bore::round(5.0, 0.35));
        assert!(s.check("top_teeth", "shaft", 0.9).is_ok());
        let big = Spur { bore: Bore::round(16.0, 0.35), ..s.clone() };
        assert!(matches!(big.check("top_teeth", "shaft", 0.9), Err(Failure::Input("shaft", _))));
        let p = s.print_point(0.0);
        assert!(p[0] > s.bore.reach() && p[0] < s.root());
    }
}
