//! The laser profile's test pieces (plan R3.4, omicore#46): cut on the sheet you will use, each
//! scored with its own numbers, and read to tune the profile.
//!
//! - **Kerf comb**: ten strips in a frame, cut as drawn. Pushed to the left, every strip has moved
//!   by the kerfs of the cuts to its left, so the last has moved ten kerfs: a vernier between it
//!   and the frame reads that to 0.1 mm, the kerf to 0.01 (LightBurn's kerf test reads the same
//!   way).
//! - **Fit ladder**: slots from 0.20 mm narrower to 0.20 wider than the sheet (finer steps in
//!   sheet under 1 mm, and none as narrow as the kerf), the tightest your sheet slides into giving
//!   its fit; and tabs from a finger's width to 0.30 under it, the one that goes into the slot
//!   ladder's finger notch by hand giving the play joints want.
//! - **Hole gauge**: holes for 2, 3 and 4 mm pins in 0.05 mm steps, M3's three clearance holes,
//!   and seats for 6 to 13 mm bearings.
//! - **Finger-joint pair**: two plates whose fingers join at the profile's kerf and a play.
//! - **Engraving grid**: squares engraved at 20 to 100 % power and half to twice the profile's
//!   speed, each with its own settings.

use crate::entries::{round, rows, Ctx};
use omicore::laser::font::Align;
use omicore::laser::panel::{region, segments, Rect};
use omicore::laser::{self as lz, Drawing, Setting, Sheet};
use omicore::model::{Place, Run};
use omicore::outline::{polygon, Piece};
use omicore::{Failure, Host};
use serde_json::{json, Value};

/// A test piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    Kerf,
    Fits,
    Holes,
    Joint,
    Engrave,
}


/// The test pieces asked for.
pub struct Which(pub Vec<Test>);

impl Which {
    pub fn all() -> Which {
        Which(vec![Test::Kerf, Test::Fits, Test::Holes, Test::Joint, Test::Engrave])
    }

    pub fn only(p: Test) -> Which {
        Which(vec![p])
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Piece {
    Rect::new(x0, y0, x1, y1).piece()
}

/// A tick: a short line up or down from `y`.
fn tick(score: &mut Vec<Piece>, x: f64, y0: f64, y1: f64) {
    score.push(Piece::Line(vec![[x, y0], [x, y1]]));
}

/// Decimals as the pieces score them: `2.95`, `.05`, `0`.
fn mark(x: f64) -> String {
    let s = format!("{:.2}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s.is_empty() || s == "-" {
        "0".into()
    } else if let Some(r) = s.strip_prefix("0.") {
        format!(".{r}")
    } else if let Some(r) = s.strip_prefix("-0.") {
        format!("-.{r}")
    } else {
        s
    }
}

/// The kerf comb: 76 × 38, ten strips in a 60 × 20 window; the first nine 5 wide, the last 15,
/// which carries the vernier.
pub fn kerf_comb() -> Drawing {
    let (x0, y0, w, h) = (8.0, 6.0, 60.0, 20.0);
    let mut d = Drawing::cutting(vec![rect(0.0, 0.0, 76.0, 38.0)]);
    d.as_drawn = true;
    d.lines.push(rect(x0, y0, x0 + w, y0 + h));
    let cuts: Vec<f64> = (1..=9).map(|k| x0 + 5.0 * f64::from(k)).collect();
    for &x in &cuts {
        d.lines.push(Piece::Line(vec![[x, y0], [x, y0 + h]]));
    }
    // The vernier's zero, on the last strip near its right end; the frame's scale above it every
    // millimetre, the strip's below it every 0.9.
    let zero = x0 + w - 1.5;
    let top = y0 + h;
    for i in 0..=13 {
        let long = i % 5 == 0;
        tick(&mut d.score, zero - f64::from(i), top + 0.6, top + if long { 2.6 } else { 1.8 });
        if long {
            d.score_text(&i.to_string(), [zero - f64::from(i), top + 3.0], 2.0, Align::Centre);
        }
    }
    for j in 0..=10 {
        let long = j % 5 == 0;
        tick(&mut d.score, zero - 0.9 * f64::from(j), top - 0.6, top - if long { 2.6 } else { 1.8 });
        if long {
            d.score_text(&j.to_string(), [zero - 0.9 * f64::from(j), top - 5.0], 1.8, Align::Centre);
        }
    }
    d.score_text("KERF COMB", [x0, 32.0], 3.5, Align::Left);
    d.score_text("PUSH LEFT. KERF = READING / 10", [38.0, 1.8], 2.2, Align::Centre);
    // A point on each piece's top: the frame, then each strip.
    d.pieces.push([4.0, 19.0]);
    let mut left = x0;
    for &x in cuts.iter().chain([x0 + w].iter()) {
        d.pieces.push([(left + x) / 2.0, y0 + 6.0]);
        left = x;
    }
    d
}

/// The fit ladder's step in sheet `t` mm thick: 0.05 from 1 mm, 0.02 from 0.4 and 0.01 under, so
/// that the slots stay round the sheet and the tabs round a finger.
pub fn fit_step(t: f64) -> f64 {
    if t >= 1.0 - 1e-9 {
        0.05
    } else if t >= 0.4 - 1e-9 {
        0.02
    } else {
        0.01
    }
}

/// The narrowest a fit ladder's slot or notch is drawn: a step of the ladder past the kerf, on the
/// ladder's steps. No laser cuts a slot narrower than its kerf.
fn past_kerf(kerf: f64, step: f64) -> f64 {
    ((kerf + step) / step - 1e-9).ceil() * step
}

/// The notch the fit ladder's tabs go into: a finger wide, or wider than the kerf.
pub fn tab_notch(t: f64, finger: f64, kerf: f64) -> f64 {
    finger.max(past_kerf(kerf, fit_step(t)))
}

/// The fit ladder's slots: nine 12 deep from the top edge, the sheet's thickness ± four steps
/// ([`fit_step`]: 0.20 in 0.05 steps from 1 mm), shifted up where the narrowest would not be wider
/// than the kerf; and the tabs' notch ([`tab_notch`]), 6 mm at least from the last slot and the
/// bar's end.
pub fn fit_slots(t: f64, finger: f64, kerf: f64) -> Drawing {
    let pitch = (t + 9.0).max(12.0);
    let (depth, h) = (12.0, 28.0);
    let step = fit_step(t);
    let narrowest = (t - 4.0 * step).max(past_kerf(kerf, step));
    let notch = tab_notch(t, finger, kerf);
    let last = 8.0 + pitch * 8.5;
    let at_notch = last + pitch.max((narrowest + 8.0 * step + notch) / 2.0 + 6.0);
    let length = at_notch + (pitch / 2.0 + 8.0).max(notch / 2.0 + 6.0);
    let mut notches = Vec::new();
    let mut d = Drawing::default();
    for i in 0..10 {
        let x = if i < 9 { 8.0 + pitch * (f64::from(i) + 0.5) } else { at_notch };
        let width = if i < 9 { narrowest + f64::from(i) * step } else { notch };
        notches.push(Rect::new(x - width / 2.0, h - depth, x + width / 2.0, h + 1.0));
        let label = if i < 9 { format!("{:.2}", width) } else { format!("TAB {:.2}", width) };
        let size = if i < 9 { 2.5 } else { 2.0 };
        d.score_text(&label, [x, h - depth - 4.0], size, Align::Centre);
    }
    d.cut = region(Rect::new(0.0, 0.0, length, h), &notches).iter().map(|l| polygon(l)).collect();
    d.score_text(&format!("FIT LADDER: SLOTS FOR {} SHEET", mark(t)), [8.0, 3.0], 3.0, Align::Left);
    d
}

/// The fit ladder's tabs: seven 10 tall on a spine, the slot bar's notch for them ([`tab_notch`])
/// less 0 to six steps ([`fit_step`]: 0.30 from 1 mm), 6 mm apart at least.
pub fn fit_tabs(t: f64, finger: f64, kerf: f64) -> Drawing {
    let (step, notch) = (fit_step(t), tab_notch(t, finger, kerf));
    let (pitch, spine, h) = ((notch + 6.0).max(12.0), 14.0, 24.0);
    let length = 7.0 * pitch + 16.0;
    let mut gaps = vec![Rect::new(-1.0, spine, 8.0, h + 1.0)];
    let mut d = Drawing::default();
    let mut last = 8.0;
    for j in 0..7 {
        let x = 8.0 + pitch * (f64::from(j) + 0.5);
        let width = notch - step * f64::from(j);
        gaps.push(Rect::new(last, spine, x - width / 2.0, h + 1.0));
        last = x + width / 2.0;
        d.score_text(&mark(step * f64::from(j)), [x, 6.5], 2.5, Align::Centre);
    }
    gaps.push(Rect::new(last, spine, length + 1.0, h + 1.0));
    d.cut = region(Rect::new(0.0, 0.0, length, h), &gaps).iter().map(|l| polygon(l)).collect();
    d.score_text(&format!("TABS: {} LESS PLAY", mark(notch)), [8.0, 1.5], 2.5, Align::Left);
    d
}

/// How far a test piece drawn from the origin reaches along x and y.
fn reach(d: &Drawing) -> [f64; 2] {
    d.cut.iter().flat_map(|p| p.sample(0.1)).fold([0.0, 0.0], |m, p| [m[0].max(p[0]), m[1].max(p[1])])
}

/// The bearing outside diameters the hole gauge seats: MR63, 683, MR85, 623 and 624.
pub const BEARING_SEATS: [f64; 5] = [6.0, 7.0, 8.0, 10.0, 13.0];

/// The widest row the test pieces are laid in, mm: a set fits a diode laser's bed of 400 mm or so.
pub const BED_ROW: f64 = 320.0;

/// The hole gauge: rows of holes, each labelled, 104 × 90.
pub fn hole_gauge() -> Drawing {
    let (w, h) = (104.0, 90.0);
    let mut d = Drawing::cutting(vec![rect(0.0, 0.0, w, h)]);
    let col = |k: usize| 22.0 + 18.0 * k as f64;
    let offsets = [-0.10, -0.05, 0.0, 0.05, 0.10];
    for (k, o) in offsets.iter().enumerate() {
        d.score_text(&if *o > 0.0 { format!("+{}", mark(*o)) } else { mark(*o) }, [col(k), h - 6.0], 2.0, Align::Centre);
    }
    for (r, pin) in [2.0, 3.0, 4.0].iter().enumerate() {
        let y = h - 14.0 - 12.0 * r as f64;
        d.score_text(&mark(*pin), [6.0, y - 1.5], 3.0, Align::Centre);
        for (k, o) in offsets.iter().enumerate() {
            d.cut.push(Piece::Circle { c: [col(k), y], r: (pin + o) / 2.0 });
        }
    }
    let y = h - 50.0;
    d.score_text("M3", [6.0, y - 1.5], 3.0, Align::Centre);
    for (k, hole) in [3.2, 3.4, 3.6].iter().enumerate() {
        d.cut.push(Piece::Circle { c: [col(k), y], r: hole / 2.0 });
        d.score_text(&mark(*hole), [col(k), y - 5.0], 2.0, Align::Centre);
    }
    let y = h - 68.0;
    d.score_text("BRG", [7.0, y - 1.5], 3.0, Align::Centre);
    for (k, od) in BEARING_SEATS.iter().enumerate() {
        d.cut.push(Piece::Circle { c: [col(k), y], r: od / 2.0 });
        d.score_text(&mark(*od), [col(k), y - od / 2.0 - 4.0], 2.0, Align::Centre);
    }
    d.score_text("HOLE GAUGE", [4.0, 2.5], 2.5, Align::Left);
    d
}

/// The finger-joint pair: two plates 40 × 30 joined along an edge by fingers a finger wide, each
/// finger `play` narrower than its notch, as a box's are: every notch of each widened by a quarter
/// of it each side. The first has its fingers up, the second its notches down.
pub fn joint_pair(t: f64, finger: f64, play: f64, kerf: f64) -> [Drawing; 2] {
    let (w, h) = (40.0, 30.0);
    let n = segments(w, finger, t);
    let s = w / n as f64;
    let (mut gaps_a, mut notches_b) = (Vec::new(), Vec::new());
    for k in 0..n {
        let (x0, x1) = (k as f64 * s - play / 4.0, (k + 1) as f64 * s + play / 4.0);
        if k % 2 == 1 {
            gaps_a.push(Rect::new(x0, h, x1, h + t + 1.0));
        } else {
            notches_b.push(Rect::new(x0, -1.0, x1, t));
        }
    }
    let mut a = Drawing::default();
    a.cut = region(Rect::new(0.0, 0.0, w, h + t), &gaps_a).iter().map(|l| polygon(l)).collect();
    a.score_text("JOINT A", [w / 2.0, 16.0], 4.0, Align::Centre);
    a.score_text(&format!("PLAY {}", mark(play)), [w / 2.0, 8.0], 3.0, Align::Centre);
    let mut b = Drawing::default();
    b.cut = region(Rect::new(0.0, 0.0, w, h + t), &notches_b).iter().map(|l| polygon(l)).collect();
    b.score_text("JOINT B", [w / 2.0, 18.0], 4.0, Align::Centre);
    b.score_text(&format!("KERF {}", mark(kerf)), [w / 2.0, 10.0], 3.0, Align::Centre);
    [a, b]
}

/// The engraving grid's powers (%) across and its speeds, × the profile's engraving speed, down.
pub const GRID_POWERS: [f64; 5] = [20.0, 40.0, 60.0, 80.0, 100.0];
pub const GRID_SPEEDS: [f64; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];

/// The engraving grid: 5 × 5 squares 8 mm across, each with its own power and speed, labelled.
pub fn engrave_grid(speed: f64) -> Drawing {
    let (w, h) = (68.0, 65.0);
    let mut d = Drawing::cutting(vec![rect(0.0, 0.0, w, h)]);
    for (c, power) in GRID_POWERS.iter().enumerate() {
        let x = 16.0 + 10.0 * c as f64;
        d.score_text(&mark(*power), [x + 4.0, h - 7.0], 2.5, Align::Centre);
        for (r, k) in GRID_SPEEDS.iter().enumerate() {
            let y = h - 9.0 - 10.0 * (r as f64 + 1.0) + 2.0;
            let s = ((speed * k) * 10.0).round() / 10.0;
            d.cells.push((vec![rect(x, y, x + 8.0, y + 8.0)], Setting { power: *power, speed: s.max(0.1), passes: 1 }));
            if c == 0 {
                d.score_text(&mark(s), [14.0, y + 2.75], 2.5, Align::Right);
            }
        }
    }
    d.score_text("% ACROSS, MM/S DOWN", [4.0, 2.5], 2.5, Align::Left);
    d
}

/// Lays out the test pieces `which` asks for, drawn with the design's profile, side by side on XY.
pub fn build(host: &mut dyn Host, ctx: &Ctx, which: &Which, play: f64) -> Result<Value, Failure> {
    let sheet = Sheet::of(&ctx.profile, None, ctx.preview);
    let (t, finger) = (sheet.t, 2.0 * sheet.t);
    let mut parts: Vec<(&'static str, Drawing, [f64; 2])> = Vec::new();
    let mut readings = serde_json::Map::new();
    for piece in &which.0 {
        match piece {
            Test::Kerf => {
                parts.push(("Kerf comb", kerf_comb(), [76.0, 38.0]));
                readings.insert("kerf_comb".into(), json!("cut it as drawn, then push the strips to the left and read the vernier: the whole millimetres are the frame's line just right of the strip's 0, counted from the frame's 0, and the tenths the strip's line that meets a frame line: 1.2 is a kerf of 0.12 mm. Save it as the profile's Kerf"));
            }
            Test::Fits => {
                let (slots, tabs) = (fit_slots(t, finger, sheet.kerf), fit_tabs(t, finger, sheet.kerf));
                let (slots_size, tabs_size) = (reach(&slots), reach(&tabs));
                parts.push(("Fit ladder slots", slots, slots_size));
                parts.push(("Fit ladder tabs", tabs, tabs_size));
                readings.insert("fit_ladder".into(), json!(format!("slide a scrap of the sheet into the slots: the narrowest it goes into by hand is your sheet's fit; save its width as the profile's Thickness. Then push the tabs into the {} mm notch: the widest that goes in by hand is the play boxes want, the number to type in as a box's Play", mark(tab_notch(t, finger, sheet.kerf)))));
            }
            Test::Holes => {
                parts.push(("Hole gauge", hole_gauge(), [104.0, 90.0]));
                readings.insert("hole_gauge".into(), json!("push a pin into each hole of its row: the smallest it goes into is a press fit, the next a sliding one; bearings take the seat they press into"));
            }
            Test::Joint => {
                let [a, b] = joint_pair(t, finger, play, sheet.kerf);
                parts.push(("Finger joint A", a, [40.0, 30.0 + t]));
                parts.push(("Finger joint B", b, [40.0, 30.0 + t]));
                readings.insert("finger_joint_pair".into(), json!(format!("press A's fingers into B's notches: by hand with no play is right; tight, cut it again with more play (now {} mm), loose, with less", mark(play))));
            }
            Test::Engrave => {
                parts.push(("Engrave grid", engrave_grid(ctx.profile.engrave.speed), [68.0, 65.0]));
                readings.insert("engrave_grid".into(), json!("each square has its own power (across, %) and speed (down, mm/s): the lightest one that looks as you want is your engraving setting"));
            }
        }
    }
    let stems: Vec<String> = parts.iter().map(|(s, _, _)| s.to_string()).collect();
    let mut run = Run::start_in_design(host, &stems, "XY")?.previewing(ctx.preview);
    lz::make_rule(&mut run, &sheet, ctx.profile.material_row().name)?;
    let sizes: Vec<[f64; 2]> = parts.iter().map(|(_, _, s)| *s).collect();
    // In rows no wider than 320 mm, so that a set fits a diode laser's bed of 400 mm or so.
    let at = rows(&sizes, 10.0, BED_ROW);
    let mut names = Vec::new();
    for ((stem, drawing, _), corner) in parts.iter().zip(at) {
        let (k, name) = run.part(stem)?;
        lz::build(&mut run, &name, drawing, &sheet, "piece")?;
        run.place(k, Place::shift([round(corner[0]), round(corner[1]), 0.0]));
        names.push(name);
    }
    let mut out = json!({
        "pieces": names,
        "readings": readings,
        "laser": ctx.describe(&sheet),
    });
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::outline::{clearance, enclosed_area, loops, P};

    #[test]
    fn a_set_of_test_pieces_fits_a_400_mm_bed_in_rows() {
        // The pieces of a 3 mm sheet, as build lays them: the slot bar 10 pitches of 12 and 16.
        let sizes = [[76.0, 38.0], [136.0, 28.0], [100.0, 24.0], [104.0, 90.0], [40.0, 33.0], [40.0, 33.0], [68.0, 65.0]];
        let at = crate::entries::rows(&sizes, 10.0, BED_ROW);
        let boxes: Vec<[f64; 4]> = at.iter().zip(&sizes).map(|(a, s)| [a[0], a[1], a[0] + s[0], a[1] + s[1]]).collect();
        let extent = |k: usize| boxes.iter().map(|b| b[k + 2]).fold(f64::MIN, f64::max) - boxes.iter().map(|b| b[k]).fold(f64::MAX, f64::min);
        assert!(extent(0) <= BED_ROW && extent(1) < 300.0, "{} × {}", extent(0), extent(1));
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                assert!(a[2] + 10.0 <= b[0] + 1e-9 || b[2] + 10.0 <= a[0] + 1e-9 || a[3] + 10.0 <= b[1] + 1e-9 || b[3] + 10.0 <= a[1] + 1e-9, "{a:?} and {b:?} are closer than the gap");
            }
        }
        // The joint pair side by side, the comb and the slot bar in the first row.
        assert_eq!((at[4][1], at[0][1]), (at[5][1], at[1][1]));
    }

    #[test]
    fn the_kerf_comb_reads_ten_kerfs() {
        let d = kerf_comb();
        assert!(d.as_drawn, "a comb that measures the kerf can't be compensated for it");
        // The window and nine lines: ten strips, the first nine 5 wide.
        assert_eq!(d.lines.len(), 10);
        assert_eq!(d.pieces.len(), 11);
        // Every strip's point lies in the window, between its cuts.
        for (k, p) in d.pieces.iter().skip(1).enumerate() {
            let (a, b) = (8.0 + 5.0 * k as f64, if k < 9 { 13.0 + 5.0 * k as f64 } else { 68.0 });
            assert!(p[0] > a && p[0] < b && p[1] > 6.0 && p[1] < 26.0, "{k}: {p:?}");
        }
        // The frame's scale every millimetre, the strip's vernier every 0.9: ten of its steps make
        // nine of the frame's, so they read tenths.
        let ticks: Vec<f64> = d.score.iter().filter_map(|s| if let Piece::Line(v) = s { (v.len() == 2 && v[0][0] == v[1][0]).then_some(v[0][0]) } else { None }).collect();
        assert!(ticks.len() >= 14 + 11, "{}", ticks.len());
        assert!((ticks[0] - ticks[1] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_fit_ladder_steps_by_5_hundredths_round_the_sheet() {
        let d = fit_slots(3.0, 6.0, 0.1);
        let l = loops(&d.cut, 0.1);
        assert_eq!(l.len(), 1);
        // The bar less nine slots of 2.80 to 3.20 (27 wide in all) and a 6 mm notch, each 12 deep.
        let want = 136.0 * 28.0 - 12.0 * (27.0 + 6.0);
        assert!((enclosed_area(&d.cut, 0.01) - want).abs() < 1e-6, "{}", enclosed_area(&d.cut, 0.01));
        assert_eq!(reach(&d), [136.0, 28.0]);
        let tabs = fit_tabs(3.0, 6.0, 0.1);
        assert_eq!(reach(&tabs), [100.0, 24.0]);
        // A spine 100 × 14 and seven tabs of 6 down to 5.7, 10 tall.
        let want = 100.0 * 14.0 + 10.0 * (7.0 * 6.0 - 0.05 * 21.0);
        assert!((enclosed_area(&tabs.cut, 0.01) - want).abs() < 1e-6, "{}", enclosed_area(&tabs.cut, 0.01));
        assert_eq!(mark(0.05), ".05");
        assert_eq!(mark(2.95), "2.95");
        assert_eq!(mark(3.0), "3");
        assert_eq!(mark(-0.1), "-.1");
    }

    /// The runs of material and of none along y = `y` across a piece, from x = 0 to `to`: whether
    /// material, and where each starts and ends, every change found to a nanometre.
    fn runs(d: &Drawing, y: f64, to: f64) -> Vec<(bool, f64, f64)> {
        let at = |x: f64| clearance(&d.cut, [x, y]) > 0.0;
        let (mut out, mut was, mut from, mut x) = (Vec::new(), at(1e-6), 0.0, 1e-6);
        while x < to - 1e-6 {
            let next = (x + 0.005).min(to - 1e-6);
            if at(next) != was {
                let (mut lo, mut hi) = (x, next);
                for _ in 0..50 {
                    let m = (lo + hi) / 2.0;
                    if at(m) == was {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                out.push((was, from, hi));
                (was, from) = (!was, hi);
            }
            x = next;
        }
        out.push((was, from, to));
        out
    }

    #[test]
    fn the_fit_ladder_is_cut_in_any_sheet_the_profile_takes() {
        for t in [0.05, 0.2, 0.3, 0.5, 1.0, 2.0, 3.0, 6.0, 7.0, 9.0, 12.0, 18.0, 20.0] {
            for kerf in [0.05, 0.1, 0.2, 0.5] {
                let (finger, step) = (2.0 * t, fit_step(t));
                let (slots, tabs) = (fit_slots(t, finger, kerf), fit_tabs(t, finger, kerf));
                // Each one piece, which grows for the kerf.
                for (what, d) in [("slots", &slots), ("tabs", &tabs)] {
                    assert_eq!(loops(&d.cut, 0.01).len(), 1, "{t} mm, kerf {kerf}: the {what}");
                    assert!(omicore::laser::kerf::grow(&d.cut, kerf / 2.0).is_ok(), "{t} mm, kerf {kerf}: the {what} can't be grown for the kerf");
                }
                // Across the slots: nine a step apart, the narrowest wider than the kerf, the middle
                // one the sheet where the kerf leaves room; then the tabs' notch; and 6 mm of bar
                // at least between any two and at each end.
                let along = runs(&slots, 22.0, reach(&slots)[0]);
                let cut: Vec<f64> = along.iter().filter(|r| !r.0).map(|r| r.2 - r.1).collect();
                let bar: Vec<f64> = along.iter().filter(|r| r.0).map(|r| r.2 - r.1).collect();
                assert_eq!(cut.len(), 10, "{t} mm, kerf {kerf}: {cut:?}");
                assert!(cut[0] >= kerf + step - 1e-6, "{t} mm, kerf {kerf}: {cut:?}");
                assert!((1..9).all(|i| (cut[i] - cut[i - 1] - step).abs() < 1e-6), "{t} mm, kerf {kerf}: {cut:?}");
                if t - 4.0 * step >= kerf + step {
                    assert!((cut[4] - t).abs() < 1e-6, "{t} mm, kerf {kerf}: {cut:?}");
                }
                assert!((cut[9] - tab_notch(t, finger, kerf)).abs() < 1e-6 && cut[9] >= finger - 1e-6, "{t} mm, kerf {kerf}: {cut:?}");
                assert!(bar.iter().all(|b| *b >= 6.0 - 1e-6), "{t} mm, kerf {kerf}: {bar:?}");
                // The tabs: seven, from the notch's width down a step at a time, 6 mm apart.
                let along = runs(&tabs, 19.0, reach(&tabs)[0]);
                let tab: Vec<f64> = along.iter().filter(|r| r.0).map(|r| r.2 - r.1).collect();
                let gap: Vec<f64> = along.iter().filter(|r| !r.0).map(|r| r.2 - r.1).collect();
                assert_eq!(tab.len(), 7, "{t} mm, kerf {kerf}: {tab:?}");
                assert!(tab.iter().enumerate().all(|(j, w)| (w - (cut[9] - step * j as f64)).abs() < 1e-6), "{t} mm, kerf {kerf}: {tab:?}");
                assert!(gap.iter().all(|g| *g >= 6.0 - 1e-6), "{t} mm, kerf {kerf}: {gap:?}");
            }
        }
    }

    #[test]
    fn the_joint_pairs_fingers_fill_each_others_notches_less_the_play() {
        for play in [0.0, 0.1, 0.2] {
            let [a, b] = joint_pair(3.0, 6.0, play, 0.1);
            let (aa, ab) = (enclosed_area(&a.cut, 0.01), enclosed_area(&b.cut, 0.01));
            // 5 segments of 8: A has three fingers up, B two down; A's two gaps and B's three
            // notches, the end ones open to the side, each widened a quarter of the play a side.
            assert!((aa - (1200.0 + 3.0 * 24.0 - 3.0 * play)).abs() < 1e-6, "{aa}");
            assert!((ab - (1200.0 + 2.0 * 24.0 - 3.0 * play)).abs() < 1e-6, "{ab}");
            if play == 0.0 {
                continue;
            }
            // Pressed together, B on A's fingers: along the joint, every finger is half the play
            // from the material each side of it, the play in all, as the fit ladder's tabs read it.
            let (mut runs, mut was, mut from) = (Vec::new(), (false, false), 0.0);
            for i in 0..=40_000 {
                let x = f64::from(i) * 0.001;
                let now = (clearance(&a.cut, [x, 31.5]) > 0.0, clearance(&b.cut, [x, 1.5]) > 0.0);
                assert!(!(now.0 && now.1), "play {play}: A and B both at {x}");
                if now != was {
                    runs.push((was, x - from));
                    (was, from) = (now, x);
                }
            }
            let gaps: Vec<f64> = runs.iter().skip(1).filter(|(who, _)| *who == (false, false)).map(|(_, l)| *l).collect();
            assert_eq!(gaps.len(), 4, "play {play}: {runs:?}");
            assert!(gaps.iter().all(|g| (g - play / 2.0).abs() < 0.0015), "play {play}: {gaps:?}");
        }
    }

    #[test]
    fn the_engraving_grid_gives_each_square_its_settings() {
        let d = engrave_grid(60.0);
        assert_eq!(d.cells.len(), 25);
        let speeds: Vec<f64> = d.cells.iter().take(5).map(|(_, s)| s.speed).collect();
        assert_eq!(speeds, [30.0, 45.0, 60.0, 90.0, 120.0]);
        assert!(d.cells.iter().all(|(c, s)| c.len() == 1 && s.power >= 20.0 && s.passes == 1));
        // Every square inside the plate and clear of the others.
        for (c, _) in &d.cells {
            let pts: Vec<P> = c.iter().flat_map(|p| p.sample(0.1)).collect();
            assert!(pts.iter().all(|p| p[0] > 0.0 && p[0] < 68.0 && p[1] > 0.0 && p[1] < 65.0));
        }
    }
}
