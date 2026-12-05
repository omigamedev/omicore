//! Reads the design: its laser parts, found by their sketches' role names ([`crate::roles`]),
//! each sketch's curves in its part's own frame, and where each part lies in the design. An
//! exporter runs only read commands, on a copy of the design that is then thrown away.

use crate::geom::{self, Map, Shape};
use crate::roles::{self, Read, Role, RoleName};
use omicore::{Failure, Host};
use serde_json::{json, Value};

/// A role sketch, read.
#[derive(Clone, Debug, PartialEq)]
pub struct RoleSketch {
    pub id: u64,
    pub name: String,
    pub role: RoleName,
    /// Its contours and strokes, in the part's own frame, mm.
    pub shapes: Vec<Shape>,
}

/// How one placement of a part lies in the design.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lying {
    /// Flat, its top face up, as the laser sees it: the map from the part's frame to the design's XY,
    /// and the height of the part's frame above the design's XY (mm), which tells a stack's layers
    /// apart.
    FaceUp(Map, f64),
    /// Flat, upside down.
    FaceDown,
    /// On its edge or at a slant.
    Standing,
}

/// A laser part: a component's role sketches of one part name.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub component: u64,
    pub sketches: Vec<RoleSketch>,
    /// Every placement of its component in the design.
    pub placements: Vec<Lying>,
}

impl Part {
    /// The box round everything the part holds, in its own frame.
    pub fn bounds(&self) -> geom::Bounds {
        let mut b = geom::Bounds::EMPTY;
        for s in &self.sketches {
            for shape in &s.shapes {
                b.join(&shape.bounds());
            }
        }
        b
    }
}

/// One of OmiLaser's layout sheets (its `layout`): a part named `Layout sheet <k>`, holding only
/// its notes (the sheet's outline, its margin and its label), whose component holds a placement of
/// each part laid on it, at its place on the sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutSheet {
    /// The sheet's own part, its notes, by its index in the design's parts.
    pub part: usize,
    /// Each placement laid on it: the part, and the map from the part's frame to the sheet's.
    pub held: Vec<(usize, Map)>,
}

/// An engraving jig's artwork (OmiLaser's `engrave-jig`): a part named `<jig> artwork`, with
/// nothing cut, drawn in its jig's own frame. It is engraved on the parts the jig holds, not on
/// the sheet: its own layer, over its jig wherever the jig goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Artwork {
    pub part: usize,
    /// Its jig, when the design has it.
    pub jig: Option<usize>,
}

/// The design as the exporter sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Design {
    pub name: String,
    pub parts: Vec<Part>,
    /// OmiLaser's layout sheets, in the design's order.
    pub sheets: Vec<LayoutSheet>,
    /// The jigs' artwork.
    pub artwork: Vec<Artwork>,
    pub warnings: Vec<String>,
}

impl Design {
    /// Whether the part `i` is a jig's artwork.
    pub fn is_artwork(&self, i: usize) -> bool {
        self.artwork.iter().any(|a| a.part == i)
    }

    /// Whether the part `i` is a layout sheet's own.
    pub fn is_sheet(&self, i: usize) -> bool {
        self.sheets.iter().any(|s| s.part == i)
    }
}

/// `name` without the suffix a run of OmiLaser's gives a name already taken, ` (2)`, ` (3)`…, and
/// that suffix.
fn run_suffix(name: &str) -> (&str, &str) {
    if let Some(open) = name.rfind(" (") {
        let inner = &name[open + 2..];
        if let Some(digits) = inner.strip_suffix(')') {
            if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                return (&name[..open], &name[open..]);
            }
        }
    }
    (name, "")
}

/// Whether a part's name is a layout sheet's, as OmiLaser's `layout` names them: `Layout sheet
/// <k>`, and its run's suffix.
pub fn is_sheet_name(name: &str) -> bool {
    let (stem, _) = run_suffix(name);
    let lower = stem.to_ascii_lowercase();
    lower.strip_prefix("layout sheet ").is_some_and(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()))
}

/// The name of the jig whose artwork a part's name is, as OmiLaser's `engrave-jig` names them:
/// `<jig> artwork` for `<jig>`, with the run's suffix after both (`Engrave jig 2x3 artwork (2)`
/// for `Engrave jig 2x3 (2)`). `None`: the name is no artwork's.
pub fn artwork_jig(name: &str) -> Option<String> {
    let (stem, suffix) = run_suffix(name);
    let jig = stem.strip_suffix(" artwork").filter(|j| !j.trim().is_empty())?;
    Some(format!("{jig}{suffix}"))
}

/// Every placement in the subtree of the component `id`: each component placed there, with its
/// matrix in `id`'s frame.
fn below(components: &[Value], id: u64, depth: u32) -> Vec<(u64, Matrix)> {
    if depth > 16 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for c in components {
        let Some(child) = c.get("id").and_then(Value::as_u64) else { continue };
        for o in c.get("occurrences").and_then(Value::as_array).into_iter().flatten() {
            let (Some(parent), Some(t)) = (o.get("parent").and_then(Value::as_u64), o.get("transform").and_then(matrix)) else { continue };
            if parent != id || child == id {
                continue;
            }
            out.push((child, t));
            for (deeper, m) in below(components, child, depth + 1) {
                out.push((deeper, times(&t, &m)));
            }
        }
    }
    out
}

/// The design's layout sheets and the jigs' artwork, found among its parts, and why any part laid
/// on a sheet was left out.
fn sheets_and_artwork(parts: &[Part], components: &[Value], warnings: &mut Vec<String>) -> (Vec<LayoutSheet>, Vec<Artwork>) {
    let cuts = |p: &Part| p.sketches.iter().any(|s| s.role.role.cuts());
    let mut sheets = Vec::new();
    for (k, p) in parts.iter().enumerate() {
        if !is_sheet_name(&p.name) || !p.sketches.iter().all(|s| s.role.role == Role::Note) {
            continue;
        }
        let mut held = Vec::new();
        for (component, m) in below(components, p.component, 0) {
            for (i, q) in parts.iter().enumerate().filter(|(i, q)| q.component == component && *i != k) {
                match lying(&m) {
                    Lying::FaceUp(map, _) => held.push((i, map)),
                    _ => warnings.push(format!("The part `{}` lies on `{}` on its edge or face down, so it was left out: lay it flat on the sheet", q.name, p.name)),
                }
            }
        }
        if !held.is_empty() {
            sheets.push(LayoutSheet { part: k, held });
        }
    }
    let mut artwork = Vec::new();
    for (k, p) in parts.iter().enumerate() {
        let Some(jig) = artwork_jig(&p.name) else { continue };
        if cuts(p) {
            continue;
        }
        artwork.push(Artwork { part: k, jig: parts.iter().position(|q| q.name == jig && cuts(q)) });
    }
    (sheets, artwork)
}

type Matrix = [[f64; 4]; 4];
const IDENTITY: Matrix = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// `a` then `b` as component.list writes matrices: column-major, `m[column][row]`.
fn times(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [[0.0; 4]; 4];
    for (col, out_col) in out.iter_mut().enumerate() {
        for (row, cell) in out_col.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

fn matrix(v: &Value) -> Option<Matrix> {
    let cols = v.as_array()?;
    let mut m = [[0.0; 4]; 4];
    for (c, col) in cols.iter().enumerate().take(4) {
        for (r, x) in col.as_array()?.iter().enumerate().take(4) {
            m[c][r] = x.as_f64()?;
        }
    }
    Some(m)
}

/// How a part placed by `m` lies.
pub fn lying(m: &Matrix) -> Lying {
    // The part's Z in the design: the matrix's third column.
    let z = m[2][2];
    if z > 1.0 - 1e-6 {
        Lying::FaceUp(Map { a: m[0][0], b: m[0][1], c: m[1][0], d: m[1][1], e: m[3][0], f: m[3][1] }, m[3][2])
    } else if z < -(1.0 - 1e-6) {
        Lying::FaceDown
    } else {
        Lying::Standing
    }
}

/// Where each component lies in the design: every path of placements down from the design to it.
fn placements(components: &[Value], id: u64, depth: u32) -> Vec<Matrix> {
    if id == 0 {
        return vec![IDENTITY];
    }
    if depth > 16 {
        return Vec::new();
    }
    let Some(c) = components.iter().find(|c| c.get("id").and_then(Value::as_u64) == Some(id)) else { return Vec::new() };
    let mut out = Vec::new();
    for o in c.get("occurrences").and_then(Value::as_array).into_iter().flatten() {
        let (Some(parent), Some(t)) = (o.get("parent").and_then(Value::as_u64), o.get("transform").and_then(matrix)) else { continue };
        for above in placements(components, parent, depth + 1) {
            out.push(times(&above, &t));
        }
    }
    out
}

/// The sketch's curves, as shapes in its component's XY, and why any were left out.
fn shapes(reply: &Value, name: &str, warnings: &mut Vec<String>) -> Vec<Shape> {
    let plane = reply.get("plane");
    let vec3 = |key: &str| -> Option<[f64; 3]> {
        let v = plane?.get(key)?.as_array()?;
        Some([v.first()?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?])
    };
    let (Some(o), Some(x), Some(y)) = (vec3("origin"), vec3("x_dir"), vec3("y_dir")) else {
        warnings.push(format!("The sketch `{name}` gave no plane, so it was left out"));
        return Vec::new();
    };
    // Parallel to the part's XY: its normal along Z, either way up.
    let nz = x[0] * y[1] - x[1] * y[0];
    if nz.abs() < 1.0 - 1e-6 {
        warnings.push(format!("The sketch `{name}` does not lie flat in its part (parallel to its XY), so it was left out"));
        return Vec::new();
    }
    let map = Map { a: x[0], b: x[1], c: y[0], d: y[1], e: o[0], f: o[1] };
    let mut drawn = Vec::new();
    let mut unread: Vec<String> = Vec::new();
    for c in reply.get("curves").and_then(Value::as_array).into_iter().flatten() {
        match geom::curve(c) {
            Ok(Some(s)) => drawn.push(s.mapped(&map)),
            Ok(None) => {}
            Err(why) => {
                if !unread.contains(&why) {
                    unread.push(why);
                }
            }
        }
    }
    if !unread.is_empty() {
        warnings.push(format!("The sketch `{name}` has curves the exporter can't follow, which were left out: {}", unread.join("; ")));
    }
    if reply.get("status").and_then(Value::as_str) == Some("failed") {
        warnings.push(format!("The sketch `{name}` did not solve: it was exported as it stands"));
    }
    if drawn.is_empty() && unread.is_empty() {
        warnings.push(format!("The sketch `{name}` has no curves"));
    }
    geom::chain(drawn)
}

/// The most role sketches one export reads, a host call each. SolidCraft ends a run past its 256th
/// host call, progress reports and log lines counted: the rest of an export takes at most
/// [`OTHER_CALLS`], and this leaves some to spare.
pub const MOST_SKETCHES: usize = 200;

/// The progress reports reading the sketches makes, at most.
const PROGRESS_REPORTS: usize = 10;

/// The host calls an export makes besides reading the sketches, at most: `parameters.list`,
/// `document.inspect` and `component.list`, the progress reports (two before reading, those while
/// reading, two after) and the log lines, [`crate::export::MOST_LOGS`] and one more.
pub const OTHER_CALLS: usize = 3 + 2 + PROGRESS_REPORTS + 2 + crate::export::MOST_LOGS + 1;

const _: () = assert!(MOST_SKETCHES + OTHER_CALLS <= 256, "an export's host calls past a run's 256");

/// Reads the design's laser parts. A sketch whose name names no laser role is not read; one that
/// names a role with its qualifiers written wrong is left out with a warning. A design of more
/// than [`MOST_SKETCHES`] role sketches is refused before any is read.
pub fn read<H: Host + ?Sized>(h: &mut H) -> Result<Design, Failure> {
    let doc = h.run("document.inspect", json!({"timeline": false, "bodies": false}))?;
    let mut design = Design { name: doc.get("name").and_then(Value::as_str).unwrap_or("").to_owned(), ..Design::default() };
    let mut found: Vec<(u64, String, RoleName)> = Vec::new();
    for s in doc.get("sketches").and_then(Value::as_array).into_iter().flatten() {
        let (Some(id), Some(name)) = (s.get("id").and_then(Value::as_u64), s.get("name").and_then(Value::as_str)) else { continue };
        match roles::read(name) {
            Read::Role(r) => found.push((id, name.to_owned(), r)),
            Read::Malformed(why) => design.warnings.push(format!("The sketch `{name}` names a laser role, but {why}: it was left out")),
            Read::NotARole => {}
        }
    }
    if found.is_empty() {
        return Ok(design);
    }
    // Each sketch is a host call to read, and SolidCraft ends a run past its 256th: refuse before
    // reading any rather than fail partway.
    if found.len() > MOST_SKETCHES {
        return Err(Failure::Unsupported(format!(
            "the design has {} laser sketches, and one export reads at most {MOST_SKETCHES}: SolidCraft gives a plugin run 256 host calls, and each sketch takes one. Export the parts in a few designs, or merge each part's sketches of one role",
            found.len()
        )));
    }
    let list = h.run("component.list", json!({}))?;
    let components: Vec<Value> = list.get("components").and_then(Value::as_array).cloned().unwrap_or_default();
    // Each role sketch's component: the one that lists its name, in the order both lists go.
    let mut owner: Vec<Option<u64>> = vec![None; found.len()];
    for c in &components {
        let Some(id) = c.get("id").and_then(Value::as_u64) else { continue };
        for name in c.get("sketches").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            if let Some(i) = (0..found.len()).find(|&i| owner[i].is_none() && found[i].1 == name) {
                owner[i] = Some(id);
            }
        }
    }
    let total = found.len();
    for (i, (id, name, role)) in found.into_iter().enumerate() {
        if h.cancelled() {
            return Err(Failure::Cancelled);
        }
        // A progress report is a host call too: at most PROGRESS_REPORTS of them.
        if i % total.div_ceil(PROGRESS_REPORTS) == 0 {
            h.progress(0.1 + 0.7 * i as f32 / total as f32, &format!("Reading {name}"));
        }
        let reply = match h.run("sketch.inspect", json!({"sketch": id})) {
            Ok(r) => r,
            Err(Failure::Command(_, why)) => {
                design.warnings.push(format!("The sketch `{name}` could not be read ({why}), so it was left out"));
                continue;
            }
            Err(e) => return Err(e),
        };
        let shapes = shapes(&reply, &name, &mut design.warnings);
        let component = owner[i].unwrap_or(0);
        let sketch = RoleSketch { id, name, role, shapes };
        match design.parts.iter_mut().find(|p| p.component == component && p.name == sketch.role.part) {
            Some(p) => p.sketches.push(sketch),
            None => design.parts.push(Part {
                name: sketch.role.part.clone(),
                component,
                placements: placements(&components, component, 0).iter().map(lying).collect(),
                sketches: vec![sketch],
            }),
        }
    }
    let (sheets, artwork) = sheets_and_artwork(&design.parts, &components, &mut design.warnings);
    design.sheets = sheets;
    design.artwork = artwork;
    // A part with nothing the laser does: say so, it may be a part drawn in the wrong sketch. A
    // layout sheet is its notes.
    for (i, p) in design.parts.iter().enumerate() {
        if !design.is_sheet(i) && p.sketches.iter().all(|s| s.role.role == Role::Note) {
            design.warnings.push(format!("The part `{}` has only notes: nothing of it is cut, scored or engraved", p.name));
        }
    }
    Ok(design)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roles::RoleName;

    fn shift(x: f64, y: f64) -> Matrix {
        [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [x, y, 0.0, 1.0]]
    }

    /// A part of one sketch of `role`, in `component`.
    fn part(name: &str, component: u64, role: Role) -> Part {
        let r = RoleName { part: name.into(), role, as_drawn: false, setting: None };
        Part { name: name.into(), component, sketches: vec![RoleSketch { id: component, name: crate::roles::name(&r), role: r, shapes: vec![] }], placements: vec![] }
    }

    #[test]
    fn layout_sheets_and_jigs_artwork_are_told_by_their_names() {
        for name in ["Layout sheet 1", "Layout sheet 12 (2)", "layout sheet 3"] {
            assert!(is_sheet_name(name), "{name}");
        }
        for name in ["Layout sheet", "Layout sheet A", "Layout sheet 1 copy", "My layout sheet 1", "Layout sheet 1 (x)", "Layout sheet (2)"] {
            assert!(!is_sheet_name(name), "{name}");
        }
        // A second run's suffix follows the artwork: its jig has it too.
        assert_eq!(artwork_jig("Engrave jig 2x3 artwork"), Some("Engrave jig 2x3".to_string()));
        assert_eq!(artwork_jig("Engrave jig 2x3 artwork (2)"), Some("Engrave jig 2x3 (2)".to_string()));
        for name in ["Artwork", " artwork", "Engrave jig 2x3", "Engrave jig 2x3 artworks", "Engrave jig 2x3 artwork 2"] {
            assert_eq!(artwork_jig(name), None, "{name}");
        }
    }

    #[test]
    fn a_layout_sheet_holds_the_placements_under_it_in_its_own_frame() {
        // As SolidCraft 0.51.2 lists a design OmiLaser laid out: each part where it was made, at
        // the origin, and a copy of it under the sheet, which lies beside them all. A fin was
        // stood on its edge on the sheet by hand.
        let standing: Matrix = [[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 0.0], [70.0, 5.0, 0.0, 1.0]];
        let occ = |id: u64, parent: u64, m: Matrix| json!({"id": id, "parent": parent, "transform": m});
        let components = vec![
            json!({"id": 0, "occurrences": []}),
            json!({"id": 5, "occurrences": [occ(6, 0, shift(0.0, 0.0)), occ(37, 34, shift(108.95, 17.05))]}),
            json!({"id": 21, "occurrences": [occ(22, 0, shift(0.0, 0.0)), occ(39, 34, shift(3.05, 3.05))]}),
            json!({"id": 30, "occurrences": [occ(31, 0, shift(0.0, 0.0))]}),
            json!({"id": 34, "occurrences": [occ(35, 0, shift(211.0, -14.05))]}),
            json!({"id": 40, "occurrences": [occ(41, 34, standing)]}),
        ];
        let parts = vec![
            part("Gear z12 m2", 5, Role::Cut),
            part("Engrave jig 1x2", 21, Role::Cut),
            part("Engrave jig 1x2 artwork", 30, Role::Score),
            part("Layout sheet 1", 34, Role::Note),
            part("Fin", 40, Role::Cut),
        ];
        let mut warnings = Vec::new();
        let (sheets, artwork) = sheets_and_artwork(&parts, &components, &mut warnings);
        assert_eq!(sheets, vec![LayoutSheet { part: 3, held: vec![(0, Map::translate(108.95, 17.05)), (1, Map::translate(3.05, 3.05))] }]);
        assert_eq!(warnings, ["The part `Fin` lies on `Layout sheet 1` on its edge or face down, so it was left out: lay it flat on the sheet"]);
        assert_eq!(artwork, vec![Artwork { part: 2, jig: Some(1) }]);
        // A sheet with nothing on it is no sheet; an artwork that is cut is a part like any other;
        // one whose jig is gone has none.
        let parts = vec![part("Layout sheet 2", 0, Role::Note), part("Badge artwork", 1, Role::Cut), part("Engrave jig 1x2 artwork", 2, Role::Score)];
        let (sheets, artwork) = sheets_and_artwork(&parts, &[json!({"id": 0, "occurrences": []})], &mut warnings);
        assert_eq!((sheets, artwork), (vec![], vec![Artwork { part: 2, jig: None }]));
    }

    #[test]
    fn placements_multiply_down_the_tree_and_tell_how_a_part_lies() {
        // A box component at (100, 0, 0), turned a quarter about Z, holding a side laid flat at
        // (10, 0, 0) in it and the same side standing on its edge.
        let quarter: Matrix = [[0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [100.0, 0.0, 0.0, 1.0]];
        let flat: Matrix = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [10.0, 0.0, 0.0, 1.0]];
        let standing: Matrix = [[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let upside_down: Matrix = [[1.0, 0.0, 0.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let occ = |id: u64, component: u64, parent: u64, m: &Matrix| json!({"id": id, "component": component, "parent": parent, "transform": m});
        let components = vec![
            json!({"id": 0, "occurrences": []}),
            json!({"id": 1, "occurrences": [occ(2, 1, 0, &quarter)]}),
            json!({"id": 3, "occurrences": [occ(4, 3, 1, &flat), occ(5, 3, 1, &standing), occ(6, 3, 0, &upside_down)]}),
        ];
        let lie: Vec<Lying> = placements(&components, 3, 0).iter().map(lying).collect();
        assert_eq!(lie.len(), 3);
        // Laid flat in the turned box: the side's origin at (100, 10), its X along the design's Y.
        let Lying::FaceUp(m, _) = lie[0] else { panic!("{lie:?}") };
        let at = m.apply([0.0, 0.0]);
        assert!((at[0] - 100.0).abs() < 1e-12 && (at[1] - 10.0).abs() < 1e-12, "{at:?}");
        let x = m.direction([1.0, 0.0]);
        assert!(x[0].abs() < 1e-12 && (x[1] - 1.0).abs() < 1e-12);
        assert_eq!((lie[1], lie[2]), (Lying::Standing, Lying::FaceDown));
        assert_eq!(placements(&components, 0, 0), vec![IDENTITY]);
        assert!(placements(&components, 9, 0).is_empty(), "a component the list lacks lies nowhere");
    }

    #[test]
    fn a_sketch_on_its_part_plane_maps_into_the_part() {
        let reply = json!({
            "plane": {"origin": [5.0, 0.0, 3.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, -1.0, 0.0]},
            "status": "solved",
            "curves": [{"type": "circle", "center_at": [1.0, 2.0], "radius": 0.5}, {"type": "line", "construction": true, "start_at": [0.0, 0.0], "end_at": [1.0, 1.0]}]
        });
        let mut warnings = Vec::new();
        let s = shapes(&reply, "Deck laser score", &mut warnings);
        assert_eq!((s, warnings.len()), (vec![Shape::Circle { c: [6.0, -2.0], r: 0.5 }], 0));
        // A sketch standing up in its part is no laser sketch.
        let standing = json!({"plane": {"origin": [0.0, 0.0, 0.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}, "curves": []});
        assert!(shapes(&standing, "Deck laser cut", &mut warnings).is_empty());
        assert!(warnings[0].contains("does not lie flat"), "{warnings:?}");
    }
}
