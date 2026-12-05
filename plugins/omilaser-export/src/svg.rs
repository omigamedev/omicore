//! The laser SVG: one page in millimetres, its `width` and `height` in mm matching its viewBox,
//! so it imports at size whatever DPI a program assumes. Cuts are strokes in the cut layer's
//! colour, scores strokes in the score layer's, engraving filled regions in the engrave layer's,
//! each an exact LightBurn palette colour, so LightBurn puts them on those layers. With the
//! profile's layers, cut C02 #FF0000, score C01 #0000FF and engrave C00 #000000, the same file
//! suits K40 Whisperer: red is cut, blue engraved as a vector, anything else rastered. Notes are
//! left out, since such programs would engrave them. A jig's artwork is drawn in its own layer's
//! colour (C06 cyan), and each of OmiLaser's layout sheets is a group of its parts' groups.

use crate::geom::{arc_angles, Bounds, Map, Seg, Shape};
use crate::lbrn2::{all_items, attr, num, Drawn, Item};
use crate::profile::Profile;
use crate::roles::Role;
use std::f64::consts::PI;

/// The margin round the parts on the page, mm.
pub const MARGIN: f64 = 1.0;

/// A path's data, in the page's coordinates. Arcs are split at half turns, as an SVG arc can't
/// draw a whole circle.
pub fn path_data(s: &Shape) -> String {
    let pt = |p: [f64; 2]| format!("{} {}", num(p[0]), num(p[1]));
    match s {
        Shape::Circle { c, r } => {
            let (a, b) = ([c[0] + r, c[1]], [c[0] - r, c[1]]);
            let r = num(*r);
            format!("M{} A{r} {r} 0 0 1 {} A{r} {r} 0 0 1 {}Z", pt(a), pt(b), pt(a))
        }
        Shape::Ellipse { c, rx, ry, angle } => {
            let u = [rx * angle.cos(), rx * angle.sin()];
            let (a, b) = ([c[0] + u[0], c[1] + u[1]], [c[0] - u[0], c[1] - u[1]]);
            let (rx, ry, deg) = (num(*rx), num(*ry), num(angle.to_degrees()));
            format!("M{} A{rx} {ry} {deg} 0 1 {} A{rx} {ry} {deg} 0 1 {}Z", pt(a), pt(b), pt(a))
        }
        Shape::Path(p) => {
            let mut d = format!("M{}", pt(p.start));
            let mut at = p.start;
            for s in &p.segs {
                match *s {
                    Seg::Line(to) => d.push_str(&format!(" L{}", pt(to))),
                    Seg::Cubic(c1, c2, to) => d.push_str(&format!(" C{} {} {}", pt(c1), pt(c2), pt(to))),
                    Seg::Arc { c, to, ccw } => {
                        let (r, a0, sweep) = arc_angles(at, c, to, ccw);
                        let n = (sweep.abs() / PI - 1e-9).ceil().max(1.0) as usize;
                        let rr = num(r);
                        for k in 1..=n {
                            let a = a0 + sweep * k as f64 / n as f64;
                            let end = if k == n { to } else { [c[0] + r * a.cos(), c[1] + r * a.sin()] };
                            // The page's own sense of turning: its sweep flag is 1 for a positive angle.
                            d.push_str(&format!(" A{rr} {rr} 0 0 {} {}", u8::from(ccw), pt(end)));
                        }
                    }
                }
                at = s.end();
            }
            if p.closed {
                d.push('Z');
            }
            d
        }
    }
}

/// Text in an XML comment, which may hold no `--`: a dash after a dash is kept apart from it by a
/// space, and control characters are left out but for line breaks, as [`attr`] leaves them out.
pub fn comment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' => out.push('\n'),
            '\r' | '\t' => out.push(' '),
            c if c.is_control() => {}
            '-' if out.ends_with('-') => out.push_str(" -"),
            c => out.push(c),
        }
    }
    out
}

/// A placed part's paths, one for each role's colour, in its group with its name; a layout
/// sheet's, a group of its parts' groups. `n` numbers the parts' groups across the page and
/// `sheets` the sheets'. Nothing when it draws nothing (notes are left out).
fn group(d: &Drawn, page: &Map, profile: &Profile, indent: &str, n: &mut usize, sheets: &mut usize) -> String {
    let mut inner = String::new();
    for (role, fill) in [(Role::Cut, false), (Role::Score, false), (Role::Engrave, true)] {
        // An SVG carries no settings: each role in its layer's colour, but a jig's artwork in its
        // own layer's, which LightBurn puts on that layer.
        let colour = |it: &Item| if d.artwork { it.layer.colour() } else { profile.layer(role).colour() };
        let mut colours: Vec<&str> = Vec::new();
        for it in d.items.iter().filter(|it| it.role == role) {
            if !colours.contains(&colour(it)) {
                colours.push(colour(it));
            }
        }
        for c in colours {
            let data: Vec<String> = d.items.iter().filter(|it| it.role == role && colour(it) == c).map(|it| path_data(&it.shape.mapped(page))).collect();
            let look = if fill { format!("fill=\"{c}\" fill-rule=\"evenodd\" stroke=\"none\"") } else { format!("fill=\"none\" stroke=\"{c}\" stroke-width=\"0.1\"") };
            inner.push_str(&format!("{indent}  <path {look} d=\"{}\"/>\n", data.join(" ")));
        }
    }
    let id = if d.held.is_empty() {
        *n += 1;
        format!("part-{n}")
    } else {
        *sheets += 1;
        format!("sheet-{sheets}")
    };
    for h in &d.held {
        inner.push_str(&group(h, page, profile, &format!("{indent}  "), n, sheets));
    }
    if inner.is_empty() {
        return inner;
    }
    format!("{indent}<g id=\"{id}\">\n{indent}  <title>{}</title>\n{inner}{indent}</g>\n", attr(&d.part))
}

/// The SVG of the placed parts, their shapes already in the design's coordinates (Y up): the page
/// is the box round them and a margin, Y down.
pub fn write(title: &str, drawn: &[Drawn], profile: &Profile, notes: &str) -> String {
    let mut b = Bounds::EMPTY;
    for item in all_items(drawn).into_iter().filter(|i| i.role != Role::Note) {
        b.join(&item.shape.bounds());
    }
    if b.is_empty() {
        b = Bounds { min: [0.0, 0.0], max: [0.0, 0.0] };
    }
    let (w, h) = (b.width() + 2.0 * MARGIN, b.height() + 2.0 * MARGIN);
    let page = Map { a: 1.0, b: 0.0, c: 0.0, d: -1.0, e: MARGIN - b.min[0], f: b.max[1] + MARGIN };
    let (w, h) = (num(w), num(h));
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!("<!-- {} -->\n", comment(notes)));
    out.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n"));
    out.push_str(&format!("  <title>{}</title>\n  <desc>{}</desc>\n", attr(title), attr(notes)));
    let (mut n, mut sheets) = (0, 0);
    for d in drawn {
        out.push_str(&group(d, &page, profile, "  ", &mut n, &mut sheets));
    }
    out.push_str("</svg>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Path;
    use crate::lbrn2::Item;
    use crate::profile::Layer;

    #[test]
    fn arcs_turn_the_way_the_page_counts_angles() {
        // A quarter circle in the page's own coordinates (Y down): counter-clockwise in them is
        // the positive angle, sweep flag 1.
        let quarter = Shape::Path(Path { start: [10.0, 0.0], segs: vec![Seg::Arc { c: [0.0, 0.0], to: [0.0, 10.0], ccw: true }], closed: false });
        assert_eq!(path_data(&quarter), "M10 0 A10 10 0 0 1 0 10");
        // Three quarters the other way: split into two arcs of at most a half turn.
        let long = Shape::Path(Path { start: [10.0, 0.0], segs: vec![Seg::Arc { c: [0.0, 0.0], to: [0.0, 10.0], ccw: false }], closed: false });
        assert_eq!(path_data(&long), "M10 0 A10 10 0 0 0 -7.0711 -7.0711 A10 10 0 0 0 0 10");
        assert_eq!(path_data(&Shape::Circle { c: [5.0, 5.0], r: 2.0 }), "M7 5 A2 2 0 0 1 3 5 A2 2 0 0 1 7 5Z");
    }

    #[test]
    fn the_page_is_in_millimetres_with_y_down_and_each_role_in_its_colour() {
        let square = Path { start: [0.0, 0.0], segs: vec![Seg::Line([20.0, 0.0]), Seg::Line([20.0, 10.0]), Seg::Line([0.0, 10.0]), Seg::Line([0.0, 0.0])], closed: true };
        let drawn = vec![Drawn {
            part: "Deck & lid".into(),
            items: vec![
                Item { layer: Layer(2), role: Role::Cut, shape: Shape::Path(square) },
                Item { layer: Layer(1), role: Role::Score, shape: Shape::Path(Path { start: [5.0, 2.0], segs: vec![Seg::Line([5.0, 8.0])], closed: false }) },
                Item { layer: Layer(0), role: Role::Engrave, shape: Shape::Circle { c: [15.0, 7.0], r: 1.0 } },
                Item { layer: Layer::T1, role: Role::Note, shape: Shape::Circle { c: [100.0, 100.0], r: 1.0 } },
            ],
            ..Drawn::default()
        }];
        let text = write("Test design", &drawn, &Profile::default(), "OmiLaser Export");
        let expected = r##"<?xml version="1.0" encoding="UTF-8"?>
<!-- OmiLaser Export -->
<svg xmlns="http://www.w3.org/2000/svg" version="1.1" width="22mm" height="12mm" viewBox="0 0 22 12">
  <title>Test design</title>
  <desc>OmiLaser Export</desc>
  <g id="part-1">
    <title>Deck &amp; lid</title>
    <path fill="none" stroke="#FF0000" stroke-width="0.1" d="M1 11 L21 11 L21 1 L1 1 L1 11Z"/>
    <path fill="none" stroke="#0000FF" stroke-width="0.1" d="M6 9 L6 3"/>
    <path fill="#000000" fill-rule="evenodd" stroke="none" d="M17 4 A1 1 0 0 1 15 4 A1 1 0 0 1 17 4Z"/>
  </g>
</svg>
"##;
        assert_eq!(text, expected);
    }

    #[test]
    fn a_layout_sheet_is_a_group_of_its_parts_and_a_jigs_artwork_takes_its_layers_colour() {
        let stroke = |x: f64| Shape::Path(Path { start: [x, 0.0], segs: vec![Seg::Line([x, 10.0])], closed: false });
        let part = |name: &str, x: f64| Drawn { part: name.into(), items: vec![Item { layer: Layer(2), role: Role::Cut, shape: Shape::Circle { c: [x, 5.0], r: 1.0 } }], ..Drawn::default() };
        // The jig's crosshair on the score layer, its artwork's serial on C06: two colours.
        let mut jig = part("Engrave jig 1x2", 2.0);
        jig.items.push(Item { layer: Layer(1), role: Role::Score, shape: stroke(4.0) });
        let art = Drawn { part: "Engrave jig 1x2 artwork".into(), items: vec![Item { layer: Layer(6), role: Role::Score, shape: stroke(6.0) }], artwork: true, held: vec![] };
        let sheet = Drawn {
            part: "Layout sheet 1".into(),
            items: vec![Item { layer: Layer::T1, role: Role::Note, shape: Shape::Circle { c: [50.0, 50.0], r: 40.0 } }],
            held: vec![jig, art],
            ..Drawn::default()
        };
        let text = write("Jig", &[sheet, part("Plate", 20.0)], &Profile::default(), "");
        // The sheet's notes are left out, and so take no room on the page.
        assert!(text.contains("width=\"22mm\" height=\"12mm\""), "{text}");
        let groups = r##"  <g id="sheet-1">
    <title>Layout sheet 1</title>
    <g id="part-1">
      <title>Engrave jig 1x2</title>
      <path fill="none" stroke="#FF0000" stroke-width="0.1" d="M3 6 A1 1 0 0 1 1 6 A1 1 0 0 1 3 6Z"/>
      <path fill="none" stroke="#0000FF" stroke-width="0.1" d="M4 11 L4 1"/>
    </g>
    <g id="part-2">
      <title>Engrave jig 1x2 artwork</title>
      <path fill="none" stroke="#00E0E0" stroke-width="0.1" d="M6 11 L6 1"/>
    </g>
  </g>
  <g id="part-3">
    <title>Plate</title>
"##;
        assert!(text.contains(groups), "{text}");
    }

    #[test]
    fn the_notes_comment_holds_no_double_dash_and_no_control_characters() {
        // Names with runs of dashes, a control character and a carriage return, as a design's
        // part and sketch names may bring them into the notes.
        let notes = "OmiLaser Export: Box---lid\nWarnings:\n  - The part `A--B\u{7}` (2 -- 3)\r\n  -";
        let text = write("Test", &[], &Profile::default(), notes);
        let (_, after) = text.split_once("<!-- ").expect("a comment");
        let (body, _) = after.split_once(" -->").expect("the comment's end");
        assert!(!body.contains("--"), "{body}");
        assert!(!body.chars().any(|c| c.is_control() && c != '\n'), "{body:?}");
        // Single dashes and the lines stay as they were.
        assert_eq!(body, "OmiLaser Export: Box- - -lid\nWarnings:\n  - The part `A- -B` (2 - - 3) \n  -");
    }
}
