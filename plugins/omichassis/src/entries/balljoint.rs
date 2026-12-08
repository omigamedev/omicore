//! Ball joints (plan, section 6.2, `balljoint`; the visual plan's `ball` card): printed ball studs,
//! rod ends whose cup holds the ball with a snap lip or a screwed ring, links of two rod ends on a
//! printed rod, a bought threaded rod or a turnbuckle, and bought pivot balls with the cups for
//! them. Clearances come from the printer profile.
//!
//! Every part prints as it is used: a stud stands on its flange with its ball on a 45° cone, a cup
//! opens upward, a rod end's shank lies on the bed with its rod's hole along it. The stud sits in
//! its cup on a ball joint, so the link swings every way.

use super::{declare, deg, joints_field, mm, note, readme, reference_field, revolve, sized, slab, Ctx, Hand, Op};
use crate::geometry::{round, V3};
use crate::grain;
use crate::hardware::Size;
use crate::model::{Place, Run};
use crate::outline::Piece;
use crate::parts::{circle, finger_slot, pilot, rect, Cup, Retainer, Shoulder, Stud};
use crate::schema::{choice, int, num, opt, Entry, Opt, Params, When};
use crate::sketch::Plane;
use crate::{Failure, Host};
use omicore::balljoint::{link_thread, PivotBall, PIVOT_BALLS};
use serde_json::{json, Value};
use std::f64::consts::PI;

const KINDS: [Opt; 3] = [
    opt("stud", "Ball stud").tip("A printed ball on a 45° cone and a flange, held on its part by a set screw: the ball prints standing on its flange").image("pictures/kind-stud.png"),
    opt("rod_end", "Rod end").tip("A cup that holds the ball, on a shank with a hole for a threaded rod; with its ball").image("pictures/kind-rod-end.png"),
    opt("link", "Link").tip("Two cups a fixed length apart on a printed rod, or two rod ends on a bought threaded rod or turnbuckle: a tie rod, a camber link").image("pictures/kind-link.png"),
];

const BALLS: [Opt; 2] = [
    opt("printed", "Printed ball").tip("A ball stud printed with the joint: light links, a test fit, or a spare").image("pictures/ball-printed.png"),
    opt("bought", "Bought pivot ball").tip("A steel RC pivot ball, 4.8, 5.8 or 6.8 mm on an M3 or M4 thread: the cup is sized for it").image("pictures/ball-bought.png"),
];

const BOUGHT: [Opt; 4] = [
    opt("auto", "From the scale").tip("4.8 mm at 1/10 and smaller, 6.8 mm at 1/8"),
    opt("4.8", "4.8 mm on M3").tip("1/10 suspension and steering"),
    opt("5.8", "5.8 mm on M3").tip("1/10 servo links and shock ends"),
    opt("6.8", "6.8 mm on M4").tip("1/8 camber and steering links"),
];

const CUPS: [Opt; 2] = [
    opt("snap", "Snap lip").tip("A lip a little narrower than the ball, split into fingers that spring open as it snaps in").image("pictures/cup-snap.png"),
    opt("screwed", "Screwed ring").tip("The cup is open to the ball's equator, and a ring screwed on over it holds the ball: it comes apart without force").image("pictures/cup-screwed.png"),
];

const RODS: [Opt; 3] = [
    opt("printed", "Printed rod").tip("The link is one printed part, a bar with a cup at each end: a fixed length").image("pictures/rod-printed.png"),
    opt("threaded", "Threaded rod").tip("Two rod ends screwed onto a bought threaded rod cut to length: adjust each end by turning it").image("pictures/rod-threaded.png"),
    opt("turnbuckle", "Turnbuckle").tip("Two rod ends on a bought turnbuckle, left- and right-hand threaded: turn it to change the length in place").image("pictures/rod-turnbuckle.png"),
];

const SEATS: [Opt; 3] = [
    opt("snug", "Snug").tip("The profile's snug fit (0.15 mm on the P2S): the ball turns with little play"),
    opt("sliding", "Sliding").tip("The profile's sliding fit (0.35 mm): it turns freely, for links that must not bind"),
    opt("press", "Press").tip("The profile's press fit (−0.05 mm): a little friction holds the ball where it is put"),
];

const THREADS: [Opt; 3] = [opt("auto", "From the ball").tip("M3, or M4 for a 6.8 mm ball"), opt("M3", "M3"), opt("M4", "M4")];

pub fn entry() -> Entry {
    let cupped = || When::NoneOf("kind", &["stud"]);
    let fields = vec![
        choice("kind", "Make", "rod_end", &KINDS).help("What to make: a ball stud, a rod end with its ball, or a link of two").link(readme::BALL_JOINTS).section("Ball joint"),
        choice("ball", "Ball", "printed", &BALLS).help("A printed ball stud, or a bought steel pivot ball that the cup is sized for").link(readme::BALL_JOINTS),
        num("diameter", "Ball Ø (mm, 0 = from the scale)", 0.0, 0.0, 16.0)
            .help("The printed ball's diameter, in mm. 0: 6 at 1/10, scaled, at least 4.8 so that its screw fits. 4.8, 5.8 and 6.8 match bought balls")
            .when(When::NoneOf("ball", &["bought"])),
        choice("bought_ball", "Pivot ball", "auto", &BOUGHT).help("The bought pivot ball, by its diameter and thread").when(When::Is("ball", "bought")),
        choice("cup", "Cup", "snap", &CUPS).help("What holds the ball in its cup: a snap lip with fingers, or a screwed ring").link(readme::CUPS).section("Cup").when(cupped()),
        int("fingers", "Fingers", 4, 3, 6).help("How many fingers the snap lip is split into: more fingers snap on more easily. 4 is usual").when(cupped().and(When::NoneOf("cup", &["screwed"]))),
        choice("seat", "Seat fit", "snug", &SEATS)
            .help("How the ball fits its seat, from the printer's profile, on top of its hole compensation: snug turns with little play, sliding turns freely, press holds it with a little friction")
            .link(readme::PRINTING)
            .when(cupped()),
        num("lip", "Lip interference (mm, 0 = from the material)", 0.0, 0.0, 0.8)
            .help("How much narrower than the ball the snap lip is, in mm: the ball pushes the fingers this far apart going in. 0: 0.25, or 0.5 when the printer's material is TPU")
            .link(readme::CUPS)
            .when(cupped().and(When::NoneOf("cup", &["screwed"]))),
        num("length", "Length, ball to ball (mm, 0 = from the scale)", 0.0, 0.0, 250.0)
            .help("The link's length from one ball's centre to the other's, in mm. 0: 50 at 1/10, scaled")
            .link(readme::LINKS)
            .section("Link")
            .when(When::Is("kind", "link")),
        choice("rod", "Rod", "printed", &RODS).help("What the link's two ends are joined by: a printed rod, or a bought threaded rod or turnbuckle").link(readme::LINKS).when(When::Is("kind", "link")),
        choice("thread", "Rod thread", "auto", &THREADS).help("The thread a rod end's hole takes: the bought rod cuts it in the print").section("Rod end").when(cupped()),
        reference_field("Adds the bought pivot balls and rods as bodies of their own, where they go: references, not printed").section("Options"),
        joints_field("Joints: the ball turns in its cup", "A ball joint between each ball and its cup, so the link swings every way. Clear it to place the parts only"),
    ];
    declare("balljoint", "Ball joint", "Ball joint", fields)
}

/// The ball a cup is made for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ball {
    Printed(Stud),
    /// A bought steel pivot ball on a threaded stud.
    Bought { diameter: f64, thread: Size },
}

impl Ball {
    pub fn diameter(&self) -> f64 {
        match self {
            Ball::Printed(s) => s.ball,
            Ball::Bought { diameter, .. } => *diameter,
        }
    }

    /// The neck under the ball, its radius: what meets the cup's lip as the ball swings. A bought
    /// ball's is its thread's.
    pub fn neck(&self) -> f64 {
        match self {
            Ball::Printed(s) => s.neck,
            Ball::Bought { thread, .. } => thread.diameter() / 2.0, // unverified: no stud's drawing was read
        }
    }

    /// The thread the ball goes onto its part by: a printed stud's set screw, a bought one's stud.
    pub fn thread(&self) -> Size {
        match self {
            Ball::Printed(s) => s.thread,
            Ball::Bought { thread, .. } => *thread,
        }
    }

    /// From the ball's face of its part to the ball's centre: a printed stud's flange to its ball,
    /// a bought stud's shoulder to its ball (a 1.5 shoulder and half a millimetre of neck).
    pub fn rise(&self) -> f64 {
        match self {
            Ball::Printed(s) => s.centre,
            Ball::Bought { diameter, .. } => 1.5 + 0.5 + diameter / 2.0, // unverified
        }
    }

    /// What stands under the ball on its part, which a cup's top can meet as the ball swings: a
    /// printed stud's flange, or a bought stud's shoulder, 2.5 wider than its thread, as
    /// [`build_bought_ball`] draws it.
    pub fn shoulder(&self) -> Shoulder {
        match self {
            Ball::Printed(s) => s.shoulder(),
            Ball::Bought { diameter, thread } => Shoulder { radius: (thread.diameter() + 2.5) / 2.0, below: 0.5 + diameter / 2.0, height: 1.5 }, // unverified
        }
    }

    /// The hardware a ball takes, for the reply.
    pub fn hardware(&self, count: usize) -> String {
        match self {
            Ball::Printed(s) => {
                let l = set_screw_length(s.thread);
                format!("{count} × {} × {l} set screw (ISO 4026): half in the stud, half in its seat", s.thread.name())
            }
            Ball::Bought { diameter, thread } => format!("{count} × pivot ball Ø{} on an {} thread (an RC ball stud)", mm(*diameter), thread.name()),
        }
    }
}

/// The ball the form asks for: a printed stud, or a bought pivot ball.
pub fn ball_of(p: &Params, ctx: &Ctx) -> Result<Ball, Failure> {
    if p.choice("ball") == "bought" {
        let ball = match p.choice("bought_ball") {
            "auto" => PivotBall::for_scale(ctx.scale),
            key => PivotBall::find(key).unwrap_or(PIVOT_BALLS[0]),
        };
        return Ok(Ball::Bought { diameter: ball.diameter, thread: ball.thread });
    }
    let d = sized(p.num("diameter"), 6.0, 4.8, 0.1, ctx.scale);
    let pr = &ctx.printer;
    Stud::new(d, pr.hole_comp, pr.line)
        .map(Ball::Printed)
        .ok_or_else(|| Failure::Input("diameter", format!("is {} mm: a printed ball under 4.8 mm leaves no room round its screw; use a bought pivot ball", mm(d))))
}

/// The cup the form asks for, for `ball`, its floor `floor` deep; checked against the printer's
/// overhang limit and for room to swing.
pub fn cup_of(p: &Params, ctx: &Ctx, ball: &Ball, floor: f64) -> Result<Cup, Failure> {
    let retainer = if p.choice("cup") == "screwed" { Retainer::Screwed } else { Retainer::Snap { fingers: p.int("fingers") } };
    let interference = lip_of(p, ctx);
    let cup = Cup::new(ball.diameter(), seat_fit(p.choice("seat"), ctx), interference, retainer, floor, ctx.printer.hole_comp);
    check_cup(&cup, ball, ctx)?;
    Ok(cup)
}

/// The snap lip's interference the form asks for: the one typed, or 0.25 mm (0.5 in TPU).
pub fn lip_of(p: &Params, ctx: &Ctx) -> f64 {
    match p.num("lip") {
        x if x > 0.0 => x,
        _ if ctx.flexible() => 0.5,
        _ => 0.25,
    }
}

/// The fit class a seat takes from the printer's profile, on the diameter: snug, sliding or
/// press. Hole compensation comes on top.
pub fn seat_fit(choice: &str, ctx: &Ctx) -> f64 {
    let pr = &ctx.printer;
    match choice {
        "sliding" => pr.fit_sliding,
        "press" => pr.fit_press,
        _ => pr.fit_snug,
    }
}

/// The same field, shown when `when` holds instead.
pub fn with_when(mut field: crate::schema::Field, when: When) -> crate::schema::Field {
    field.when = Some(when);
    field
}

/// How far `ball` swings in `cup` every way, degrees: until its neck meets the cup's lip or the
/// mouth's rim, or what stands under it on its part (a stud's flange, a bought ball's shoulder)
/// meets the cup's top.
pub fn swing(cup: &Cup, ball: &Ball, ctx: &Ctx) -> f64 {
    let pr = &ctx.printer;
    cup.misalignment(ball.neck(), pr.line, pr.hole_comp).min(cup.shoulder_swing(&ball.shoulder(), pr.line, pr.hole_comp, None))
}

/// A cup's lip must print within the overhang limit, and leave the ball room to swing.
pub fn check_cup(cup: &Cup, ball: &Ball, ctx: &Ctx) -> Result<(), Failure> {
    let pr = &ctx.printer;
    if cup.lip_angle() > pr.overhang + 1e-9 {
        return Err(Failure::Input("lip", format!("leans the lip {:.1}° over the ball, past the printer's {:.1}° overhang limit: use less interference", cup.lip_angle(), pr.overhang)));
    }
    let neck = cup.misalignment(ball.neck(), pr.line, pr.hole_comp);
    let swing = swing(cup, ball, ctx);
    if swing < 10.0 {
        if swing < neck {
            let field = if matches!(ball, Ball::Printed(_)) { "diameter" } else { "bought_ball" };
            return Err(Failure::Input(field, format!("leaves the ball {swing:.1}° to swing before what stands under it meets the cup's top, and a ball joint needs 10° or more: a larger ball")));
        }
        return Err(Failure::Input("lip", format!("leaves the ball {swing:.1}° to swing, and a ball joint needs 10° or more: use less interference or a larger ball")));
    }
    Ok(())
}

/// A rod end's shank, along +X from its cup: where it starts and ends, its width and top, the
/// rod's height and its hole (as drawn) and depth, and how far round the cup it is cut back to the
/// cup's top when it rises past it (as drawn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shank {
    pub from: f64,
    pub end: f64,
    pub width: f64,
    pub top: f64,
    pub rod: f64,
    pub hole: f64,
    pub depth: f64,
    pub thread: Size,
    pub relief: Option<f64>,
}

/// The wall round a rod's hole, and round a cup.
const ROD_WALL: f64 = 1.6;

/// The rod thread the form asks for, for `ball`.
pub fn thread_of(p: &Params, ball: &Ball) -> Size {
    match p.choice("thread") {
        "M3" => Size::M3,
        "M4" => Size::M4,
        _ => link_thread(ball.diameter()),
    }
}

/// The floor a cup needs under its seat so that a rod end's shank, standing on the bed, holds its
/// rod's hole with walls: a snap cup's rod runs through the ball's centre, a screwed cup's halfway
/// up its body.
pub fn floor_for(thread: Size, ball: f64, screwed: bool, ctx: &Ctx) -> f64 {
    let half = pilot(thread, ctx.printer.hole_comp) / 2.0 + ROD_WALL;
    let seat = (ball + ctx.printer.hole_comp) / 2.0;
    let least = if screwed { 2.0 * half - seat } else { half - seat };
    ctx.layers(least.max(1.2))
}

/// The shank for `cup` and its `ball`: as wide as the rod's hole and its walls, standing on the
/// bed, the rod's hole along it from its end, two diameters and a millimetre deep. A snap cup's
/// rod runs through the ball's centre, so the shank rises past the cup's top; round the cup it is
/// cut back to the cup's top, as far out as the ball's flange or shoulder comes below the shank's
/// top through the ball's swing, and the rod's hole starts past that.
pub fn shank_for(cup: Cup, ball: &Ball, thread: Size, ctx: &Ctx) -> (Cup, Shank) {
    let pr = &ctx.printer;
    let hole = pilot(thread, pr.hole_comp);
    let half = hole / 2.0 + ROD_WALL;
    let (rod, top) = match cup.retainer {
        Retainer::Snap { .. } => (cup.centre(), cup.centre() + half),
        Retainer::Screwed => (cup.centre() / 2.0, cup.centre()),
    };
    let relief = (top > cup.height + 1e-9).then(|| cup.relief(&ball.shoulder(), swing(&cup, ball, ctx), top, pr.line, pr.gap, pr.hole_comp));
    let depth = 2.0 * thread.diameter() + 1.0;
    let from = cup.seat.max(cup.outer() - 2.0 * pr.line) + 0.01;
    let start = (cup.outer() + 1.0).max(relief.map_or(0.0, |r| r + 1.0));
    (cup, Shank { from, end: start + depth, width: 2.0 * half, top, rod, hole, depth, thread, relief })
}

/// How tall a printed link's rod is: as its cups, for a printed rod holds no thread.
pub fn bar_top(cup: &Cup, shank: &Shank) -> f64 {
    cup.height.min(shank.top)
}

/// What the form asks for, worked out and checked.
#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: String,
    pub ball: Ball,
    pub cup: Option<Cup>,
    pub shank: Option<Shank>,
    pub length: f64,
    pub rod: String,
    /// What a link's parts are called: `Link`, or `Tie rod` and `Drag link` in a steering linkage.
    pub label: String,
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let kind = p.choice("kind").to_string();
    let ball = ball_of(p, ctx)?;
    if kind == "stud" {
        if let Ball::Bought { .. } = ball {
            return Err(Failure::Input("ball", "is a bought pivot ball, which needs no printed stud: make a rod end or a link, whose cups take it".into()));
        }
        return Ok(Plan { kind, ball, cup: None, shank: None, length: 0.0, rod: String::new(), label: "Link".into() });
    }
    let thread = thread_of(p, &ball);
    let floor = floor_for(thread, ball.diameter(), p.choice("cup") == "screwed", ctx);
    let cup = cup_of(p, ctx, &ball, floor)?;
    let (cup, shank) = shank_for(cup, &ball, thread, ctx);
    let rod = p.choice("rod").to_string();
    let mut length = 0.0;
    if kind == "link" {
        // From the scale, as long as its two ends need.
        let least = if rod == "printed" { 2.0 * cup.outer() + 3.0 } else { 2.0 * shank.end + 2.0 };
        length = sized(p.num("length"), 50.0, (least.max(15.0) - 1e-9).ceil(), 1.0, ctx.scale);
        if length < least - 1e-9 {
            return Err(Failure::Input("length", format!("is {} mm: the link's two ends need {} mm or more, ball to ball", mm(length), mm(least))));
        }
    }
    Ok(Plan { kind, ball, cup: Some(cup), shank: Some(shank), length, rod, label: "Link".into() })
}

/// How long a bought rod is between two rod ends `length` apart: from one hole's bottom to the
/// other's. And how much longer turning the ends out makes the link, keeping 1.5 diameters of
/// thread in each.
pub fn rod_length(shank: &Shank, length: f64) -> (f64, f64) {
    let rod = length - 2.0 * (shank.end - shank.depth);
    (rod, 2.0 * (shank.depth - 1.5 * shank.thread.diameter()))
}

/// Builds a printed ball stud as a part of its own, standing on its flange. Returns its index.
pub fn build_stud(run: &mut Run, ctx: &Ctx, stud: &Stud, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    revolve(run, &name, "ball", hand, [0.0, 0.0], &stud.profile(ctx.bed_chamfer()), Op::New)?;
    revolve(run, &name, "pilot", hand, [0.0, 0.0], &stud.pilot_profile(STUD_MOUTH), Op::Cut)?;
    run.print_face(stud_face(stud, ctx))?;
    // The link pulls the ball sideways, bending the neck across the layers: the set screw, half in
    // the stud from its flange up, carries it there when it reaches past the neck's top (M3 × 8);
    // a shorter one (M2 × 5, M2.5 × 6) ends inside the neck, which then stands alone.
    let half = set_screw_length(stud.thread) as f64 / 2.0;
    let neck = grain::bend("the ball's neck", grain::Z);
    let neck = if half >= stud.flange_height + crate::parts::STUD_NECK {
        neck.steel(format!("the {} set screw, half of it up the stud from its flange, past the neck", stud.thread.name()))
    } else {
        neck
    };
    run.layers(ctx.grain("standing on its flange").load(neck).load(grain::thread("the set screw's pilot", grain::Z)));
    Ok(index)
}

/// How long the set screw (ISO 4026) that holds a printed stud is, for its thread (mm): half in
/// the stud, half in its seat.
pub fn set_screw_length(thread: Size) -> u32 {
    match thread {
        Size::M2 => 5,
        Size::M2_5 => 6,
        _ => 8,
    }
}

/// Where a stud's print face is marked: the middle of the flange's flat ring on the bed, between
/// the pilot's chamfered mouth and the flange's chamfer.
pub fn stud_face(stud: &Stud, ctx: &Ctx) -> V3 {
    let (inner, outer) = (stud.pilot / 2.0 + STUD_MOUTH, stud.flange - ctx.bed_chamfer());
    [round((inner + outer) / 2.0), 0.0, 0.0]
}

/// The chamfer at the mouth of a stud's pilot, on the bed.
pub const STUD_MOUTH: f64 = 0.3;

/// Builds a bought pivot ball as a reference body: the ball, its neck and shoulder, and the
/// threaded stud below its shoulder. Returns its index.
pub fn build_bought_ball(run: &mut Run, diameter: f64, thread: Size, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let d = thread.diameter();
    let centre = 1.5 + 0.5 + diameter / 2.0;
    run.feature("solid.cylinder", json!({"diameter": round(d + 2.5), "height": 1.5, "base": [0.0, 0.0, 0.0], "axis": "Z", "operation": "new", "name": format!("{name} shoulder"), "body_name": name}))?;
    let body = run.body();
    run.feature("solid.cylinder", json!({"diameter": d, "height": round(centre), "base": [0.0, 0.0, 1.0], "axis": "Z", "operation": "join", "targets": [body], "name": format!("{name} neck")}))?;
    run.feature("solid.cylinder", json!({"diameter": d, "height": round(2.0 * d), "base": [0.0, 0.0, round(-2.0 * d)], "axis": "Z", "operation": "join", "targets": [body], "name": format!("{name} thread")}))?;
    run.feature("solid.sphere", json!({"diameter": diameter, "center": [0.0, 0.0, round(centre)], "operation": "join", "targets": [body], "name": format!("{name} ball")}))?;
    Ok(index)
}

/// Builds `ball` as a part: a printed stud, or a bought ball's reference. Returns its index, or
/// none for a bought ball when the references are not shown.
pub fn build_ball(run: &mut Run, ctx: &Ctx, ball: &Ball, show: bool) -> Result<Option<usize>, Failure> {
    match ball {
        Ball::Printed(s) => Ok(Some(build_stud(run, ctx, s, &stud_stem(ball))?)),
        Ball::Bought { diameter, thread } if show => Ok(Some(build_bought_ball(run, *diameter, *thread, &stud_stem(ball))?)),
        Ball::Bought { .. } => Ok(None),
    }
}

/// The ball's part name.
pub fn stud_stem(ball: &Ball) -> String {
    match ball {
        Ball::Printed(s) => format!("Ball stud {}", mm(s.ball)),
        Ball::Bought { diameter, .. } => format!("Pivot ball {} (reference)", mm(*diameter)),
    }
}

/// Where a ball sits in a cup at `at` whose ball's centre is `centre` above the bed, the cup
/// opening up: the ball's part upside down, its centre on the cup's.
pub fn ball_in_cup(ball: &Ball, at: [f64; 2], centre: f64) -> Place {
    Place::about_x(PI).then(&Place::shift([at[0], at[1], round(centre + ball.rise())]))
}

/// The solid of a cup at `at` on the part being built: a round boss with its bed edge chamfered,
/// up to the cup's top. Joined to the part, or its body.
/// `tag` tells a part's cups apart: "" for its one cup, or "A" and "B".
#[allow(clippy::too_many_arguments)]
pub fn cup_boss(run: &mut Run, part: &str, ctx: &Ctx, cup: &Cup, at: [f64; 2], hand: Hand, op: Op, tag: &str) -> Result<(), Failure> {
    let (r, h, c) = (cup.outer(), cup.height, ctx.bed_chamfer());
    let profile = vec![crate::outline::polygon(&[[0.0, 0.0], [r - c, 0.0], [r, c], [r, h], [0.0, h]])];
    revolve(run, part, &tagged("cup", tag), hand, at, &profile, op)
}

/// A feature's `what`, with a part's cup's tag after it.
fn tagged(what: &str, tag: &str) -> String {
    if tag.is_empty() {
        what.to_string()
    } else {
        format!("{what} {tag}")
    }
}

/// Cuts a cup's seat, lip and mouth, and its fingers' slots, the slots spread over the free arc
/// from `free.0` to `free.1` radians (the part's other material lies outside it).
#[allow(clippy::too_many_arguments)]
pub fn cup_cavity(run: &mut Run, part: &str, ctx: &Ctx, cup: &Cup, at: [f64; 2], hand: Hand, free: (f64, f64), tag: &str) -> Result<(), Failure> {
    revolve(run, part, &tagged("seat", tag), hand, at, &cup.cavity(ctx.printer.line), Op::Cut)?;
    if let Retainer::Snap { fingers } = cup.retainer {
        let n = f64::from(fingers);
        let width = finger_slot(ctx.printer.line);
        let slots: Vec<Piece> = (0..fingers)
            .flat_map(|k| {
                let a = free.0 + (f64::from(k) + 0.5) * (free.1 - free.0) / n;
                Cup { retainer: Retainer::Snap { fingers: 1 }, ..*cup }.slots(a, width)
            })
            .map(|s| s.moved(crate::outline::Move::at(0.0, at)))
            .collect();
        let from = cup.centre();
        super::extrude(run, part, &tagged("fingers", tag), hand, Plane::Across(from), &slots, 0.0, cup.height - from + 0.5, Op::Cut, json!({}))?;
    }
    if cup.retainer == Retainer::Screwed {
        // The ring's two screws, across the cup from the shank.
        let (r, d) = ring_screws(cup, ctx);
        let holes = [circle([at[0], at[1] + r], d / 2.0), circle([at[0], at[1] - r], d / 2.0)];
        let depth = 5.0;
        super::extrude(run, part, &tagged("ring screws", tag), hand, Plane::Across(cup.height - depth), &holes, 0.0, depth + 0.5, Op::Cut, json!({}))?;
    }
    Ok(())
}

/// A screwed cup's ring screws: how far out they are, and the pilot they cut their thread in.
fn ring_screws(cup: &Cup, ctx: &Ctx) -> (f64, f64) {
    (cup.seat + 1.0 + 1.3, pilot(Size::M2, ctx.printer.hole_comp))
}

/// Builds a screwed cup's ring as a part of its own, as it prints and is used: its underside on
/// the cup's top. Returns its index.
pub fn build_ring(run: &mut Run, ctx: &Ctx, cup: &Cup, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let (r, h, c) = (cup.outer(), cup.ring_height(), ctx.bed_chamfer());
    let mut outline = vec![[0.0, 0.0], [r - c, 0.0], [r, c], [r, h], [0.0, h]];
    if c <= 0.0 {
        outline.remove(1);
    }
    let hand = Hand::DRAWN;
    revolve(run, &name, "ring", hand, [0.0, 0.0], &[crate::outline::polygon(&outline)], Op::New)?;
    revolve(run, &name, "hole", hand, [0.0, 0.0], &cup.ring_hole(ctx.printer.line), Op::Cut)?;
    let (sr, _) = ring_screws(cup, ctx);
    let clear = ctx.hole(Size::M2.clearance(crate::hardware::Clearance::Medium));
    super::extrude(run, &name, "screw holes", hand, Plane::Across(-0.5), &[circle([0.0, sr], clear / 2.0), circle([0.0, -sr], clear / 2.0)], 0.0, h + 1.0, Op::Cut, json!({}))?;
    run.print_face([round((cup.seat + r) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("flat").load(grain::hoop("the ring round the ball", grain::Z)).load(grain::press("the ring under its screws", grain::Z)));
    Ok(index)
}

/// The rod end's body, on the part being built: the cup's boss, the shank, the seat and the
/// fingers, and the rod's hole along the shank from its end.
fn rod_end_body(run: &mut Run, name: &str, ctx: &Ctx, cup: &Cup, shank: &Shank) -> Result<(), Failure> {
    let hand = Hand::DRAWN;
    cup_boss(run, name, ctx, cup, [0.0, 0.0], hand, Op::New, "")?;
    let (w, from, end) = (shank.width / 2.0, shank.from - 1.0, shank.end);
    slab(run, name, "shank", hand, &|i: f64| vec![rect([from, -w + i], [end - i, w - i])], shank.top, ctx.bed_chamfer(), Op::Join)?;
    if let Some(r) = shank.relief {
        // Cut back round the cup to its top, clear of the ball's flange as it swings.
        super::extrude(run, name, "relief", hand, Plane::Across(cup.height), &[circle([0.0, 0.0], r)], 0.0, shank.top - cup.height + 0.5, Op::Cut, json!({}))?;
    }
    // The fingers spread over the arc away from the shank.
    let clear = (w / cup.outer()).min(1.0).asin() + 0.25;
    cup_cavity(run, name, ctx, cup, [0.0, 0.0], hand, (clear, 2.0 * PI - clear), "")?;
    rod_hole(run, name, hand, shank)
}

/// The loads a cup on a part carries, added to its grain: the ball pushing its seat open, and the
/// ball pulled out past its snap lip's fingers, which stand across the layers, or held by its
/// ring, whose screws stand in pilots across them.
pub fn cup_loads(g: grain::Grain, cup: &Cup) -> grain::Grain {
    let g = g.load(grain::hoop("the cup's seat round the ball", grain::Z));
    match cup.retainer {
        Retainer::Snap { .. } => g.load(grain::snap("the cup's fingers", grain::Z)),
        Retainer::Screwed => g.load(grain::thread("the ring's screws' pilots", grain::Z)),
    }
}

/// A rod end's grain: lying flat, its cup opening up; the link pulls its shank, and its rod
/// along the hole lying in the shank.
fn rod_end_loads(ctx: &Ctx, cup: &Cup) -> grain::Grain {
    cup_loads(ctx.grain("flat, its cup opening up").load(grain::pull("the shank", grain::X)).load(grain::thread("the rod's hole along the shank", grain::X)), cup)
}

/// The rod's hole, round (the rod cuts its thread in it), along +X into the shank's end.
fn rod_hole(run: &mut Run, name: &str, hand: Hand, shank: &Shank) -> Result<(), Failure> {
    let plane = Plane::Custom { origin: [round(shank.end - shank.depth), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    super::extrude(run, name, "rod hole", hand, plane, &[circle([0.0, round(shank.rod)], shank.hole / 2.0)], 0.0, shank.depth + 0.5, Op::Cut, json!({}))
}

/// What a link built: its parts' indices and its balls' centres in its own frame.
pub struct Built {
    /// The part each ball's cup is in (the link itself for a printed rod), first and second.
    pub ends: [usize; 2],
    /// The balls' parts, first and second (none: bought balls not shown).
    pub balls: [Option<usize>; 2],
    /// Every printed part made.
    pub printed: Vec<usize>,
    /// The balls' centres, in the link's frame.
    pub centres: [V3; 2],
    pub rod: Option<usize>,
    pub rings: Vec<usize>,
}

/// The link's part names, for the run's stems.
pub fn link_stems(plan: &Plan, with_balls: bool) -> Vec<String> {
    let cup = plan.cup.expect("a link has cups");
    let shank = plan.shank.expect("a link has shanks");
    let mut stems = vec![if plan.rod == "printed" { link_stem(plan) } else { rod_end_stem(plan) }];
    if plan.rod != "printed" {
        stems.push(rod_stem(plan, &shank));
    }
    if cup.retainer == Retainer::Screwed {
        stems.push(ring_stem(plan));
    }
    if with_balls {
        stems.push(stud_stem(&plan.ball));
    }
    stems
}

fn link_stem(plan: &Plan) -> String {
    format!("{} {} x {}", plan.label, mm(plan.ball.diameter()), mm(plan.length))
}

fn rod_end_stem(plan: &Plan) -> String {
    let cup = plan.cup.map_or("snap", |c| if c.retainer == Retainer::Screwed { "screwed" } else { "snap" });
    let what = if plan.label == "Link" { "Rod end".to_string() } else { format!("{} end", plan.label) };
    format!("{what} {} {cup} {}", mm(plan.ball.diameter()), plan.shank.map_or(Size::M3, |s| s.thread).name())
}

fn ring_stem(plan: &Plan) -> String {
    let what = if plan.label == "Link" { "Cup ring".to_string() } else { format!("{} ring", plan.label) };
    format!("{what} {}", mm(plan.ball.diameter()))
}

fn rod_stem(plan: &Plan, shank: &Shank) -> String {
    let (rod, _) = rod_length(shank, plan.length);
    let what = if plan.rod == "turnbuckle" { "turnbuckle" } else { "rod" };
    let of = if plan.label == "Link" { String::new() } else { format!(" ({})", plan.label.to_lowercase()) };
    format!("{} {what} {}{of} (reference)", shank.thread.name(), mm(rod))
}

/// Builds a link: its two cups `plan.length` apart along +X, opening up, with their balls in
/// them when `with_balls`, a bought rod's reference when `show`.
pub fn build_link(run: &mut Run, ctx: &Ctx, plan: &Plan, with_balls: bool, show: bool) -> Result<Built, Failure> {
    let cup = plan.cup.expect("a link has cups");
    let shank = plan.shank.expect("a link has shanks");
    let length = plan.length;
    let hand = Hand::DRAWN;
    let mut printed = Vec::new();
    let (ends, rod) = if plan.rod == "printed" {
        let (index, name) = run.part(&link_stem(plan))?;
        cup_boss(run, &name, ctx, &cup, [0.0, 0.0], hand, Op::New, "A")?;
        cup_boss(run, &name, ctx, &cup, [length, 0.0], hand, Op::Join, "B")?;
        let (w, top) = (shank.width / 2.0, bar_top(&cup, &shank));
        slab(run, &name, "rod", hand, &|i: f64| vec![rect([shank.from - 1.0, -w + i], [length - shank.from + 1.0, w - i])], top, ctx.bed_chamfer(), Op::Join)?;
        let clear = (w / cup.outer()).min(1.0).asin() + 0.25;
        cup_cavity(run, &name, ctx, &cup, [0.0, 0.0], hand, (clear, 2.0 * PI - clear), "A")?;
        cup_cavity(run, &name, ctx, &cup, [length, 0.0], hand, (PI + clear, 3.0 * PI - clear), "B")?;
        run.print_face([round(length / 2.0), 0.0, 0.0])?;
        run.layers(cup_loads(ctx.grain("flat, its cups opening up").load(grain::pull("the link", grain::X)), &cup));
        printed.push(index);
        ([index, index], None)
    } else {
        let (first, name) = run.part(&rod_end_stem(plan))?;
        rod_end_body(run, &name, ctx, &cup, &shank)?;
        run.print_face([round((shank.from + shank.end - shank.depth) / 2.0), 0.0, 0.0])?;
        run.layers(rod_end_loads(ctx, &cup));
        let second = run.again(first, Place::about_z(PI).then(&Place::shift([round(length), 0.0, 0.0])))?;
        printed.push(first);
        let rod = if show {
            let (index, name) = run.part(&rod_stem(plan, &shank))?;
            let (l, _) = rod_length(&shank, length);
            let start = shank.end - shank.depth;
            run.feature("solid.cylinder", json!({"diameter": shank.thread.diameter(), "height": round(l), "base": [round(start), 0.0, round(shank.rod)], "axis": "X", "operation": "new", "name": name, "body_name": name}))?;
            Some(index)
        } else {
            None
        };
        ([first, second], rod)
    };
    let mut rings = Vec::new();
    if cup.retainer == Retainer::Screwed {
        let ring = build_ring(run, ctx, &cup, &ring_stem(plan))?;
        run.place(ring, Place::shift([0.0, 0.0, round(cup.height)]));
        let other = run.again(ring, Place::about_z(PI).then(&Place::shift([round(length), 0.0, round(cup.height)])))?;
        printed.push(ring);
        rings = vec![ring, other];
    }
    let mut balls = [None, None];
    if with_balls {
        if let Some(first) = build_ball(run, ctx, &plan.ball, show)? {
            run.place(first, ball_in_cup(&plan.ball, [0.0, 0.0], cup.centre()));
            let second = run.again(first, ball_in_cup(&plan.ball, [length, 0.0], cup.centre()))?;
            if matches!(plan.ball, Ball::Printed(_)) {
                printed.push(first);
            }
            balls = [Some(first), Some(second)];
        }
    }
    let centres = [[0.0, 0.0, cup.centre()], [length, 0.0, cup.centre()]];
    Ok(Built { ends, balls, printed, centres, rod, rings })
}

/// Joins a built link: its first ball held where it is, the link swinging on it, the second ball
/// swinging in the second cup; a bought rod and the second rod end held on the first, the rings on
/// their cups. `held` says whether the first ball is held to the design (else it is left to the
/// part it sits on).
pub fn join_link(run: &mut Run, built: &Built, held: bool) {
    let [a, b] = built.centres;
    let first_end = built.ends[0];
    if let Some(ball) = built.balls[0] {
        if held {
            run.fixed(ball);
        }
        run.ball(first_end, Some(ball), a);
    } else if held {
        run.ball(first_end, None, a);
    }
    if built.ends[1] != first_end {
        run.fixed_on(built.ends[1], first_end);
    }
    if let Some(rod) = built.rod {
        run.fixed_on(rod, first_end);
    }
    for (k, ring) in built.rings.iter().enumerate() {
        run.fixed_on(*ring, built.ends[k.min(1)]);
    }
    if let Some(ball) = built.balls[1] {
        run.ball(ball, Some(built.ends[1]), b);
    }
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let show = p.flag("reference") && !ctx.preview;
    let joints = p.flag("joints") && !ctx.preview;
    let pr = &ctx.printer;
    let mut out = json!({"made": plan.kind, "settings": ctx.describe()});
    let mut hardware: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    out["ball"] = match &plan.ball {
        Ball::Printed(s) => json!({"kind": "printed", "diameter_mm": round(s.ball), "thread": s.thread.name(), "neck_mm": round(2.0 * s.neck), "centre_above_flange_mm": round(s.centre)}),
        Ball::Bought { diameter, thread } => json!({"kind": "bought", "diameter_mm": diameter, "thread": thread.name()}),
    };
    match plan.kind.as_str() {
        "stud" => {
            let Ball::Printed(stud) = plan.ball else { unreachable!("a stud is printed") };
            let mut run = ctx.start(host, &[stud_stem(&plan.ball)])?;
            build_stud(&mut run, ctx, &stud, &stud_stem(&plan.ball))?;
            hardware.push(plan.ball.hardware(1));
            out["print"] = json!({"orientation": "standing on its flange: the ball rests on a 45° cone, so nothing overhangs", "material": pr.material, "note": "printed balls suit light links; a steel pivot ball carries a suspension's loads"});
            out["hardware"] = json!(hardware);
            run.finish(&mut out)?;
            return Ok(out);
        }
        "rod_end" => {
            let (cup, shank) = (plan.cup.unwrap(), plan.shank.unwrap());
            let mut stems = vec![rod_end_stem(&plan), stud_stem(&plan.ball)];
            if cup.retainer == Retainer::Screwed {
                stems.push(ring_stem(&plan));
            }
            let mut run = ctx.start(host, &stems)?;
            let (end, name) = run.part(&rod_end_stem(&plan))?;
            rod_end_body(&mut run, &name, ctx, &cup, &shank)?;
            run.print_face([round((shank.from + shank.end - shank.depth) / 2.0), 0.0, 0.0])?;
            run.layers(rod_end_loads(ctx, &cup));
            let ring = if cup.retainer == Retainer::Screwed {
                let ring = build_ring(&mut run, ctx, &cup, &ring_stem(&plan))?;
                run.place(ring, Place::shift([0.0, 0.0, round(cup.height)]));
                Some(ring)
            } else {
                None
            };
            let ball = build_ball(&mut run, ctx, &plan.ball, show)?;
            if let Some(b) = ball {
                run.place(b, ball_in_cup(&plan.ball, [0.0, 0.0], cup.centre()));
            }
            if joints {
                let built = Built { ends: [end, end], balls: [ball, None], printed: Vec::new(), centres: [[0.0, 0.0, cup.centre()]; 2], rod: None, rings: ring.into_iter().collect() };
                join_link(&mut run, &built, true);
            }
            describe_cup(&mut out, &plan, &cup, ctx);
            out["shank"] = json!({"length_mm": round(shank.end), "rod_thread": shank.thread.name(), "rod_hole_mm": round(shank.hole), "rod_depth_mm": round(shank.depth), "rod_height_mm": round(shank.rod)});
            hardware.push(plan.ball.hardware(1));
            if cup.retainer == Retainer::Screwed {
                hardware.push("2 × M2 × 6 screw for the ring, cutting its thread in the cup".into());
            }
            hardware.push(format!("a threaded {} rod, or an RC turnbuckle, {} mm into the shank", shank.thread.name(), mm(shank.depth)));
            out["hardware"] = json!(hardware);
            out["print"] = print_notes(&cup, pr);
            run.finish(&mut out)?;
            if joints {
                out["motion_note"] = json!("the rod end turns every way on a ball joint about its ball: drag it, or drive the joint");
            }
            return Ok(out);
        }
        _ => {}
    }
    // A link.
    let (cup, shank) = (plan.cup.unwrap(), plan.shank.unwrap());
    let mut run = ctx.start(host, &link_stems(&plan, true))?;
    let built = build_link(&mut run, ctx, &plan, true, show)?;
    if joints {
        join_link(&mut run, &built, true);
    }
    describe_cup(&mut out, &plan, &cup, ctx);
    out["length_mm"] = json!(round(plan.length));
    hardware.push(plan.ball.hardware(2));
    if cup.retainer == Retainer::Screwed {
        hardware.push("4 × M2 × 6 screw for the rings, cutting their thread in the cups".into());
    }
    match plan.rod.as_str() {
        "printed" => {
            out["rod"] = json!({"kind": "printed", "section_mm": [round(shank.width), round(bar_top(&cup, &shank))]});
            notes.push("a printed link has a fixed length: print another to change it".into());
        }
        rod => {
            let (l, more) = rod_length(&shank, plan.length);
            out["rod"] = json!({"kind": rod, "thread": shank.thread.name(), "length_mm": round(l), "into_each_end_mm": round(shank.depth), "longer_by_up_to_mm": round(more)});
            hardware.push(if rod == "turnbuckle" {
                format!("1 × {} turnbuckle, {} mm, left- and right-hand threads: turn it to change the length in place", shank.thread.name(), mm(l))
            } else {
                format!("1 × {} threaded rod cut to {} mm", shank.thread.name(), mm(l))
            });
            notes.push(format!("each end turns out up to {} mm, keeping 1.5 diameters of thread in it", mm(more / 2.0)));
        }
    }
    out["hardware"] = json!(hardware);
    out["print"] = print_notes(&cup, pr);
    run.finish(&mut out)?;
    if joints {
        out["motion_note"] = json!("the link swings every way on its first ball, and its second ball swings in the other cup: drag the link to move it");
    }
    note(&mut out, "notes", &notes);
    Ok(out)
}

/// The cup's numbers, for the reply.
fn describe_cup(out: &mut Value, plan: &Plan, cup: &Cup, ctx: &Ctx) {
    let pr = &ctx.printer;
    let mut c = json!({
        "retainer": if cup.retainer == Retainer::Screwed { "screwed ring" } else { "snap lip" },
        "seat_mm": round(2.0 * cup.seat),
        "seat_fit_mm": round(2.0 * cup.seat - plan.ball.diameter() - pr.hole_comp),
        "opening_mm": round(2.0 * cup.lip),
        "lip_overhang_deg": deg(cup.lip_angle()),
        "ball_centre_mm": round(cup.centre()),
        "misalignment_deg": deg(swing(cup, &plan.ball, ctx)),
    });
    if let Retainer::Snap { fingers } = cup.retainer {
        c["fingers"] = json!(fingers);
        c["interference_mm"] = json!(round(plan.ball.diameter() + pr.hole_comp - 2.0 * cup.lip));
    }
    out["cup"] = c;
}

fn print_notes(cup: &Cup, pr: &crate::settings::Printer) -> Value {
    json!({
        "orientation": "cups opening upward, shanks and rods lying on the bed; studs standing on their flanges",
        "overhang": format!("the lip's underside leans {:.0}° from vertical, within the {:.0}° limit", cup.lip_angle(), pr.overhang),
        "material": pr.material,
        "fit": "the seat and the lip take the printer's hole compensation: print one and try the snap before a set",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bought_rod_is_the_link_less_the_shanks_to_its_holes_bottoms() {
        let ctx = Ctx::defaults();
        let stud = Stud::new(6.0, 0.2, 0.42).unwrap();
        let ball = Ball::Printed(stud);
        let cup = Cup::new(6.0, 0.15, 0.25, Retainer::Snap { fingers: 4 }, floor_for(Size::M3, 6.0, false, &ctx), 0.2);
        let (cup, shank) = shank_for(cup, &ball, Size::M3, &ctx);
        // M3: a 2.82 hole 7 deep, its walls 1.6: the shank 6.02 wide; the rod through the ball's centre.
        assert!((shank.hole - 2.821).abs() < 0.001 && shank.depth == 7.0 && (shank.width - 6.021).abs() < 0.001);
        assert_eq!(shank.rod, cup.centre());
        // The shank rises past the cup, cut back round it to the cup's top as far as the flange
        // reaches below the shank's top; the rod's hole starts a millimetre past that.
        let relief = shank.relief.expect("a shank above its cup");
        assert!(shank.top > cup.height && relief > cup.outer() - 0.5, "{relief}");
        let neck = cup.misalignment(stud.neck, 0.42, 0.2);
        assert!((neck.min(cup.shoulder_swing(&ball.shoulder(), 0.42, 0.2, Some((relief, shank.top)))) - swing(&cup, &ball, &ctx)).abs() < 0.01);
        assert!(shank.end - shank.depth >= relief + 1.0 - 1e-9);
        // 50 ball to ball: 50 − 2 × (the shank's end less the hole) of rod; each end turns out 2.5.
        let (rod, more) = rod_length(&shank, 50.0);
        assert!((rod - (50.0 - 2.0 * (shank.end - shank.depth))).abs() < 1e-9 && (more - 5.0).abs() < 1e-9);
        assert!(swing(&cup, &ball, &ctx) > 15.0);
        // A screwed cup's rod runs halfway up its body, which ends at the ball's equator: nothing
        // rises round it.
        let screwed = Cup::new(6.0, 0.15, 0.25, Retainer::Screwed, floor_for(Size::M3, 6.0, true, &ctx), 0.2);
        let (screwed, s) = shank_for(screwed, &ball, Size::M3, &ctx);
        assert!((s.rod - screwed.centre() / 2.0).abs() < 1e-12 && s.top == screwed.centre() && s.relief.is_none());
        assert!(s.rod - s.hole / 2.0 >= ROD_WALL - 1e-9);
    }

    /// A solid the fake recorded: a section revolved about the vertical through `x` (its sketch's
    /// x the part's X, y its Z), or an outline extruded up from `z` for `d`; cut or not.
    enum Solid {
        Revolved(crate::outline::Outline, f64),
        Extruded(crate::outline::Outline, f64, f64),
    }

    impl Solid {
        fn holds(&self, p: V3) -> bool {
            match self {
                Solid::Revolved(o, x) => crate::outline::clearance(o, [x + (p[0] - x).hypot(p[1]), p[2]]) > 0.0,
                Solid::Extruded(o, z, d) => p[2] > *z && p[2] < z + d && crate::outline::clearance(o, [p[0], p[1]]) > 0.0,
            }
        }
    }

    /// The solid that the feature `what` of `part` made, from its sketch: a revolve's section, or
    /// an extrude's profile on a plane across the part.
    fn solid(h: &crate::tests::Fake, part: &str, what: &str, x: f64) -> Option<Solid> {
        let sketch = |s: &str| h.timeline.iter().find(|f| f.kind == "sketch" && f.name == format!("{part} {what} {s}"));
        if let Some(f) = sketch("section") {
            return Some(Solid::Revolved(omicore::fake::sketch_pieces(&f.args), x));
        }
        let f = sketch("profile")?;
        let z = f.args["plane"]["distance"].as_str().map_or(0.0, |d| d.parse().unwrap());
        let d = crate::tests::feature(h, &format!("{part} {what}")).args["distance"].as_f64().unwrap();
        Some(Solid::Extruded(omicore::fake::sketch_pieces(&f.args), z, d))
    }

    /// How far the printed stud in the cup at `part`'s origin (its cup `tag`) tilts, every way,
    /// before anything of it but its ball comes into the part (its cup's boss and its shank or rod,
    /// less its seat and what is cut back round the cup) or into the ring on it, as the fake
    /// recorded them, degrees: every half degree.
    fn tilt_to_contact(h: &crate::tests::Fake, part: &str, tag: &str, ring: Option<&str>) -> f64 {
        let (x, placement) = (0.0, 0);
        let tagged = |what: &str| if tag.is_empty() { what.to_string() } else { format!("{what} {tag}") };
        let mut solid_of: Vec<Solid> = ["shank", "rod"].iter().filter_map(|w| solid(h, part, w, x)).collect();
        solid_of.extend(solid(h, part, &tagged("cup"), x));
        let empty: Vec<Solid> = [tagged("seat"), "relief".to_string()].iter().filter_map(|w| solid(h, part, w, x)).collect();
        let cup_height = match solid(h, part, &tagged("cup"), x) {
            Some(Solid::Revolved(o, _)) => o.iter().flat_map(|p| p.sample(0.1)).map(|p| p[1]).fold(0.0, f64::max),
            _ => unreachable!("a cup's boss"),
        };
        // A screwed cup's ring sits on its top: its body less its hole, in its own frame.
        let ring = ring.map(|r| (solid(h, r, "ring", 0.0).unwrap(), solid(h, r, "hole", 0.0).unwrap()));
        let inside = |p: V3| {
            let q = [p[0] - x, p[1], p[2] - cup_height];
            (solid_of.iter().any(|s| s.holds(p)) && !empty.iter().any(|s| s.holds(p))) || ring.as_ref().is_some_and(|(body, hole)| body.holds(q) && !hole.holds(q))
        };
        // The stud: its revolved section but the ball, placed in the cup.
        let stud = h.comps.iter().find(|c| c.name.starts_with("Ball stud")).unwrap();
        let m = h.placement(stud.placed[placement].0).unwrap();
        let place = crate::model::Place { x: [m[0], m[4], m[8]], y: [m[1], m[5], m[9]], z: [m[2], m[6], m[10]], at: [m[3], m[7], m[11]] };
        let section = omicore::fake::sketch_pieces(&crate::tests::feature(h, &format!("{} ball section", stud.name)).args);
        let (centre, radius) = section.iter().find_map(|p| if let crate::outline::Piece::Arc { c, a, .. } = p { Some((c[1], (a[0] - c[0]).hypot(a[1] - c[1]))) } else { None }).unwrap();
        let mut points = Vec::new();
        for p in crate::tests::along(&section).into_iter().filter(|p| p[0].hypot(p[1] - centre) > radius + 0.05) {
            for k in 0..24 {
                let a = f64::from(k) * PI / 12.0;
                points.push(place.point([p[0] * a.cos(), p[0] * a.sin(), p[1]]));
            }
        }
        let ball = place.point([0.0, 0.0, centre]);
        let mut least = 90.0f64;
        for axis in [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]] {
            let meets = |deg: f64| points.iter().any(|&p| inside(crate::geometry::add(ball, crate::geometry::rotate(crate::geometry::sub(p, ball), axis, deg.to_radians()))));
            let first = (0..=80).map(|k| f64::from(k) / 2.0).find(|d| meets(*d)).unwrap_or(90.0);
            least = least.min(first);
        }
        least
    }

    #[test]
    fn a_stud_swings_in_its_cup_as_far_as_the_reply_says_before_its_flange_meets_the_cup() {
        for (values, part, ring) in [
            (json!({}), "Rod end 6 snap M3", None),
            (json!({"cup": "screwed"}), "Rod end 6 screwed M3", Some("Cup ring 6")),
            (json!({"kind": "link"}), "Link 6 x 50", None),
            (json!({"diameter": 4.8}), "Rod end 4.8 snap M3", None),
        ] {
            let mut h = crate::tests::Fake::default();
            let out = crate::entries::execute(&mut h, "balljoint", &values).unwrap();
            let promised = out["cup"]["misalignment_deg"].as_f64().unwrap();
            let tag = if part.starts_with("Link") { "A" } else { "" };
            let contact = tilt_to_contact(&h, part, tag, ring);
            assert!(promised <= contact + 0.5 && promised >= 10.0, "{values}: the reply says {promised}°, the stud meets the cup at {contact}°");
        }
    }
}
