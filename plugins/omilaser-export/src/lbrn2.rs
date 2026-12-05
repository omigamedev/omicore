//! The LightBurn project (`.lbrn2`). LightBurn's format is XML it does not document; the element
//! names here were checked against projects LightBurn itself saved, from version 0.9.24 to 2.1.01
//! (see the README's "The .lbrn2 format"), and against what boxes.py and LaserPost write:
//!
//! - the root `LightBurnProject`, its `MirrorX` and `MirrorY` the device's origin (both `False`:
//!   bottom left), its coordinates in mm with Y up;
//! - a `CutSetting` per layer before the shapes, `type` `Cut` for a line layer, `Scan` for a fill
//!   and `Tool` for T1 and T2, each setting a child with a `Value`: `index` (the layer, 0 to 29,
//!   30 and 31 for T1 and T2), `name`, `minPower` and `maxPower` (%), `speed` (mm/s, whatever
//!   the units LightBurn shows), `kerf` (the kerf offset, mm), `numPasses`, `priority` (the order
//!   layers run in), `interval` (a fill's line interval, mm), `doOutput`;
//! - a `Shape` per path, `Type="Path"` with its `CutIndex` (its layer), a `VertList` of vertices
//!   `V<x> <y>`, each with its control points `c0x…c0y…` (out) and `c1x…c1y…` (in), or `c0x1`
//!   and `c1x1` for none, and a `PrimList` of lines `L<a> <b>` and Béziers `B<a> <b>` between
//!   vertices, or `LineClosed` for a polygon (LightBurn 1.0.02 to 2.1.01 save one so); a polyline
//!   has its lines written out, `L0 1L1 2`, as LightBurn 1.0.06, 1.1.03 and 1.3.00 save one (only
//!   0.9.24 wrote `LineOpen`, which some readers of the format skip); `Type="Ellipse"`
//!   with `Rx` and `Ry` for circles and ellipses; `Type="Rect"` with `W`, `H` and `Cr`; and
//!   `Type="Group"` with its `Children`; each with its `XForm`, `a b c d e f` for
//!   x' = a·x + c·y + e, y' = b·x + d·y + f;
//! - `Notes`, last: text LightBurn shows when the project opens if `ShowOnLoad` is 1.

use crate::geom::{arc_cubics, Path, Seg, Shape, P};
use crate::layout::Sheet;
use crate::plan::{LayerPlan, Mode};
use crate::profile::Layer;
use crate::roles::Role;

/// What a placed part puts in a file: its name, and each shape on its layer. A layout sheet is
/// one too: its own notes, and the parts laid on it, each a group in its group.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub part: String,
    pub items: Vec<Item>,
    /// A jig's artwork, engraved on the parts the jig holds: an SVG draws it in its layer's colour.
    pub artwork: bool,
    /// The parts a layout sheet holds.
    pub held: Vec<Drawn>,
}

impl Drawn {
    /// Its shapes and those of the parts it holds.
    pub fn all_items(&self) -> Vec<&Item> {
        let mut out: Vec<&Item> = self.items.iter().collect();
        for d in &self.held {
            out.extend(d.all_items());
        }
        out
    }
}

/// Every shape the file holds.
pub fn all_items(drawn: &[Drawn]) -> Vec<&Item> {
    drawn.iter().flat_map(Drawn::all_items).collect()
}

/// A shape on a layer, in the file's coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub layer: Layer,
    /// The role of the layer it is on: cut (with cut lines), score, engrave or notes.
    pub role: Role,
    pub shape: Shape,
}

/// A number as the file writes it: to 0.1 µm, without a needless fraction.
pub fn num(x: f64) -> String {
    let r = (x * 1e4).round() / 1e4;
    let s = format!("{r:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

/// Text in an XML attribute.
pub fn attr(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#10;"),
            '\r' | '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// A cubic from `p0` split at its middle (de Casteljau's), as two cubics' control points and ends.
fn halves(p0: P, c1: P, c2: P, p3: P) -> Vec<(P, P, P)> {
    let mid = |a: P, b: P| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let (a, b, c) = (mid(p0, c1), mid(c1, c2), mid(c2, p3));
    let (d, e) = (mid(a, b), mid(b, c));
    let m = mid(d, e);
    vec![(a, d, m), (e, c, p3)]
}

/// A path's vertices and primitives, as LightBurn's VertList and PrimList have them.
pub fn vert_prim(p: &Path) -> Option<(String, String)> {
    struct V {
        at: P,
        out: Option<P>,
        inn: Option<P>,
    }
    let mut v = vec![V { at: p.start, out: None, inn: None }];
    // (cubic, from, to)
    let mut prims: Vec<(bool, usize, usize)> = Vec::new();
    let mut at = p.start;
    for s in &p.segs {
        let cubics = match *s {
            Seg::Line(to) => {
                v.push(V { at: to, out: None, inn: None });
                prims.push((false, v.len() - 2, v.len() - 1));
                at = to;
                continue;
            }
            Seg::Arc { c, to, ccw } => arc_cubics(at, c, to, ccw),
            // A contour of one curve would be two vertices in one place, which LightBurn leaves
            // open: it goes in two halves, closed as any other.
            Seg::Cubic(c1, c2, to) if p.closed && p.segs.len() == 1 => halves(at, c1, c2, to),
            Seg::Cubic(c1, c2, to) => vec![(c1, c2, to)],
        };
        for (c1, c2, to) in cubics {
            let last = v.len() - 1;
            v[last].out = Some(c1);
            v.push(V { at: to, out: None, inn: Some(c2) });
            prims.push((true, last, last + 1));
        }
        at = s.end();
    }
    if prims.is_empty() {
        return None;
    }
    if p.closed && v.len() > 2 {
        // The last vertex is the first again: its way in goes to the first vertex.
        let last = v.pop().expect("more than two vertices");
        v[0].inn = last.inn;
        if let Some(pr) = prims.last_mut() {
            pr.2 = 0;
        }
    }
    let mut verts = String::new();
    for x in &v {
        verts.push_str(&format!("V{} {}", num(x.at[0]), num(x.at[1])));
        match x.out {
            Some(c) => verts.push_str(&format!("c0x{}c0y{}", num(c[0]), num(c[1]))),
            None => verts.push_str("c0x1"),
        }
        match x.inn {
            Some(c) => verts.push_str(&format!("c1x{}c1y{}", num(c[0]), num(c[1]))),
            None => verts.push_str("c1x1"),
        }
    }
    // A polygon in short; anything else, a polyline too, piece by piece, as LightBurn saves them.
    let prims = if p.closed && prims.iter().all(|(cubic, ..)| !cubic) {
        "LineClosed".to_string()
    } else {
        prims.iter().map(|(cubic, a, b)| format!("{}{a} {b}", if *cubic { 'B' } else { 'L' })).collect()
    };
    Some((verts, prims))
}

/// One shape as LightBurn's XML, at `indent`; `ids` numbers its vertex and primitive lists.
fn shape(out: &mut String, item: &Item, indent: &str, ids: &mut u32) {
    let k = item.layer.0;
    match &item.shape {
        Shape::Circle { c, r } => {
            out.push_str(&format!("{indent}<Shape Type=\"Ellipse\" CutIndex=\"{k}\" Rx=\"{0}\" Ry=\"{0}\">\n", num(*r)));
            out.push_str(&format!("{indent}    <XForm>1 0 0 1 {} {}</XForm>\n{indent}</Shape>\n", num(c[0]), num(c[1])));
        }
        Shape::Ellipse { c, rx, ry, angle } => {
            let (s, co) = angle.sin_cos();
            out.push_str(&format!("{indent}<Shape Type=\"Ellipse\" CutIndex=\"{k}\" Rx=\"{}\" Ry=\"{}\">\n", num(*rx), num(*ry)));
            out.push_str(&format!(
                "{indent}    <XForm>{} {} {} {} {} {}</XForm>\n{indent}</Shape>\n",
                num(co),
                num(s),
                num(-s),
                num(co),
                num(c[0]),
                num(c[1])
            ));
        }
        Shape::Path(p) => {
            let Some((verts, prims)) = vert_prim(p) else { return };
            *ids += 1;
            out.push_str(&format!("{indent}<Shape Type=\"Path\" CutIndex=\"{k}\" VertID=\"{0}\" PrimID=\"{0}\">\n", ids));
            out.push_str(&format!("{indent}    <XForm>1 0 0 1 0 0</XForm>\n"));
            out.push_str(&format!("{indent}    <VertList>{verts}</VertList>\n"));
            out.push_str(&format!("{indent}    <PrimList>{prims}</PrimList>\n{indent}</Shape>\n"));
        }
    }
}

/// One layer's cut settings.
fn cut_setting(out: &mut String, l: &LayerPlan) {
    let kind = match l.mode {
        Mode::Line => "Cut",
        Mode::Fill => "Scan",
        Mode::Tool => "Tool",
    };
    out.push_str(&format!("    <CutSetting type=\"{kind}\">\n"));
    let mut value = |key: &str, v: String| out.push_str(&format!("        <{key} Value=\"{}\"/>\n", attr(&v)));
    value("index", l.layer.0.to_string());
    value("name", l.name.clone());
    if l.mode != Mode::Tool {
        if let Some(p) = l.setting.power {
            value("minPower", num(p));
            value("maxPower", num(p));
        }
        if let Some(s) = l.setting.speed {
            value("speed", num(s));
        }
        if let Some(k) = l.kerf {
            value("kerf", num(k));
        }
    }
    value("priority", l.priority.to_string());
    if l.mode != Mode::Tool {
        if !l.output {
            value("doOutput", "0".into());
        }
        if let Some(n) = l.setting.passes {
            value("numPasses", n.to_string());
        }
        if l.mode == Mode::Fill {
            // Holes in an engraved region stay unburnt only when the layer's shapes fill together.
            value("scanOpt", "mergeAll".into());
            if let Some(i) = l.interval {
                value("interval", num(i));
            }
        }
    }
    out.push_str("    </CutSetting>\n");
}

/// A placed part as a group at `indent`, its shapes, then the parts it holds (a layout sheet's)
/// each a group in it, as LightBurn saves a group of groups. Nothing when it holds no shape.
fn group(out: &mut String, d: &Drawn, indent: &str, ids: &mut u32) {
    if d.all_items().is_empty() {
        return;
    }
    out.push_str(&format!("{indent}<Shape Type=\"Group\">\n{indent}    <XForm>1 0 0 1 0 0</XForm>\n{indent}    <Children>\n"));
    let inner = format!("{indent}        ");
    for item in &d.items {
        shape(out, item, &inner, ids);
    }
    for h in &d.held {
        group(out, h, &inner, ids);
    }
    out.push_str(&format!("{indent}    </Children>\n{indent}</Shape>\n"));
}

/// The project: the cut settings of the layers used, each placed part as a group (each layout
/// sheet a group of its parts' groups), the sheets' outlines on the notes layer when given one,
/// and the notes.
pub fn write(layers: &[&LayerPlan], drawn: &[Drawn], sheets: &[Sheet], sheet_layer: Option<Layer>, notes: &str, show_notes: bool) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<LightBurnProject AppVersion=\"1.0.06\" FormatVersion=\"1\" MaterialHeight=\"0\" MirrorX=\"False\" MirrorY=\"False\">\n");
    // Only the layers that hold a shape.
    let items = all_items(drawn);
    let used = |l: &Layer| items.iter().any(|i| i.layer == *l) || (sheet_layer == Some(*l) && !sheets.is_empty());
    for l in layers.iter().filter(|l| used(&l.layer)) {
        cut_setting(&mut out, l);
    }
    let mut ids = 0;
    for d in drawn {
        group(&mut out, d, "    ", &mut ids);
    }
    if let Some(layer) = sheet_layer {
        for s in sheets {
            let (w, h) = (s.size[0], s.size[1]);
            out.push_str(&format!("    <Shape Type=\"Rect\" CutIndex=\"{}\" W=\"{}\" H=\"{}\" Cr=\"0\">\n", layer.0, num(w), num(h)));
            out.push_str(&format!("        <XForm>1 0 0 1 {} {}</XForm>\n    </Shape>\n", num(s.origin[0] + w / 2.0), num(s.origin[1] + h / 2.0)));
        }
    }
    out.push_str(&format!("    <Notes ShowOnLoad=\"{}\" Notes=\"{}\"/>\n", u8::from(show_notes), attr(notes)));
    out.push_str("</LightBurnProject>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::RoleSetting;

    fn square() -> Path {
        Path { start: [0.0, 0.0], segs: vec![Seg::Line([10.0, 0.0]), Seg::Line([10.0, 10.0]), Seg::Line([0.0, 10.0]), Seg::Line([0.0, 0.0])], closed: true }
    }

    /// Every element and attribute name found in projects LightBurn itself saved, 0.9.24 to 2.1.01,
    /// that the writer uses (the README's "The .lbrn2 format" names the projects); with the values
    /// of `type`, `Type` and `scanOpt` seen there, and the one short `PrimList` they hold besides
    /// primitives written out (`LineOpen` only 0.9.24 wrote: 1.0.06 on write a polyline's lines).
    const SAVED_BY_LIGHTBURN: [&str; 36] = [
        "LightBurnProject", "AppVersion", "FormatVersion", "MaterialHeight", "MirrorX", "MirrorY", "CutSetting", "type", "Value", "index", "name", "minPower",
        "maxPower", "speed", "kerf", "priority", "doOutput", "numPasses", "scanOpt", "interval", "Shape", "Type", "CutIndex", "VertID", "PrimID", "XForm",
        "VertList", "PrimList", "Children", "Rx", "Ry", "W", "H", "Cr", "Notes", "ShowOnLoad",
    ];
    const VALUES_SAVED_BY_LIGHTBURN: [&str; 9] = ["Cut", "Scan", "Tool", "Path", "Ellipse", "Rect", "Group", "mergeAll", "LineClosed"];

    /// A `PrimList` of primitives written out, `L0 1B1 2`, as (kind, from, to): `None` when it is
    /// not one.
    fn primitives(list: &str) -> Option<Vec<(char, usize, usize)>> {
        let mut out = Vec::new();
        let mut rest = list;
        while let Some(kind) = rest.chars().next() {
            if kind != 'L' && kind != 'B' {
                return None;
            }
            let body = &rest[1..];
            let end = body.find(['L', 'B']).unwrap_or(body.len());
            let (a, b) = body[..end].split_once(' ')?;
            out.push((kind, a.parse().ok()?, b.parse().ok()?));
            rest = &body[end..];
        }
        (!out.is_empty()).then_some(out)
    }

    #[test]
    fn the_writer_uses_only_names_lightburn_itself_writes() {
        let layer = |layer: Layer, mode: Mode, output: bool| LayerPlan {
            layer,
            mode,
            name: "Layer".into(),
            role: Role::Cut,
            setting: RoleSetting { power: Some(50.0), speed: Some(10.0), passes: Some(2) },
            kerf: Some(0.05),
            interval: Some(0.1),
            output,
            artwork: false,
            priority: 0,
        };
        let layers = [layer(Layer(0), Mode::Fill, true), layer(Layer(2), Mode::Line, true), layer(Layer(5), Mode::Line, false), layer(Layer::T1, Mode::Tool, true)];
        let open = |segs: Vec<Seg>| Shape::Path(Path { start: [0.0, 0.0], segs, closed: false });
        let items = vec![
            Item { layer: Layer(0), role: Role::Engrave, shape: Shape::Path(square()) },
            Item { layer: Layer(2), role: Role::Cut, shape: Shape::Ellipse { c: [1.0, 1.0], rx: 2.0, ry: 1.0, angle: 0.5 } },
            Item { layer: Layer(5), role: Role::Note, shape: open(vec![Seg::Cubic([0.0, 1.0], [1.0, 1.0], [1.0, 0.0])]) },
            // A stroke and a polyline, as score lines and hinge slits are.
            Item { layer: Layer(2), role: Role::Cut, shape: open(vec![Seg::Line([5.0, 0.0])]) },
            Item { layer: Layer(2), role: Role::Cut, shape: open(vec![Seg::Line([5.0, 0.0]), Seg::Line([5.0, 2.5]), Seg::Line([7.0, 2.5])]) },
            Item { layer: Layer(2), role: Role::Cut, shape: Shape::Path(Path { start: [0.0, 0.0], segs: vec![Seg::Cubic([0.0, 5.0], [10.0, 5.0], [10.0, 0.0]), Seg::Line([0.0, 0.0])], closed: true }) },
        ];
        // On a layout sheet: a group in the sheet's group, as LightBurn saves a group of groups.
        let part = Drawn { part: "P".into(), items, ..Drawn::default() };
        let sheet = Drawn { part: "Layout sheet 1".into(), held: vec![part], ..Drawn::default() };
        let text = write(&layers.iter().collect::<Vec<_>>(), &[sheet], &[Sheet { origin: [0.0, 0.0], size: [10.0, 10.0] }], Some(Layer::T1), "n", true);
        assert_eq!(text.matches("<Shape Type=\"Group\">").count(), 2, "{text}");
        let mut names = Vec::new();
        for tag in text.split('<').skip(1).filter(|t| !t.starts_with('?') && !t.starts_with('/')) {
            let tag = tag.split('>').next().unwrap_or("").trim_end_matches('/');
            let mut words = tag.split_whitespace();
            names.push(words.next().unwrap_or("").to_string());
            for attribute in words.filter_map(|w| w.split_once('=')) {
                names.push(attribute.0.to_string());
                let v = attribute.1.trim_matches('"');
                if ["type", "Type"].contains(&attribute.0) {
                    assert!(VALUES_SAVED_BY_LIGHTBURN.contains(&v), "{}={v}", attribute.0);
                }
            }
        }
        for n in &names {
            assert!(SAVED_BY_LIGHTBURN.contains(&n.as_str()), "`{n}` is not a name LightBurn writes");
        }
        // Each PrimList as LightBurn writes one: LineClosed, or its primitives from vertex 0 on,
        // each from the vertex the one before reached.
        let lists: Vec<&str> = text.split("<PrimList>").skip(1).map(|t| t.split("</PrimList>").next().unwrap_or("")).collect();
        assert_eq!(lists.len(), 5, "{text}");
        for list in &lists {
            if VALUES_SAVED_BY_LIGHTBURN.contains(list) {
                continue;
            }
            let prims = primitives(list).unwrap_or_else(|| panic!("`{list}` is not a PrimList LightBurn writes"));
            assert_eq!(prims[0].1, 0, "{list}");
            assert!(prims.windows(2).all(|w| w[1].1 == w[0].2), "{list}");
        }
        assert_eq!(lists, ["LineClosed", "B0 1", "L0 1", "L0 1L1 2L2 3", "B0 1L1 0"]);
        // Each layer mode and shape kind was written.
        for v in ["type=\"Scan\"", "type=\"Cut\"", "type=\"Tool\"", "Type=\"Ellipse\"", "Type=\"Path\"", "Type=\"Rect\"", "Type=\"Group\"", "<doOutput Value=\"0\"/>", "Value=\"mergeAll\""] {
            assert!(text.contains(v), "{v}\n{text}");
        }
    }

    #[test]
    fn numbers_and_text_as_the_file_writes_them() {
        assert_eq!([num(3.0), num(0.05), num(-0.00001), num(1.0 / 3.0), num(-12.5)], ["3", "0.05", "0", "0.3333", "-12.5"]);
        assert_eq!(attr("Deck & \"lid\" <1>\nnext"), "Deck &amp; &quot;lid&quot; &lt;1&gt;&#10;next");
    }

    #[test]
    fn a_polygon_is_line_closed_and_a_polyline_its_lines() {
        let (v, p) = vert_prim(&square()).unwrap();
        assert_eq!(v, "V0 0c0x1c1x1V10 0c0x1c1x1V10 10c0x1c1x1V0 10c0x1c1x1");
        assert_eq!(p, "LineClosed");
        // As LightBurn 1.0.06 to 1.3.00 save an open polyline: its lines one by one.
        let open = Path { start: [0.0, 0.0], segs: vec![Seg::Line([5.0, 0.0]), Seg::Line([5.0, 2.5])], closed: false };
        assert_eq!(vert_prim(&open).unwrap(), ("V0 0c0x1c1x1V5 0c0x1c1x1V5 2.5c0x1c1x1".into(), "L0 1L1 2".into()));
    }

    #[test]
    fn curves_carry_their_control_points_on_the_vertices_they_leave_and_reach() {
        // A cubic from (0,0) to (10,0) bulging up, then a line back: the cubic's first control
        // point leaves vertex 0, its second reaches vertex 1.
        let p = Path { start: [0.0, 0.0], segs: vec![Seg::Cubic([0.0, 5.0], [10.0, 5.0], [10.0, 0.0]), Seg::Line([0.0, 0.0])], closed: true };
        let (v, pr) = vert_prim(&p).unwrap();
        assert_eq!(v, "V0 0c0x0c0y5c1x1V10 0c0x1c1x10c1y5");
        assert_eq!(pr, "B0 1L1 0");
        // A half circle closed by its diameter: four Béziers of 45° round the arc, the last vertex
        // the first again.
        let half = Path { start: [5.0, 0.0], segs: vec![Seg::Arc { c: [0.0, 0.0], to: [-5.0, 0.0], ccw: true }, Seg::Line([5.0, 0.0])], closed: true };
        let (v, pr) = vert_prim(&half).unwrap();
        assert_eq!(pr, "B0 1B1 2B2 3B3 4L4 0");
        let k = num(4.0 / 3.0 * (std::f64::consts::PI / 16.0).tan() * 5.0);
        assert!(v.starts_with(&format!("V5 0c0x5c0y{k}c1x1V3.5355 3.5355c0x")), "{v}");
        assert_eq!(v.matches('V').count(), 5);
    }

    #[test]
    fn a_contour_of_one_curve_is_closed_as_any_other() {
        // A teardrop: one cubic out of (0, 0) and back into it, as a fit spline from a point back
        // to it, its handles turned, makes one.
        let drop = Path { start: [0.0, 0.0], segs: vec![Seg::Cubic([8.0, 8.0], [-8.0, 8.0], [0.0, 0.0])], closed: true };
        let (v, p) = vert_prim(&drop).unwrap();
        // Its two halves, the second back into the first vertex, as LightBurn closes a path: the
        // middle vertex at the curve's middle, (0, 6).
        assert_eq!(p, "B0 1B1 0");
        assert_eq!(v, "V0 0c0x4c0y4c1x-4c1y4V0 6c0x-2c0y6c1x2c1y6");
        // Open, it stays one curve.
        assert_eq!(vert_prim(&Path { closed: false, ..drop }).unwrap().1, "B0 1");
    }

    #[test]
    fn the_project_lists_its_layers_then_its_parts_then_its_notes() {
        let cut = LayerPlan {
            layer: Layer(2),
            mode: Mode::Line,
            name: "Cut".into(),
            role: Role::Cut,
            setting: RoleSetting { power: Some(100.0), speed: Some(3.0), passes: Some(2) },
            kerf: Some(0.0),
            interval: None,
            output: true,
            artwork: false,
            priority: 1,
        };
        let engrave = LayerPlan {
            layer: Layer(0),
            mode: Mode::Fill,
            name: "Engrave".into(),
            role: Role::Engrave,
            setting: RoleSetting { power: Some(90.0), speed: Some(60.0), passes: None },
            kerf: None,
            interval: Some(0.1),
            output: true,
            artwork: false,
            priority: 0,
        };
        let notes = LayerPlan { layer: Layer::T1, mode: Mode::Tool, name: "T1".into(), role: Role::Note, setting: RoleSetting::default(), kerf: None, interval: None, output: true, artwork: false, priority: 2 };
        let drawn = vec![Drawn {
            part: "Deck".into(),
            items: vec![
                Item { layer: Layer(2), role: Role::Cut, shape: Shape::Path(square()) },
                Item { layer: Layer(2), role: Role::Cut, shape: Shape::Circle { c: [5.0, 5.0], r: 1.6 } },
                Item { layer: Layer(0), role: Role::Engrave, shape: Shape::Circle { c: [2.0, 2.0], r: 0.5 } },
            ],
            ..Drawn::default()
        }];
        let sheets = [Sheet { origin: [0.0, 0.0], size: [400.0, 300.0] }];
        let text = write(&[&engrave, &cut, &notes], &drawn, &sheets, Some(Layer::T1), "OmiLaser Export\nNo warnings", false);
        let expected = r#"<?xml version="1.0" encoding="UTF-8"?>
<LightBurnProject AppVersion="1.0.06" FormatVersion="1" MaterialHeight="0" MirrorX="False" MirrorY="False">
    <CutSetting type="Scan">
        <index Value="0"/>
        <name Value="Engrave"/>
        <minPower Value="90"/>
        <maxPower Value="90"/>
        <speed Value="60"/>
        <priority Value="0"/>
        <scanOpt Value="mergeAll"/>
        <interval Value="0.1"/>
    </CutSetting>
    <CutSetting type="Cut">
        <index Value="2"/>
        <name Value="Cut"/>
        <minPower Value="100"/>
        <maxPower Value="100"/>
        <speed Value="3"/>
        <kerf Value="0"/>
        <priority Value="1"/>
        <numPasses Value="2"/>
    </CutSetting>
    <CutSetting type="Tool">
        <index Value="30"/>
        <name Value="T1"/>
        <priority Value="2"/>
    </CutSetting>
    <Shape Type="Group">
        <XForm>1 0 0 1 0 0</XForm>
        <Children>
            <Shape Type="Path" CutIndex="2" VertID="1" PrimID="1">
                <XForm>1 0 0 1 0 0</XForm>
                <VertList>V0 0c0x1c1x1V10 0c0x1c1x1V10 10c0x1c1x1V0 10c0x1c1x1</VertList>
                <PrimList>LineClosed</PrimList>
            </Shape>
            <Shape Type="Ellipse" CutIndex="2" Rx="1.6" Ry="1.6">
                <XForm>1 0 0 1 5 5</XForm>
            </Shape>
            <Shape Type="Ellipse" CutIndex="0" Rx="0.5" Ry="0.5">
                <XForm>1 0 0 1 2 2</XForm>
            </Shape>
        </Children>
    </Shape>
    <Shape Type="Rect" CutIndex="30" W="400" H="300" Cr="0">
        <XForm>1 0 0 1 200 150</XForm>
    </Shape>
    <Notes ShowOnLoad="0" Notes="OmiLaser Export&#10;No warnings"/>
</LightBurnProject>
"#;
        assert_eq!(text, expected);
        // Without sheets, a notes layer that holds nothing is left out.
        assert!(!write(&[&engrave, &cut, &notes], &drawn, &[], Some(Layer::T1), "", true).contains("type=\"Tool\""));
    }

    #[test]
    fn a_layout_sheet_is_a_group_of_its_notes_and_its_parts_groups() {
        let cut = LayerPlan { layer: Layer(2), mode: Mode::Line, name: "Cut".into(), role: Role::Cut, setting: RoleSetting::default(), kerf: Some(0.0), interval: None, output: true, artwork: false, priority: 0 };
        let notes = LayerPlan { layer: Layer::T1, mode: Mode::Tool, name: "T1".into(), role: Role::Note, setting: RoleSetting::default(), kerf: None, interval: None, output: true, artwork: false, priority: 1 };
        let part = |name: &str, x: f64| Drawn { part: name.into(), items: vec![Item { layer: Layer(2), role: Role::Cut, shape: Shape::Circle { c: [x, 5.0], r: 2.0 } }], ..Drawn::default() };
        let sheet = Drawn {
            part: "Layout sheet 1".into(),
            items: vec![Item { layer: Layer::T1, role: Role::Note, shape: Shape::Path(square()) }],
            held: vec![part("A", 3.0), part("B", 7.0)],
            ..Drawn::default()
        };
        let text = write(&[&cut, &notes], &[sheet, part("C", 30.0)], &[], None, "", false);
        let groups = r#"    <Shape Type="Group">
        <XForm>1 0 0 1 0 0</XForm>
        <Children>
            <Shape Type="Path" CutIndex="30" VertID="1" PrimID="1">
                <XForm>1 0 0 1 0 0</XForm>
                <VertList>V0 0c0x1c1x1V10 0c0x1c1x1V10 10c0x1c1x1V0 10c0x1c1x1</VertList>
                <PrimList>LineClosed</PrimList>
            </Shape>
            <Shape Type="Group">
                <XForm>1 0 0 1 0 0</XForm>
                <Children>
                    <Shape Type="Ellipse" CutIndex="2" Rx="2" Ry="2">
                        <XForm>1 0 0 1 3 5</XForm>
                    </Shape>
                </Children>
            </Shape>
            <Shape Type="Group">
                <XForm>1 0 0 1 0 0</XForm>
                <Children>
                    <Shape Type="Ellipse" CutIndex="2" Rx="2" Ry="2">
                        <XForm>1 0 0 1 7 5</XForm>
                    </Shape>
                </Children>
            </Shape>
        </Children>
    </Shape>
    <Shape Type="Group">
        <XForm>1 0 0 1 0 0</XForm>
        <Children>
            <Shape Type="Ellipse" CutIndex="2" Rx="2" Ry="2">
                <XForm>1 0 0 1 30 5</XForm>
            </Shape>
        </Children>
    </Shape>
    <Notes"#;
        assert!(text.contains(groups), "{text}");
        // A sheet whose notes are not written is still the group of its parts.
        let bare = Drawn { part: "Layout sheet 1".into(), held: vec![part("A", 3.0)], ..Drawn::default() };
        assert_eq!(write(&[&cut], &[bare], &[], None, "", false).matches("<Shape Type=\"Group\">").count(), 2);
    }
}
