//! Room for the tool holder beside a high wall (CamCraftLabs#1294): an upright corner or a hole is
//! not deep itself, but the part beside it stands higher than the tool sticks out of its holder.
//! Provenance: our own geometry; the room is measured on the part. The length of a drill and the
//! room that is little are our own choices, not the sizes of any drill or holder, and the text says
//! so. The length of an end mill is the depth limit of the settings.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, Tri, V, add, dot, scale, sub, unit};
use crate::hints::Hint;
use crate::holes;
use crate::plan::{Setup, faces_text};
use crate::rules::Hit;
use crate::settings::Settings;
use crate::sizes::square_to;
use crate::text::{f1, sentences, t, tr};

/// The hint speaks when the part is nearer than this to the middle of the tool, in mm.
const ROOM: f64 = 10.0;
/// A drill sticks out this many times its diameter.
const DRILL: f64 = 10.0;
/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// Nearer to the axis than this share of the radius, the part is in the way of the tool itself, and
/// not only of its holder. A round wall is a little nearer in the mesh than its radius.
const TOOL: f64 = 0.95;
/// These findings say already that the tool must reach far or does not fit.
const DEEP: [&str; 6] = [
    "MACH-DEEP-RADIUS",
    "MACH-DEEP-NARROW",
    "MACH-SLOT-DEPTH",
    "MACH-HOLE-BORE",
    "MACH-SMALL-RADIUS",
    "MACH-UNDERCUT",
];
/// These findings say that the part is bent from sheet: the walls come after the holes.
const BENT: [&str; 2] = ["MACH-SHEET-PART", "MACH-CLOSED-FOLD"];
/// The hints that stand before this one: what can fly or break, and what saves a setup or a tool.
const BEFORE: [&str; 6] = [
    "loose_window",
    "loose_part",
    "hollow",
    "small_setup",
    "find_again",
    "one_tool",
];

/// A corner or a hole with little room for the holder.
struct Place {
    faces: Vec<usize>,
    hole: bool,
    /// The diameter of the tool, how far it sticks out, and how near the part is above that.
    tool: f64,
    out: f64,
    near: f64,
    /// How near the part is on the other side, for a hole that can be drilled from there with
    /// `ROOM` or more; infinite when nothing stands there.
    back: Option<f64>,
}

/// Adds the hint to each setup of `plan` with such a place; it names the tightest one.
pub(crate) fn add_to(
    hints: &mut [Vec<Hint>],
    (brep, mesh): (&Brep, &Mesh),
    plan: &[Setup],
    hits: &[Hit],
    s: &Settings,
) {
    let of = |h: &Hit, rules: &[&str]| rules.contains(&h.finding.rule_id.as_str());
    if hits.iter().any(|h| of(h, &BENT)) {
        return;
    }
    let deep = hits.iter().filter(|h| of(h, &DEEP));
    let deep: Vec<usize> = deep.flat_map(|h| h.faces.iter().copied()).collect();
    let mut groups = cyl::groups(brep);
    groups.retain(|g| {
        let fits = g.is_hole() || g.radius >= s.tool_min_radius - 1e-6;
        fits && g.radius < ROOM && !g.faces.iter().any(|f| deep.contains(f))
    });
    for (p, list) in plan.iter().zip(hints) {
        let own = groups.iter().filter(|g| {
            dot(unit(g.axis), p.direction).abs() > ALIGN
                && g.faces.iter().any(|f| p.faces.contains(f))
        });
        let mut places: Vec<Place> = own
            .filter_map(|g| place(brep, mesh, g, p.direction, s))
            .collect();
        places.sort_by(|a, b| a.near.total_cmp(&b.near));
        let Some(text) = text(&places) else {
            continue;
        };
        let first = |h: &Hint| BEFORE.contains(&h.id.as_str());
        let at = list.iter().rposition(first).map_or(0, |i| i + 1);
        let id = "holder_room".to_string();
        list.insert(at, Hint { id, text });
    }
}

/// The hint for the tightest place, with all others that are like it.
fn text(places: &[Place]) -> Option<String> {
    let first = places.first()?;
    let same = |a: f64, b: f64| (a - b).abs() < 0.05;
    let like = |p: &&Place| {
        let sizes = same(p.tool, first.tool) && same(p.near, first.near);
        let back = match (p.back, first.back) {
            (Some(a), Some(b)) => a == b || same(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        sizes && p.hole == first.hole && back
    };
    let mut faces: Vec<usize> = places
        .iter()
        .filter(like)
        .flat_map(|p| p.faces.clone())
        .collect();
    faces.sort_unstable();
    faces.dedup();
    let id = if first.hole {
        "tool_room.drill"
    } else {
        "tool_room.mill"
    };
    let what = tr!(
        id,
        faces = faces_text(&faces),
        d = f1(first.tool),
        out = f1(first.out),
        wide = f1(2.0 * first.near)
    );
    let fix = match (first.hole, first.back) {
        (true, Some(r)) if r.is_finite() => tr!("tool_room.back", wide = f1(2.0 * r)),
        (true, Some(_)) => t("tool_room.back_free").to_string(),
        (true, None) => t("tool_room.long").to_string(),
        (false, _) => t("tool_room.slim").to_string(),
    };
    let limit = tr!("tool_room.limit", limit = 2.0 * ROOM);
    Some(sentences(&[what, fix, limit]))
}

fn place(brep: &Brep, mesh: &Mesh, g: &CylGroup, d: V, s: &Settings) -> Option<Place> {
    let hole = g.is_hole();
    let tool = 2.0 * g.radius;
    let out = tool * if hole { DRILL } else { s.max_depth_ratio };
    // Deeper than the tool sticks out: that is the depth of the place, and no wall beside it.
    if g.depth > out - 1e-6 {
        return None;
    }
    let near = room(mesh, g, d, out).filter(|r| *r < ROOM - 1e-6)?;
    let through = hole && holes::is_through(brep, g);
    let back = through.then(|| room(mesh, g, scale(d, -1.0), out));
    let back = back.flatten().filter(|r| *r >= ROOM);
    Some(Place {
        faces: g.faces.clone(),
        hole,
        tool,
        out,
        near,
        back,
    })
}

/// The middle of the end of `g` that the tool along `d` reaches last, just inside it.
fn start(g: &CylGroup, d: V) -> V {
    add(g.centre, scale(d, 1e-3 - g.depth / 2.0))
}

/// How near the part is to the axis of the tool, higher than `out` over the end of `g`. None when
/// the tool itself cannot come from there: it needs its own width along its whole way, and not only
/// at its axis.
fn room(mesh: &Mesh, g: &CylGroup, d: V, out: f64) -> Option<f64> {
    let end = start(g, d);
    let free = !mesh.blocked(end, d) && beside(mesh, end, d, 0.0) >= TOOL * g.radius;
    free.then(|| beside(mesh, end, d, out))
}

/// The distance from the line through `o` along `d` to the nearest point of the part that is more
/// than `out` along `d` from `o`; infinite when there is none.
fn beside(mesh: &Mesh, o: V, d: V, out: f64) -> f64 {
    let (u, v) = square_to(d);
    let far = |t: &Tri| {
        let high = |p: V| dot(sub(p, o), d) - out;
        let flat = |p: V| [dot(sub(p, o), u), dot(sub(p, o), v)];
        let all = [t.a, t.b, t.c];
        // The corners of the piece of the triangle that is high enough, in order.
        let mut piece: Vec<[f64; 2]> = Vec::with_capacity(4);
        for (p, q) in [(all[0], all[1]), (all[1], all[2]), (all[2], all[0])] {
            let (a, b) = (high(p), high(q));
            if a > 1e-6 {
                piece.push(flat(p));
            }
            if (a > 1e-6) != (b > 1e-6) {
                piece.push(flat(add(p, scale(sub(q, p), (1e-6 - a) / (b - a)))));
            }
        }
        // The line itself meets no triangle here (`Mesh::blocked`), so an edge is the nearest.
        let ends = piece.iter().zip(piece.iter().cycle().skip(1));
        ends.map(|(a, b)| to_edge(*a, *b))
            .fold(f64::INFINITY, f64::min)
    };
    mesh.tris.iter().map(far).fold(f64::INFINITY, f64::min)
}

/// The distance from the middle to the straight piece from `a` to `b`.
fn to_edge(a: [f64; 2], b: [f64; 2]) -> f64 {
    let e = [b[0] - a[0], b[1] - a[1]];
    let long = e[0] * e[0] + e[1] * e[1];
    let share = if long > 0.0 {
        (-(a[0] * e[0] + a[1] * e[1]) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a[0] + share * e[0]).hypot(a[1] + share * e[1])
}
