//! The building-block grid (docs/vehicle-parts-plan.md, revision 2 and R3.5): every mount, holder,
//! housing and bracket carries holes on one grid, so anything pins or screws to anything and can
//! be moved later. Both grids are offered (decided 28 November, omicore#12):
//!
//! - the **Omi grid**, the default: holes 4.8 mm across, 10 mm apart at 1/10, following the scale
//!   (`omi_scale`) and kept at least 5 mm apart and 2.5 mm across, as the visual plan's scale table
//!   has them;
//! - the **toy grid** of building-block toys: 4.8 mm holes 8 mm apart, the same at every scale so
//!   their pins and axles fit.
//!
//! Pure geometry, no host calls: hole positions about a part's origin, one pitch apart, and the
//! form field that picks the grid.

use crate::schema::{choice, opt, Field, Opt};
use crate::settings::Scale;
use serde_json::{json, Value};

/// A grid: how far apart its holes are and how large.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    /// The distance between neighbouring holes (mm).
    pub pitch: f64,
    /// A hole's diameter before hole compensation (mm): what the grid's pins fit.
    pub hole: f64,
}

impl Grid {
    /// The toy grid: 4.8 mm holes 8 mm apart, at every scale.
    pub const TOY: Grid = Grid { pitch: 8.0, hole: 4.8 };

    /// The Omi grid at `scale`: 10 mm apart and 4.8 mm across at 1/10, scaled, the pitch in half
    /// millimetres and at least 5, the hole in tenths and at least 2.5.
    pub fn omi(scale: Scale) -> Grid {
        Grid { pitch: scale.size(10.0, 5.0, 0.5), hole: scale.size(4.8, 2.5, 0.1) }
    }

    /// The grid a form's `grid` choice names (`omi` or `toy`); `None` for `none`, or for a name
    /// it doesn't know.
    pub fn of(name: &str, scale: Scale) -> Option<Grid> {
        match name {
            "omi" => Some(Grid::omi(scale)),
            "toy" => Some(Grid::TOY),
            _ => None,
        }
    }

    /// A hole as drawn: the grid's hole + the printer's hole compensation.
    pub fn drawn(&self, hole_comp: f64) -> f64 {
        self.hole + hole_comp
    }

    /// `n` positions one pitch apart, centred on 0: 0 for one, ±pitch/2 for two.
    pub fn row(&self, n: usize) -> Vec<f64> {
        let middle = (n as f64 - 1.0) / 2.0;
        (0..n).map(|k| tidy((k as f64 - middle) * self.pitch)).collect()
    }

    /// How many holes fit in a row `length` long, centred on it, when each hole's centre must lie
    /// at least `margin` in from either end: 0 when none does.
    pub fn fits(&self, length: f64, margin: f64) -> usize {
        let room = length - 2.0 * margin;
        if !(room >= -1e-9 && self.pitch > 0.0) {
            return 0;
        }
        (room / self.pitch + 1e-9).floor() as usize + 1
    }

    /// `length` raised to a whole number of pitches (at least one).
    pub fn whole(&self, length: f64) -> f64 {
        tidy(((length / self.pitch - 1e-9).ceil().max(1.0)) * self.pitch)
    }

    /// The holes of a rectangle `size` (x, y) centred on the origin, each centre at least
    /// `margin` in from its edges: a lattice one pitch apart, centred, row by row from −y.
    pub fn holes(&self, size: [f64; 2], margin: f64) -> Vec<[f64; 2]> {
        let (xs, ys) = (self.row(self.fits(size[0], margin)), self.row(self.fits(size[1], margin)));
        ys.iter().flat_map(|&y| xs.iter().map(move |&x| [x, y])).collect()
    }

    pub fn describe(&self, name: &str, hole_comp: f64) -> Value {
        json!({"grid": name, "pitch_mm": self.pitch, "hole_mm": self.hole, "hole_drawn_mm": tidy(self.drawn(hole_comp))})
    }
}

/// Micrometres, and 0, not −0.
fn tidy(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// The grid's options.
pub const GRIDS: [Opt; 3] = [
    opt("omi", "Omi grid (10 mm at 1/10, scales)").tip("Holes 4.8 mm across, 10 mm apart at 1/10, following the model's scale: the holes of every Omi plate, beam and mount"),
    opt("toy", "Toy grid (8 mm)").tip("Holes 4.8 mm across, 8 mm apart at every scale, for the pins and axles of building-block toys"),
    opt("none", "No grid holes").tip("A plain part, to glue, tape or screw where you like"),
];

/// The form field that picks the grid a part's holes are on: `grid`, the Omi grid by default.
pub fn grid_field() -> Field {
    choice("grid", "Grid holes", "omi", &GRIDS)
        .help("Holes on the building-block grid, so the part pins or screws to any plate, beam or mount: the Omi grid follows the scale, the toy grid fits building-block pins. Holes get the printer's hole compensation")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_omi_grid_follows_the_scale_and_the_toy_grid_does_not() {
        // The visual plan's scale table: 10 at 1/10, 12.5 at 1/8, 6.5 at 1/16, at least 5 at 1/28.
        let pitch = |n: f64| Grid::omi(Scale { n }).pitch;
        assert_eq!([8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0].map(pitch), [12.5, 10.0, 8.5, 6.5, 5.5, 5.0, 5.0]);
        assert_eq!(Grid::omi(Scale::DEFAULT), Grid { pitch: 10.0, hole: 4.8 });
        assert_eq!(Grid::omi(Scale { n: 16.0 }).hole, 3.0);
        assert_eq!(Grid::omi(Scale { n: 28.0 }).hole, 2.5);
        for n in [8.0, 10.0, 24.0] {
            assert_eq!(Grid::of("toy", Scale { n }), Some(Grid { pitch: 8.0, hole: 4.8 }));
        }
        assert_eq!(Grid::of("none", Scale::DEFAULT), None);
        assert_eq!(Grid::of("hex", Scale::DEFAULT), None);
        assert!((Grid::TOY.drawn(0.2) - 5.0).abs() < 1e-12);
    }

    #[test]
    fn holes_lie_one_pitch_apart_centred_and_clear_of_the_edges() {
        let g = Grid::omi(Scale::DEFAULT);
        assert_eq!(g.row(1), [0.0]);
        assert_eq!(g.row(2), [-5.0, 5.0]);
        assert_eq!(g.row(3), [-10.0, 0.0, 10.0]);
        // 40 long with centres 4 in: 32 of room, four holes; 3.99 in: still four.
        assert_eq!(g.fits(40.0, 4.0), 4);
        assert_eq!(g.fits(40.0, 5.0), 4);
        assert_eq!(g.fits(40.0, 5.01), 3);
        assert_eq!(g.fits(7.0, 4.0), 0);
        assert_eq!(g.fits(8.0, 4.0), 1);
        assert_eq!(g.whole(21.0), 30.0);
        assert_eq!(g.whole(20.0), 20.0);
        assert_eq!(g.whole(0.0), 10.0);
        let holes = g.holes([40.0, 20.0], 5.0);
        assert_eq!(holes.len(), 4 * 2);
        assert_eq!(holes[0], [-15.0, -5.0]);
        assert_eq!(holes[7], [15.0, 5.0]);
        for h in &holes {
            assert!(h[0].abs() <= 15.0 && h[1].abs() <= 5.0);
        }
        assert!(g.holes([5.0, 40.0], 4.0).is_empty());
    }

    #[test]
    fn the_field_offers_both_grids_and_none() {
        let f = grid_field();
        let values: Vec<&str> = match &f.ty {
            crate::schema::Ty::Choice { options, default } => {
                assert_eq!(*default, "omi");
                options.iter().map(|o| o.value).collect()
            }
            _ => panic!("a choice"),
        };
        assert_eq!(values, ["omi", "toy", "none"]);
        assert!(!f.help.is_empty() && GRIDS.iter().all(|o| !o.tip.is_empty()));
    }
}
