//! Prints the geometry OmiWheels' form pictures draw, as JSON: the rim's and the tire's sections and
//! the treads, worked out by the plugin itself for a 1/10 buggy wheel, so the pictures show what the
//! commands make. `cargo run --quiet -p omiwheels --example sections` (tools/make_pictures.py runs
//! it). Lengths in mm; a section is (r, z), z up the axis from the part's print face.

use omicore::outline::{loops, Piece, P};
use omicore::schema::Params;
use omiwheels::entries::{self, rim, tire, Ctx};
use omiwheels::section::{lugs, spoke_windows, Class, Tread};
use serde_json::{json, Value};

fn rim_plan(ctx: &Ctx, params: Value) -> rim::RimPlan {
    let e = rim::rim();
    let p = Params::check(&e, &params).unwrap();
    rim::plan(&p, ctx).unwrap()
}

fn tire_plan(ctx: &Ctx, params: Value) -> tire::TirePlan {
    let e = tire::tire();
    let p = Params::check(&e, &params).unwrap();
    let (class, sec) = entries::section_of(&p, ctx).unwrap();
    tire::plan(&p, ctx, &class, &sec).unwrap()
}

fn polys(pieces: &[Piece]) -> Vec<Vec<P>> {
    loops(pieces, 0.05)
}

fn main() {
    let ctx = Ctx::defaults();
    let mut rims = serde_json::Map::new();
    for (key, params) in [
        ("spokes", json!({})),
        ("holes", json!({"face": "holes"})),
        ("solid", json!({"face": "solid"})),
        ("dish", json!({"face": "dish", "offset": 12})),
        ("pin", json!({"drive": "pin"})),
        ("ring", json!({"beadlock": "ring"})),
    ] {
        let plan = rim_plan(&ctx, params);
        let windows: Vec<Vec<P>> = match plan.face {
            rim::Face::Spokes => spoke_windows(plan.spokes, plan.spoke_width, plan.hub + 1.0, plan.inside() - 1.0, 1.5).iter().flat_map(|w| polys(w)).collect(),
            _ => Vec::new(),
        };
        rims.insert(key.into(), json!({
            "profile": rim::profile(&plan, &ctx, 3.8),
            "seat": plan.sec.seat(), "tip": plan.sec.tip(), "inside": plan.inside(), "hub": plan.hub, "width": plan.sec.width,
            "mount": plan.mount, "web": plan.web, "spokes": plan.spokes, "windows": windows,
            "ring": plan.beadlock.map(|b| json!({"inner": b.ring_in, "outer": b.ring_out, "thickness": b.ring_t, "circle": b.circle, "seat_w": b.seat_w, "seat_t": b.seat_t})),
        }));
    }
    let mut tires = serde_json::Map::new();
    for (key, params) in [("printed", json!({})), ("foam", json!({"insert": "foam"})), ("solid", json!({"insert": "solid"})), ("ring", json!({"beadlock": "ring"}))] {
        let tp = tire_plan(&ctx, params);
        let insert = match &tp.insert {
            tire::Insert::Printed(p) => json!(p),
            _ => Value::Null,
        };
        let hollow = tp.section.cavity.map(|c| c.outline(tp.sec.marks()[3] + tp.shape.below));
        tires.insert(key.into(), json!({"outline": tp.section.outline, "insert": insert, "hollow": hollow, "below": tp.shape.below, "band": tp.shape.band, "outside": tp.shape.outside, "width": tp.shape.width}));
    }
    let mut treads = serde_json::Map::new();
    for tread in [Tread::Slick, Tread::Ribs, Tread::Blocks, Tread::Chevrons, Tread::Crawler] {
        let class = if tread == Tread::Crawler { "crawler" } else { "buggy" };
        let tp = tire_plan(&ctx, json!({"tread": tread.key(), "class": class, "insert": "solid"}));
        let pitch = if tp.count > 0 { 2.0 * std::f64::consts::PI * tp.shape.band / f64::from(tp.count) } else { 0.0 };
        treads.insert(tread.key().into(), json!({
            "lugs": lugs(tread, pitch, tp.shape.width, ctx.lean()), "pitch": pitch, "count": tp.count,
            "band": tp.shape.band, "outside": tp.shape.outside, "width": tp.shape.width, "outline": tp.section.outline,
            "ribs": tp.shape.ribs.1, "lug_height": tp.lug_height,
        }));
    }
    let buggy = Class::of("buggy", ctx.scale);
    print!("{}", json!({"rims": rims, "tires": tires, "treads": treads, "class": {"bead": buggy.bead, "width": buggy.width}}));
}
