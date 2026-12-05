//! Where each part goes in the file: side by side in rows on sheets of the size the user gives,
//! each part once, or where the design lays it flat, face up, each such placement once. A design
//! laid out on OmiLaser's layout sheets is written from its sheets, each part where it lies on its
//! sheet, and not also where the parts were made; a jig's artwork goes over its jig.

use crate::geom::{Bounds, Map, P};
use crate::read::{Design, Lying, Part};
use crate::roles::{plain, Role};

/// A part placed in the file: the map from its own frame to the file's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// The part, by its index in the design's parts.
    pub part: usize,
    pub map: Map,
    /// The layout sheet it lies on, by its index in the design's sheets: the sheet's own notes
    /// and each part laid on it.
    pub on: Option<usize>,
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
    /// The sheets the parts were laid out on in rows (not OmiLaser's layout sheets, which draw
    /// their own outlines).
    pub sheets: Vec<Sheet>,
    pub warnings: Vec<String>,
    /// What the file's notes say about where the parts went, beside the warnings.
    pub notes: Vec<String>,
}

/// How far apart sheets lie in the file, mm.
pub const SHEET_GAP: f64 = 20.0;

/// The box of a layout sheet's own part: its closed contours (the sheet's edge and its margin),
/// or everything it holds when it has none.
pub fn sheet_bounds(sheet: &Part) -> Bounds {
    let mut b = Bounds::EMPTY;
    for shape in sheet.sketches.iter().flat_map(|s| &s.shapes).filter(|s| s.closed()) {
        b.join(&shape.bounds());
    }
    if b.is_empty() {
        sheet.bounds()
    } else {
        b
    }
}

/// The first placement that lays a part flat and face up, as the map from its frame to the
/// design's XY, and its height.
fn face_up(p: &Part) -> Option<(Map, f64)> {
    p.placements.iter().find_map(|l| match l {
        Lying::FaceUp(m, z) => Some((*m, *z)),
        _ => None,
    })
}

/// The box round a placed part, in the file's coordinates.
pub fn placed_bounds(parts: &[Part], p: &Placed) -> Bounds {
    let mut b = Bounds::EMPTY;
    for s in &parts[p.part].sketches {
        for shape in &s.shapes {
            b.join(&shape.mapped(&p.map).bounds());
        }
    }
    b
}

/// The box round what the laser does to a placed part, in the file's coordinates: its notes left
/// out (a layout sheet's label runs past its edge, and is never cut), but for a part of notes
/// alone, a layout sheet, whose edge (its largest closed contour: its label's letters close
/// too) is what it takes up.
fn material_bounds(parts: &[Part], p: &Placed) -> Bounds {
    let part = &parts[p.part];
    let mut b = Bounds::EMPTY;
    for shape in part.sketches.iter().filter(|s| s.role.role != Role::Note).flat_map(|s| &s.shapes) {
        b.join(&shape.mapped(&p.map).bounds());
    }
    if b.is_empty() {
        let size = |b: &Bounds| b.width() * b.height();
        let closed = part.sketches.iter().flat_map(|s| &s.shapes).filter(|s| s.closed()).map(|s| s.mapped(&p.map).bounds());
        b = closed.max_by(|x, y| size(x).total_cmp(&size(y))).unwrap_or(Bounds::EMPTY);
    }
    b
}

/// Whether two boxes overlap by more than a touch.
fn overlap(a: &Bounds, b: &Bounds) -> bool {
    const EPS: f64 = 1e-6;
    !a.is_empty() && !b.is_empty() && a.min[0] < b.max[0] - EPS && b.min[0] < a.max[0] - EPS && a.min[1] < b.max[1] - EPS && b.min[1] < a.max[1] - EPS
}

/// Moves groups of `placed` (each a list of indices into it) so that none lies over another: in
/// the groups' order, a group that would lie over what is already there (a stack's next layer, a
/// box's lid over its base, a layout sheet over parts made after it) moves as a whole to the right
/// of everything before it, [`SHEET_GAP`] beyond it, notes and all. A group lying clear stays where
/// it is, and the parts of one group stay as the design has them. Only what the laser does counts
/// as lying over ([`material_bounds`]). Returns the parts of each group moved.
fn unstack(parts: &[Part], placed: &mut [Placed], groups: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut boxes: Vec<Bounds> = Vec::new();
    let mut written = Bounds::EMPTY;
    let mut moved = Vec::new();
    for group in groups {
        let mut each: Vec<Bounds> = group.iter().map(|&i| material_bounds(parts, &placed[i])).collect();
        if each.iter().any(|b| boxes.iter().any(|w| overlap(b, w))) {
            let mut whole = Bounds::EMPTY;
            for &i in group {
                whole.join(&placed_bounds(parts, &placed[i]));
            }
            let shift = Map::translate(written.max[0] + SHEET_GAP - whole.min[0], 0.0);
            let mut names: Vec<usize> = Vec::new();
            for &i in group {
                placed[i].map = placed[i].map.then(&shift);
                if !names.contains(&placed[i].part) {
                    names.push(placed[i].part);
                }
            }
            each = group.iter().map(|&i| material_bounds(parts, &placed[i])).collect();
            moved.push(names);
        }
        for &i in group {
            written.join(&placed_bounds(parts, &placed[i]));
        }
        boxes.extend(each);
    }
    moved
}

/// What the notes say of the groups [`unstack`] moved.
fn moved_notes(design: &Design, moved: &[Vec<usize>]) -> Vec<String> {
    moved
        .iter()
        .map(|g| {
            let names: Vec<String> = g.iter().map(|&i| format!("`{}`", design.parts[i].name)).collect();
            let (them, lie) = if names.len() == 1 { ("it", "lies") } else { ("them", "lie") };
            format!("{} {lie} over other parts in the design (stacked above them, or laid in the same place), so the file has {them} {} mm to the right of those", names.join(", "), plain(SHEET_GAP))
        })
        .collect()
}

/// Where every part of `design` goes. Each of OmiLaser's layout sheets, with the parts laid on it
/// at their places on it: in rows, side by side from the origin, [`SHEET_GAP`] apart; with
/// `by_design`, where the design lays the sheet. The parts laid on a sheet are written there
/// only, never also where they were made. The other parts go in rows on sheets `width` × `height`
/// (to the right of the layout sheets), or where the design lays them. A jig's artwork goes over
/// its jig, wherever the jig goes; on its own only when its jig is written nowhere.
pub fn lay_out(design: &Design, by_design: bool, width: f64, height: f64, gap: f64) -> Layout {
    let parts = &design.parts;
    let mut out = Layout::default();
    // The sheets that are written, and the parts they take: their own and those laid on them.
    let drawn_sheet: Vec<bool> = design.sheets.iter().map(|s| !by_design || face_up(&parts[s.part]).is_some()).collect();
    let mut taken = vec![false; parts.len()];
    for s in &design.sheets {
        taken[s.part] = true;
        for (p, _) in &s.held {
            taken[*p] = true;
        }
    }
    // A jig is written where a sheet holds it, or as a part of its own: in rows (when it holds
    // anything), or where the design lays it face up.
    let jig_drawn = |j: usize| -> bool {
        let sheets: Vec<usize> = (0..design.sheets.len()).filter(|&k| design.sheets[k].held.iter().any(|(p, _)| *p == j)).collect();
        if !sheets.is_empty() {
            return sheets.iter().any(|&k| drawn_sheet[k]);
        }
        if by_design {
            face_up(&parts[j]).is_some()
        } else {
            !parts[j].bounds().is_empty()
        }
    };
    let riders: Vec<(usize, usize)> = design.artwork.iter().filter_map(|a| a.jig.filter(|&j| jig_drawn(j)).map(|j| (a.part, j))).collect();
    for (a, _) in &riders {
        taken[*a] = true;
    }
    let mut x0 = 0.0;
    // Each sheet with its parts, one group of `out.placed`.
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (k, s) in design.sheets.iter().enumerate() {
        let sheet = &parts[s.part];
        let to = if by_design {
            match face_up(sheet) {
                Some((m, _)) => m,
                None => {
                    out.warnings.push(format!(
                        "`{}` lies nowhere flat and face up in the design, so it was left out with the parts laid on it: lay it flat, or export the sheets in rows",
                        sheet.name
                    ));
                    continue;
                }
            }
        } else {
            let b = sheet_bounds(sheet);
            let m = Map::translate(x0 - b.min[0], -b.min[1]);
            x0 += b.width() + SHEET_GAP;
            m
        };
        let first = out.placed.len();
        out.placed.push(Placed { part: s.part, map: to, on: Some(k) });
        for (p, m) in &s.held {
            out.placed.push(Placed { part: *p, map: m.then(&to), on: Some(k) });
        }
        groups.push((first..out.placed.len()).collect());
    }
    let free: Vec<usize> = (0..parts.len()).filter(|&i| !taken[i]).collect();
    let mut rest = if by_design {
        // The sheets, then the other parts a height at a time, lowest first: none over another.
        let (rest, heights) = face_up_placements(parts, &free);
        let first = out.placed.len();
        groups.extend(levels(parts, &rest.placed, &heights).into_iter().map(|g| g.into_iter().map(|i| first + i).collect()));
        out.placed.extend(rest.placed);
        let moved = unstack(parts, &mut out.placed, &groups);
        out.notes.extend(moved_notes(design, &moved));
        Layout { warnings: rest.warnings, ..Layout::default() }
    } else {
        rows(parts, &free, width, height, gap)
    };
    if x0 > 0.0 {
        // The other parts' sheets go to the right of the layout sheets.
        let shift = Map::translate(x0, 0.0);
        for p in &mut rest.placed {
            p.map = p.map.then(&shift);
        }
        for s in &mut rest.sheets {
            s.origin[0] += x0;
        }
    }
    out.placed.append(&mut rest.placed);
    out.sheets = rest.sheets;
    out.warnings.append(&mut rest.warnings);
    // Each artwork over its jig, wherever the jig went, in the jig's frame as engrave-jig draws it.
    let mut placed = Vec::with_capacity(out.placed.len());
    for p in &out.placed {
        placed.push(*p);
        for (a, _) in riders.iter().filter(|(_, j)| *j == p.part) {
            placed.push(Placed { part: *a, ..*p });
        }
    }
    out.placed = placed;
    out
}

/// The parts `which` once each, in rows on sheets `width` × `height` mm, `gap` apart and from the
/// sheet's edges: the tallest first, each row from the left, rows from the bottom, the sheet the
/// laser's origin is at first, the next to its right. A part larger than a sheet gets one of its
/// own, and a warning.
pub fn rows(parts: &[Part], which: &[usize], width: f64, height: f64, gap: f64) -> Layout {
    let mut out = Layout::default();
    let mut items: Vec<(usize, crate::geom::Bounds)> = Vec::new();
    for (i, p) in which.iter().map(|&i| (i, &parts[i])) {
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
        let place = |s: &Sheet, x: f64, y: f64| Placed { part: i, map: Map::translate(s.origin[0] + x - b.min[0], s.origin[1] + y - b.min[1]), on: None };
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

/// Every placement that lays one of the parts `which` flat, face up, where the design has it: the
/// design's X and Y are the laser's. A part with no such placement is left out, with a warning.
/// Parts stacked over others (a laminated gear's layers, a box's lid over its base) are moved to
/// the right of what lies below them, a height at a time, the lowest where it lies.
pub fn as_placed(parts: &[Part], which: &[usize]) -> Layout {
    let (mut out, heights) = face_up_placements(parts, which);
    let groups = levels(parts, &out.placed, &heights);
    unstack(parts, &mut out.placed, &groups);
    out
}

/// The placements, by index, in groups that move together: a height at a time, the lowest first
/// (placements within 0.01 mm of one height are one level), and in a level the placements whose
/// boxes overlap, as a part nested in another's hole does, one group.
fn levels(parts: &[Part], placed: &[Placed], heights: &[f64]) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..heights.len()).collect();
    order.sort_by(|&a, &b| heights[a].total_cmp(&heights[b]).then(a.cmp(&b)));
    let mut levels: Vec<Vec<usize>> = Vec::new();
    for i in order {
        match levels.last_mut() {
            Some(level) if (heights[i] - heights[level[0]]).abs() <= 0.01 => level.push(i),
            _ => levels.push(vec![i]),
        }
    }
    let boxes: Vec<Bounds> = placed.iter().map(|p| material_bounds(parts, p)).collect();
    let mut out = Vec::new();
    for level in levels {
        // Joined while any member of one overlaps any of another.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for i in level {
            let (touching, mut apart): (Vec<Vec<usize>>, Vec<Vec<usize>>) = groups.into_iter().partition(|g| g.iter().any(|&j| overlap(&boxes[i], &boxes[j])));
            let mut joined: Vec<usize> = touching.into_iter().flatten().chain([i]).collect();
            joined.sort_unstable();
            apart.push(joined);
            apart.sort_by_key(|g| g[0]);
            groups = apart;
        }
        out.extend(groups);
    }
    out
}

/// Every placement that lays one of the parts `which` flat, face up, where the design has it, and
/// each one's height; a warning for each part with none.
fn face_up_placements(parts: &[Part], which: &[usize]) -> (Layout, Vec<f64>) {
    let mut out = Layout::default();
    let mut heights = Vec::new();
    for (i, p) in which.iter().map(|&i| (i, &parts[i])) {
        let mut up = 0;
        for l in &p.placements {
            if let Lying::FaceUp(map, z) = l {
                out.placed.push(Placed { part: i, map: *map, on: None });
                heights.push(*z);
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
    (out, heights)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Shape;
    use crate::read::{self, RoleSketch};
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
            placements: vec![Lying::FaceUp(Map::ID, 0.0)],
        }
    }

    /// Every part, as the parts to lay out.
    fn all(parts: &[Part]) -> Vec<usize> {
        (0..parts.len()).collect()
    }

    /// A layout sheet's own part, `w` × `h` from its lower left corner at the origin: its outline
    /// and, below it, a label's stroke, notes both.
    fn sheet(name: &str, w: f64, h: f64) -> Part {
        let mut p = part(name, [0.0, 0.0], w, h);
        p.sketches[0].role.role = Role::Note;
        p.sketches[0].shapes.push(Shape::Path(crate::geom::Path { start: [0.0, -8.0], segs: vec![crate::geom::Seg::Line([30.0, -8.0])], closed: false }));
        p
    }

    #[test]
    fn rows_fill_a_sheet_from_its_lower_left_corner_then_the_next() {
        // Three 60 × 40 parts and one 30 × 20 on 135 × 100 sheets, 5 apart: two 60s a row, exactly.
        let parts = vec![part("A", [-30.0, -20.0], 60.0, 40.0), part("B", [0.0, 0.0], 30.0, 20.0), part("C", [10.0, 10.0], 60.0, 40.0), part("D", [0.0, 0.0], 60.0, 40.0)];
        let l = rows(&parts, &all(&parts), 135.0, 100.0, 5.0);
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        let at: Vec<(usize, P)> = l.placed.iter().map(|p| (p.part, placed_bounds(&parts, p).min)).collect();
        // The tallest in the design's order, A and C side by side, then D above them, B beside it.
        assert_eq!(at, vec![(0, [5.0, 5.0]), (2, [70.0, 5.0]), (3, [5.0, 50.0]), (1, [70.0, 50.0])]);
        assert_eq!(l.sheets, vec![Sheet { origin: [0.0, 0.0], size: [135.0, 100.0] }]);
        // On sheets too low for two rows, the second row goes on the next sheet, to the right.
        let l = rows(&parts, &all(&parts), 135.0, 60.0, 5.0);
        assert_eq!(placed_bounds(&parts, &l.placed[2]).min, [135.0 + SHEET_GAP + 5.0, 5.0]);
        assert_eq!(l.sheets.iter().map(|s| s.origin).collect::<Vec<_>>(), vec![[0.0, 0.0], [155.0, 0.0]]);
    }

    #[test]
    fn a_part_larger_than_the_sheet_gets_one_of_its_own() {
        let parts = vec![part("Small", [0.0, 0.0], 10.0, 10.0), part("Chassis", [0.0, 0.0], 300.0, 50.0), part("Tiny", [0.0, 0.0], 5.0, 5.0)];
        let l = rows(&parts, &all(&parts), 200.0, 200.0, 3.0);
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
        parts[0].placements = vec![Lying::FaceUp(Map::translate(50.0, 0.0), 0.0), Lying::Standing, Lying::FaceUp(Map::translate(70.0, 0.0), 0.0)];
        parts[1].placements = vec![Lying::Standing];
        parts[2].placements = vec![Lying::FaceDown];
        let l = as_placed(&parts, &all(&parts));
        assert_eq!(l.placed.iter().map(|p| (p.part, p.map.e)).collect::<Vec<_>>(), vec![(0, 50.0), (0, 70.0)]);
        assert_eq!(l.warnings.len(), 2);
        assert!(l.warnings[0].contains("`Side`") && l.warnings[0].contains("stands on its edge"));
        assert!(l.warnings[1].contains("`Base`") && l.warnings[1].contains("face down"));
    }

    #[test]
    fn as_placed_moves_a_stacks_layers_apart_and_leaves_parts_lying_clear() {
        // A laminated gear's three 50 mm layers, one over the other 3 mm apart, listed top first;
        // a plate beside them, at the second layer's height but clear of it; a washer at the
        // bottom's height in the bottom layer's middle, as a part nested in another's hole is.
        let mut parts = vec![part("Layer 3", [-25.0, -25.0], 50.0, 50.0), part("Layer 2", [-25.0, -25.0], 50.0, 50.0), part("Layer 1", [-25.0, -25.0], 50.0, 50.0), part("Plate", [0.0, 0.0], 20.0, 10.0), part("Washer", [-5.0, -5.0], 10.0, 10.0)];
        parts[0].placements = vec![Lying::FaceUp(Map::ID, 6.0)];
        parts[1].placements = vec![Lying::FaceUp(Map::ID, 3.0)];
        parts[2].placements = vec![Lying::FaceUp(Map::ID, 0.0)];
        parts[3].placements = vec![Lying::FaceUp(Map::translate(100.0, 0.0), 3.0)];
        parts[4].placements = vec![Lying::FaceUp(Map::ID, 0.0)];
        let l = as_placed(&parts, &all(&parts));
        let at: Vec<(usize, P)> = l.placed.iter().map(|p| (p.part, placed_bounds(&parts, p).min)).collect();
        // The bottom layer and the washer where they lie, together. The second layer, over the
        // bottom one, 20 mm right of what lies below it; the plate where it lies, clear of both;
        // the top layer 20 mm right of everything before it, the plate included.
        assert_eq!(at, vec![(0, [140.0, -25.0]), (1, [45.0, -25.0]), (2, [-25.0, -25.0]), (3, [100.0, 0.0]), (4, [-5.0, -5.0])]);
        // No two placements of different heights overlap.
        let boxes: Vec<Bounds> = l.placed.iter().map(|p| placed_bounds(&parts, p)).collect();
        for i in 0..3 {
            for j in 0..boxes.len() {
                assert!(i == j || j == 4 && i == 2 || !overlap(&boxes[i], &boxes[j]), "{i} and {j}");
            }
        }
    }

    #[test]
    fn where_the_design_lays_them_a_part_over_a_layout_sheet_moves_off_it() {
        // C, made after the layout, lies over the first sheet: it goes to the right of both, noted.
        let mut d = laid_out();
        d.parts[4].placements = vec![Lying::FaceUp(Map::translate(220.0, 0.0), 0.0)];
        let l = lay_out(&d, true, 50.0, 50.0, 2.0);
        let c = l.placed.iter().find(|p| p.part == 4).unwrap();
        assert_eq!(placed_bounds(&d.parts, c).min, [420.0 + SHEET_GAP, 0.0]);
        assert_eq!(l.notes.len(), 1);
        assert!(l.notes[0].starts_with("`C` lies over other parts in the design"), "{:?}", l.notes);
        // In rows nothing is noted: rows never overlap.
        assert!(lay_out(&d, false, 50.0, 50.0, 2.0).notes.is_empty());
        // A sheet's label running on under the next sheet is a note, never cut: neither moves.
        let mut d = laid_out();
        let label = crate::geom::Path { start: [0.0, -8.0], segs: vec![crate::geom::Seg::Line([170.0, -8.0])], closed: false };
        d.parts[0].sketches[0].shapes[1] = Shape::Path(label);
        // Its letters close, an O at its end among them: still the label, not the sheet's edge.
        let o = part("O", [150.0, -10.0], 4.0, 5.0).sketches[0].shapes[0].clone();
        d.parts[0].sketches[0].shapes.push(o);
        let l = lay_out(&d, true, 50.0, 50.0, 2.0);
        assert!(l.notes.is_empty(), "{:?}", l.notes);
        assert_eq!(l.placed.iter().find(|p| p.part == 1).unwrap().map.e, 340.0);
    }

    /// Two layout sheets, 100 × 60 and 80 × 50, laid by OmiLaser at x = 200 and 340: the first
    /// holds A and B, the second another A, turned a quarter. C was laid out on neither.
    fn laid_out() -> Design {
        let mut parts = vec![sheet("Layout sheet 1", 100.0, 60.0), sheet("Layout sheet 2", 80.0, 50.0), part("A", [0.0, 0.0], 40.0, 20.0), part("B", [-5.0, -5.0], 10.0, 10.0), part("C", [0.0, 0.0], 30.0, 30.0)];
        parts[0].placements = vec![Lying::FaceUp(Map::translate(200.0, -10.0), 0.0)];
        parts[1].placements = vec![Lying::FaceUp(Map::translate(340.0, -10.0), 0.0)];
        parts[4].placements = vec![Lying::FaceUp(Map::translate(0.0, 100.0), 0.0)];
        let quarter = Map { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 25.0, f: 5.0 };
        Design {
            name: "Laid out".into(),
            parts,
            sheets: vec![
                read::LayoutSheet { part: 0, held: vec![(2, Map::translate(5.0, 5.0)), (3, Map::translate(55.0, 10.0))] },
                read::LayoutSheet { part: 1, held: vec![(2, quarter)] },
            ],
            ..Design::default()
        }
    }

    #[test]
    fn layout_sheets_go_side_by_side_from_the_origin_and_their_parts_only_on_them() {
        let d = laid_out();
        let l = lay_out(&d, false, 50.0, 50.0, 2.0);
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        let at: Vec<(usize, Option<usize>, P)> = l.placed.iter().map(|p| (p.part, p.on, placed_bounds(&d.parts, p).min)).collect();
        // The first sheet's corner at the origin (its label below it), its parts where it has
        // them; the second 20 mm to its right, its A turned; C, on no sheet, in rows on a 50 × 50
        // sheet to the right of both, 2 mm in. A and B nowhere else.
        assert_eq!(
            at,
            vec![
                (0, Some(0), [0.0, -8.0]),
                (2, Some(0), [5.0, 5.0]),
                (3, Some(0), [50.0, 5.0]),
                (1, Some(1), [120.0, -8.0]),
                (2, Some(1), [125.0, 5.0]),
                (4, None, [222.0, 2.0]),
            ]
        );
        // Only C's sheet is one the rows drew: the layout sheets draw their own outlines.
        assert_eq!(l.sheets, vec![Sheet { origin: [220.0, 0.0], size: [50.0, 50.0] }]);
    }

    #[test]
    fn layout_sheets_where_the_design_lays_them_and_one_standing_left_out_with_its_parts() {
        let mut d = laid_out();
        let l = lay_out(&d, true, 50.0, 50.0, 2.0);
        let at: Vec<(usize, P)> = l.placed.iter().map(|p| (p.part, placed_bounds(&d.parts, p).min)).collect();
        assert_eq!(at, vec![(0, [200.0, -18.0]), (2, [205.0, -5.0]), (3, [250.0, -5.0]), (1, [340.0, -18.0]), (2, [345.0, -5.0]), (4, [0.0, 100.0])]);
        // The second sheet stood on its edge: it is left out, and its A with it, said so.
        d.parts[1].placements = vec![Lying::Standing];
        let l = lay_out(&d, true, 50.0, 50.0, 2.0);
        assert_eq!(l.placed.iter().map(|p| p.part).collect::<Vec<_>>(), vec![0, 2, 3, 4]);
        assert_eq!(l.warnings.len(), 1);
        assert!(l.warnings[0].starts_with("`Layout sheet 2` lies nowhere flat and face up in the design, so it was left out with the parts laid on it"), "{:?}", l.warnings);
    }

    /// A jig and its artwork, the artwork placed apart from it; and a plate.
    fn with_jig() -> Design {
        let mut art = part("Engrave jig 1x2 artwork", [10.0, 10.0], 20.0, 5.0);
        art.sketches[0].role.role = Role::Score;
        art.placements = vec![Lying::FaceUp(Map::translate(7.0, 7.0), 0.0)];
        let mut jig = part("Engrave jig 1x2", [0.0, 0.0], 90.0, 45.0);
        jig.placements = vec![Lying::FaceUp(Map::translate(10.0, 0.0), 0.0), Lying::FaceUp(Map::translate(100.0, 0.0), 0.0)];
        Design { parts: vec![jig, art, part("Plate", [0.0, 0.0], 20.0, 20.0)], artwork: vec![read::Artwork { part: 1, jig: Some(0) }], ..Design::default() }
    }

    #[test]
    fn a_jigs_artwork_goes_over_its_jig_wherever_the_jig_goes() {
        let mut d = with_jig();
        // In rows, once, right over the jig, and taking no room of its own.
        let l = lay_out(&d, false, 400.0, 400.0, 3.0);
        assert_eq!(l.placed.iter().map(|p| (p.part, p.map.e, p.map.f)).collect::<Vec<_>>(), vec![(0, 3.0, 3.0), (1, 3.0, 3.0), (2, 96.0, 3.0)]);
        // Where the design lays them: over each placement of the jig, not where it lies itself.
        let l = lay_out(&d, true, 400.0, 400.0, 3.0);
        assert_eq!(l.placed.iter().map(|p| (p.part, p.map.e)).collect::<Vec<_>>(), vec![(0, 10.0), (1, 10.0), (0, 100.0), (1, 100.0), (2, 0.0)]);
        // A jig standing on its edge is written nowhere: its artwork where the design lays it.
        d.parts[0].placements = vec![Lying::Standing];
        let l = lay_out(&d, true, 400.0, 400.0, 3.0);
        assert_eq!(l.placed.iter().map(|p| (p.part, p.map.e)).collect::<Vec<_>>(), vec![(1, 7.0), (2, 0.0)]);
        // On a layout sheet: over the jig on the sheet, on the sheet.
        let mut d = with_jig();
        d.parts.push(sheet("Layout sheet 1", 150.0, 100.0));
        d.sheets = vec![read::LayoutSheet { part: 3, held: vec![(0, Map::translate(3.0, 3.0))] }];
        let l = lay_out(&d, false, 400.0, 400.0, 3.0);
        assert_eq!(
            l.placed.iter().map(|p| (p.part, p.on, p.map.e)).collect::<Vec<_>>(),
            vec![(3, Some(0), 0.0), (0, Some(0), 3.0), (1, Some(0), 3.0), (2, None, 170.0 + 3.0)]
        );
    }
}
