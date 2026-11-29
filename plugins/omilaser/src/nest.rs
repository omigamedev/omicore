//! Laying parts out on sheets (plan R3.4, omicore#51): each part by its bounding box, on shelves,
//! first fit by decreasing height. The tallest part opens a shelf along the sheet's bottom; the
//! parts after it go along that shelf while they fit its width and height, and the first that
//! fits no shelf opens a new one above, on the first sheet with room for it, or on a new sheet.
//! A part may lie turned a quarter, to lie flat (no taller than it is wide) or to fit at all.
//! Simple and predictable: no part overlaps another or the margin, and every gap is kept. Pure
//! geometry, no host calls; lengths in mm.

use omicore::outline::P;

/// Within this of a size, a part still fits (mm): sizes read back from a design carry rounding.
const FIT: f64 = 1e-6;

/// The sheets parts are laid out on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheets {
    /// Width (x) and height (y), mm.
    pub size: [f64; 2],
    /// Kept clear along every edge.
    pub margin: f64,
    /// Kept between parts.
    pub gap: f64,
    /// The most sheets to use.
    pub most: usize,
    /// Whether a part may lie turned a quarter.
    pub turn: bool,
}

/// Where a part went: its sheet, its box's lower left corner on that sheet, and whether it lies
/// turned a quarter counter-clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// The part's index in the list laid out.
    pub item: usize,
    pub sheet: usize,
    pub at: P,
    pub turned: bool,
}

/// A layout: the parts placed, how many sheets they take, and those that didn't go on any: too
/// big for a sheet, or left over once the sheets were full.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Layout {
    pub placed: Vec<Placed>,
    pub sheets: usize,
    pub too_big: Vec<usize>,
    pub left_over: Vec<usize>,
}

struct Shelf {
    sheet: usize,
    /// Its bottom and height on the sheet's usable area, and how far along it is filled.
    y: f64,
    height: f64,
    x: f64,
}

/// Lays out parts whose boxes are `sizes` ([width, height] each) on `s`.
pub fn lay_out(sizes: &[[f64; 2]], s: &Sheets) -> Layout {
    let usable = [s.size[0] - 2.0 * s.margin, s.size[1] - 2.0 * s.margin];
    let fits = |w: f64, h: f64| w <= usable[0] + FIT && h <= usable[1] + FIT;
    let mut out = Layout::default();
    // Each part's way round: flat when either way fits, the way that fits otherwise.
    let mut items: Vec<(usize, f64, f64, bool)> = Vec::new();
    for (i, &[w, h]) in sizes.iter().enumerate() {
        let ways: Vec<(f64, f64, bool)> = [(w, h, false), (h, w, true)].into_iter().filter(|&(a, b, turned)| (!turned || s.turn) && fits(a, b)).collect();
        match ways.into_iter().min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2))) {
            Some((a, b, turned)) => items.push((i, a, b, turned)),
            None => out.too_big.push(i),
        }
    }
    // Tallest first, then widest, then in the order given.
    items.sort_by(|a, b| b.2.total_cmp(&a.2).then(b.1.total_cmp(&a.1)).then(a.0.cmp(&b.0)));
    let mut shelves: Vec<Shelf> = Vec::new();
    // How far up each sheet's shelves reach, the gap above the top one included.
    let mut tops: Vec<f64> = Vec::new();
    for (i, w, h, turned) in items {
        let shelf = shelves.iter().position(|sh| h <= sh.height + FIT && sh.x + w <= usable[0] + FIT);
        let k = match shelf {
            Some(k) => k,
            None => {
                let sheet = match tops.iter().position(|top| top + h <= usable[1] + FIT) {
                    Some(sheet) => sheet,
                    None if tops.len() < s.most => {
                        tops.push(0.0);
                        tops.len() - 1
                    }
                    None => {
                        out.left_over.push(i);
                        continue;
                    }
                };
                shelves.push(Shelf { sheet, y: tops[sheet], height: h, x: 0.0 });
                tops[sheet] += h + s.gap;
                shelves.len() - 1
            }
        };
        let sh = &mut shelves[k];
        out.placed.push(Placed { item: i, sheet: sh.sheet, at: [s.margin + sh.x, s.margin + sh.y], turned });
        sh.x += w + s.gap;
    }
    out.sheets = tops.len();
    out.placed.sort_by_key(|p| (p.sheet, p.item));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheets() -> Sheets {
        Sheets { size: [300.0, 200.0], margin: 3.0, gap: 2.0, most: 10, turn: true }
    }

    /// A placed part's box on its sheet.
    fn rect(p: &Placed, sizes: &[[f64; 2]]) -> [f64; 4] {
        let [w, h] = sizes[p.item];
        let (w, h) = if p.turned { (h, w) } else { (w, h) };
        [p.at[0], p.at[1], p.at[0] + w, p.at[1] + h]
    }

    /// No two parts on a sheet closer than the gap, none in the margin.
    fn sound(l: &Layout, sizes: &[[f64; 2]], s: &Sheets) {
        for (i, a) in l.placed.iter().enumerate() {
            let ra = rect(a, sizes);
            assert!(ra[0] >= s.margin - 1e-9 && ra[1] >= s.margin - 1e-9 && ra[2] <= s.size[0] - s.margin + 1e-9 && ra[3] <= s.size[1] - s.margin + 1e-9, "{a:?} in the margin");
            for b in &l.placed[i + 1..] {
                if a.sheet != b.sheet {
                    continue;
                }
                let rb = rect(b, sizes);
                let apart = ra[2] + s.gap <= rb[0] + 1e-9 || rb[2] + s.gap <= ra[0] + 1e-9 || ra[3] + s.gap <= rb[1] + 1e-9 || rb[3] + s.gap <= ra[1] + 1e-9;
                assert!(apart, "{a:?} and {b:?} closer than the gap");
            }
        }
    }

    #[test]
    fn parts_go_along_shelves_tallest_first() {
        let sizes = [[60.0, 40.0], [100.0, 60.0], [50.0, 50.0], [80.0, 30.0]];
        let s = sheets();
        let l = lay_out(&sizes, &s);
        sound(&l, &sizes, &s);
        assert_eq!((l.sheets, l.too_big.len(), l.left_over.len()), (1, 0, 0));
        // The 60 tall opens the first shelf at the margin; the 50 and the 40 go beside it.
        let at = |i: usize| l.placed.iter().find(|p| p.item == i).unwrap();
        assert_eq!(at(1).at, [3.0, 3.0]);
        assert_eq!(at(2).at, [105.0, 3.0]);
        assert_eq!(at(0).at, [157.0, 3.0]);
        // The 80 × 30 is 219 + 80 wide: past the 297 the sheet has, so it opens a shelf above.
        assert_eq!(at(3).at, [3.0, 65.0]);
        assert!(l.placed.iter().all(|p| !p.turned));
    }

    #[test]
    fn a_part_lies_flat_or_turns_to_fit_and_one_too_big_is_left_out() {
        let s = sheets();
        // Taller than wide: it lies turned, flat. Too tall for the sheet but not too wide: it
        // turns to fit. Too big either way: left out.
        let sizes = [[20.0, 70.0], [250.0, 30.0], [30.0, 250.0], [400.0, 400.0]];
        let l = lay_out(&sizes, &s);
        sound(&l, &sizes, &s);
        let at = |i: usize| l.placed.iter().find(|p| p.item == i).copied();
        assert!(at(0).unwrap().turned && !at(1).unwrap().turned && at(2).unwrap().turned);
        assert_eq!(l.too_big, [3]);
        // Without turning, the tall one doesn't fit at all.
        let fixed = Sheets { turn: false, ..s };
        let l = lay_out(&sizes, &fixed);
        assert_eq!(l.too_big, [2, 3]);
        assert!(l.placed.iter().all(|p| !p.turned));
    }

    #[test]
    fn full_sheets_open_new_ones_up_to_the_most_and_the_rest_is_left_over() {
        let s = Sheets { size: [100.0, 100.0], margin: 5.0, gap: 2.0, most: 2, turn: true };
        // Four 44 × 44 fit on a 90 × 90 usable sheet with a 2 mm gap: 44 + 2 + 44 = 90.
        let sizes = vec![[44.0, 44.0]; 10];
        let l = lay_out(&sizes, &s);
        sound(&l, &sizes, &s);
        assert_eq!(l.sheets, 2);
        assert_eq!(l.placed.len(), 8);
        assert_eq!(l.left_over, [8, 9]);
        assert_eq!(l.placed.iter().filter(|p| p.sheet == 1).count(), 4);
        // Nothing at all: no sheet.
        assert_eq!(lay_out(&[], &s), Layout::default());
    }

    #[test]
    fn many_parts_of_many_sizes_never_overlap() {
        let s = sheets();
        // A spread of sizes, some turned, over several sheets.
        let sizes: Vec<[f64; 2]> = (0..80).map(|i| [10.0 + f64::from((i * 37) % 90), 8.0 + f64::from((i * 53) % 70)]).collect();
        let l = lay_out(&sizes, &s);
        sound(&l, &sizes, &s);
        assert_eq!(l.placed.len() + l.too_big.len() + l.left_over.len(), sizes.len());
        assert!(l.too_big.is_empty() && l.left_over.is_empty() && l.sheets >= 2, "{} sheets", l.sheets);
    }
}
