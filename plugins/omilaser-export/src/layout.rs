//! Where each part goes in the file: side by side in rows on sheets of the size the user gives,
//! each part once, or where the design lays it flat, face up, each such placement once.

use crate::geom::{Map, P};
use crate::read::{Lying, Part};
use crate::roles::plain;

/// A part placed in the file: the map from its own frame to the file's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// The part, by its index in the design's parts.
    pub part: usize,
    pub map: Map,
}

/// A sheet the parts were laid out on: its lower left corner and its size, mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub origin: P,
    pub size: [f64; 2],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub placed: Vec<Placed>,
    pub sheets: Vec<Sheet>,
    pub warnings: Vec<String>,
}

/// How far apart sheets lie in the file, mm.
pub const SHEET_GAP: f64 = 20.0;

/// Each part once, in rows on sheets `width` × `height` mm, `gap` apart and from the sheet's edges:
/// the tallest first, each row from the left, rows from the bottom, the sheet the laser's origin
/// is at first, the next to its right. A part larger than a sheet gets one of its own, and a
/// warning.
pub fn rows(parts: &[Part], width: f64, height: f64, gap: f64) -> Layout {
    let mut out = Layout::default();
    let mut items: Vec<(usize, crate::geom::Bounds)> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        let b = p.bounds();
        if b.is_empty() {
            out.warnings.push(format!("The part `{}` has nothing to place", p.name));
        } else {
            items.push((i, b));
        }
    }
    // The tallest first, then the widest; parts the same size keep the design's order.
    items.sort_by(|a, b| b.1.height().total_cmp(&a.1.height()).then(b.1.width().total_cmp(&a.1.width())).then(a.0.cmp(&b.0)));
    const EPS: f64 = 1e-9;
    // The sheet being filled, and where the next part goes on it.
    let mut sheet = Sheet { origin: [0.0, 0.0], size: [width, height] };
    let next = |s: &Sheet| Sheet { origin: [s.origin[0] + s.size[0] + SHEET_GAP, 0.0], size: [width, height] };
    let (mut x, mut y, mut row, mut used) = (gap, gap, 0.0f64, false);
    for (i, b) in items {
        let (w, h) = (b.width(), b.height());
        let place = |s: &Sheet, x: f64, y: f64| Placed { part: i, map: Map::translate(s.origin[0] + x - b.min[0], s.origin[1] + y - b.min[1]) };
        if w > width - 2.0 * gap + EPS || h > height - 2.0 * gap + EPS {
            out.warnings.push(format!(
                "The part `{}` ({} × {} mm) is larger than the {} × {} mm sheet less its {} mm margins: it was put on a sheet of its own",
                parts[i].name,
                plain(w),
                plain(h),
                plain(width),
                plain(height),
                plain(gap)
            ));
            if used {
                out.sheets.push(sheet);
                sheet = next(&sheet);
            }
            let big = Sheet { origin: sheet.origin, size: [width.max(w + 2.0 * gap), height.max(h + 2.0 * gap)] };
            out.placed.push(place(&big, gap, gap));
            out.sheets.push(big);
            sheet = next(&big);
            (x, y, row, used) = (gap, gap, 0.0, false);
            continue;
        }
        if x + w > width - gap + EPS {
            // A new row.
            y += row + gap;
            (x, row) = (gap, 0.0);
        }
        if y + h > height - gap + EPS {
            out.sheets.push(sheet);
            sheet = next(&sheet);
            (x, y, row) = (gap, gap, 0.0);
        }
        out.placed.push(place(&sheet, x, y));
        used = true;
        x += w + gap;
        row = row.max(h);
    }
    if used {
        out.sheets.push(sheet);
    }
    out
}

/// Every placement that lays a part flat, face up, where the design has it: the design's X and Y
/// are the laser's. A part with no such placement is left out, with a warning.
pub fn as_placed(parts: &[Part]) -> Layout {
    let mut out = Layout::default();
    for (i, p) in parts.iter().enumerate() {
        let mut up = 0;
        for l in &p.placements {
            if let Lying::FaceUp(map) = l {
                out.placed.push(Placed { part: i, map: *map });
                up += 1;
            }
        }
        if up == 0 {
            let down = p.placements.iter().filter(|l| **l == Lying::FaceDown).count();
            let why = match (p.placements.len(), down) {
                (0, _) => "it is placed nowhere in the design".to_string(),
                (_, 0) => "it stands on its edge wherever it is placed".to_string(),
                _ => format!("it lies face down or on its edge wherever it is placed ({down} face down): turn it over to cut it as placed"),
            };
            out.warnings.push(format!("The part `{}` was left out: {why}", p.name));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{Shape, Bounds};
    use crate::read::RoleSketch;
    use crate::roles::{Role, RoleName};

    /// A part that is a rectangle `w` × `h` with its lower left corner at `at`.
    fn part(name: &str, at: P, w: f64, h: f64) -> Part {
        let rect = crate::geom::Path {
            start: at,
            segs: vec![crate::geom::Seg::Line([at[0] + w, at[1]]), crate::geom::Seg::Line([at[0] + w, at[1] + h]), crate::geom::Seg::Line([at[0], at[1] + h]), crate::geom::Seg::Line(at)],
            closed: true,
        };
        Part {
            name: name.into(),
            component: 1,
            sketches: vec![RoleSketch { id: 1, name: format!("{name} laser cut"), role: RoleName { part: name.into(), role: Role::Cut, as_drawn: false, setting: None }, shapes: vec![Shape::Path(rect)] }],
            placements: vec![Lying::FaceUp(Map::ID)],
        }
    }

    fn placed_bounds(parts: &[Part], p: &Placed) -> Bounds {
        let mut b = Bounds::EMPTY;
        for s in &parts[p.part].sketches {
            for shape in &s.shapes {
                b.join(&shape.mapped(&p.map).bounds());
            }
        }
        b
    }

    #[test]
    fn rows_fill_a_sheet_from_its_lower_left_corner_then_the_next() {
        // Three 60 × 40 parts and one 30 × 20 on 135 × 100 sheets, 5 apart: two 60s a row, exactly.
        let parts = vec![part("A", [-30.0, -20.0], 60.0, 40.0), part("B", [0.0, 0.0], 30.0, 20.0), part("C", [10.0, 10.0], 60.0, 40.0), part("D", [0.0, 0.0], 60.0, 40.0)];
        let l = rows(&parts, 135.0, 100.0, 5.0);
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        let at: Vec<(usize, P)> = l.placed.iter().map(|p| (p.part, placed_bounds(&parts, p).min)).collect();
        // The tallest in the design's order, A and C side by side, then D above them, B beside it.
        assert_eq!(at, vec![(0, [5.0, 5.0]), (2, [70.0, 5.0]), (3, [5.0, 50.0]), (1, [70.0, 50.0])]);
        assert_eq!(l.sheets, vec![Sheet { origin: [0.0, 0.0], size: [135.0, 100.0] }]);
        // On sheets too low for two rows, the second row goes on the next sheet, to the right.
        let l = rows(&parts, 135.0, 60.0, 5.0);
        assert_eq!(placed_bounds(&parts, &l.placed[2]).min, [135.0 + SHEET_GAP + 5.0, 5.0]);
        assert_eq!(l.sheets.iter().map(|s| s.origin).collect::<Vec<_>>(), vec![[0.0, 0.0], [155.0, 0.0]]);
    }

    #[test]
    fn a_part_larger_than_the_sheet_gets_one_of_its_own() {
        let parts = vec![part("Small", [0.0, 0.0], 10.0, 10.0), part("Chassis", [0.0, 0.0], 300.0, 50.0), part("Tiny", [0.0, 0.0], 5.0, 5.0)];
        let l = rows(&parts, 200.0, 200.0, 3.0);
        assert_eq!(l.warnings.len(), 1);
        assert!(l.warnings[0].contains("`Chassis` (300 × 50 mm) is larger than the 200 × 200 mm sheet"), "{:?}", l.warnings);
        // The chassis goes first (tallest), alone; the others share the next sheet.
        let sheet_of = |p: &Placed| (placed_bounds(&parts, p).min[0] / (200.0 + SHEET_GAP)).floor() as usize;
        let sheets: Vec<(usize, usize)> = l.placed.iter().map(|p| (p.part, sheet_of(p))).collect();
        assert_eq!(sheets, vec![(1, 0), (0, 1), (2, 1)]);
        assert_eq!(l.sheets[0].size, [306.0, 200.0]);
    }

    #[test]
    fn as_placed_takes_every_placement_face_up_and_tells_why_a_part_has_none() {
        let mut parts = vec![part("Lid", [0.0, 0.0], 10.0, 10.0), part("Side", [0.0, 0.0], 10.0, 10.0), part("Base", [0.0, 0.0], 10.0, 10.0)];
        parts[0].placements = vec![Lying::FaceUp(Map::translate(50.0, 0.0)), Lying::Standing, Lying::FaceUp(Map::translate(70.0, 0.0))];
        parts[1].placements = vec![Lying::Standing];
        parts[2].placements = vec![Lying::FaceDown];
        let l = as_placed(&parts);
        assert_eq!(l.placed.iter().map(|p| (p.part, p.map.e)).collect::<Vec<_>>(), vec![(0, 50.0), (0, 70.0)]);
        assert_eq!(l.warnings.len(), 2);
        assert!(l.warnings[0].contains("`Side`") && l.warnings[0].contains("stands on its edge"));
        assert!(l.warnings[1].contains("`Base`") && l.warnings[1].contains("face down"));
    }
}
