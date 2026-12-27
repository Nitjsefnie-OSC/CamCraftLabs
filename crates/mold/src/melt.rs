//! The way of the melt inside the part for MOLD-FLOW (CamCraftLabs#1471): from the gate, over
//! the part's own voxels (`crate::flow`), the melt reaches every place by the shortest way
//! inside the part and never through the air; along each way the flow ratio is added up piece
//! by piece, every step adding its length over the wall at that step, so a thin stretch costs
//! more than a thick one of the same length. The way is a staircase on the voxel grid: its
//! length can be a little long, by about one cell per turn of the way; the tests of
//! tests/melt.rs measure it on bodies whose way is known by hand, and
//! docs/decisions/1471-melt-way.md records what the error costs. This is geometry and no flow
//! simulation: no pressure, no cooling. Provenance: our own geometry; the flow-length-to-wall
//! ratio follows Menges, Michaeli and Mohren (How to Make Injection Molds, 3rd ed., section
//! 5.9) and Rees and Catoen (Selecting Injection Molds, pp. 46-47), in our own words.

use crate::flow::{self, Fill, Grid};
use crate::mesh::Tri;
use machinability::geom::{Mesh, Tri as MTri, V, cross, len, sub, unit};

/// Below this share of the inside voxels reached, the way is not trusted and the straight line
/// from the gate is kept: the same share as the gate and weld hints (CamCraftLabs#571).
pub const MIN_REACH: f64 = 0.9;
/// At most about this many voxels in the box round the part for the way of the melt (our own
/// choice, above the [`crate::voxels::MAX_VOXELS`] of the hints: the fit has the two seconds of
/// CamCraftLabs#1471 to spend). A part whose box at half its wall holds more keeps the straight
/// line, and the check says so.
pub const FIT_VOXELS: f64 = 500_000.0;
/// The gate must lie within this many voxel sizes of an inside voxel.
const GATE_OFF: f64 = 2.0;
/// Two of the last places are this many voxel sizes apart at least (our own choice: far enough
/// that two places are not the same corner of the grid).
const LAST_APART: f64 = 4.0;

/// Why the way of the melt was not taken and the straight line from the gate is kept instead.
#[derive(Debug)]
pub enum NoWay {
    /// The mesh gives no solid inside to walk on: an open or a degenerate mesh.
    NoInside,
    /// The mesh does not close: its faces overlap or leave gaps, so the ray columns cross it an
    /// odd number of times and the inside cannot be trusted (CamCraftLabs#1471).
    Unsolid,
    /// The wall is too thin for the grid the part's size allows: at half the wall the box holds
    /// more than [`FIT_VOXELS`] voxels, and a wall of less than a cell reads twice its wall.
    Coarse,
    /// The gate lies further than [`GATE_OFF`] voxel sizes from any inside voxel.
    GateOff,
    /// Only this share of the inside voxels was reached.
    Reach(f64),
}

/// An opening or a hole of the grid: outside voxels that the air beside the part cannot reach,
/// so the melt parts around them and meets behind them.
#[derive(Debug, Clone)]
pub struct Hole {
    /// The middle of the hole's voxels, mm, in the part's frame.
    pub at: V,
    /// Its size across, mm: the middle extent of its box of voxels (an estimate, our own).
    pub across_mm: f64,
}

/// Where two fronts of the fill meet.
#[derive(Debug, Clone)]
pub struct Meeting {
    /// The middle of the two voxels that met, mm, in the part's frame.
    pub at: V,
    /// The length of the way from the gate to the meeting, mm.
    pub from_gate_mm: f64,
    /// The hole the fronts went around, when one lies upstream of the meeting.
    pub hole: Option<Hole>,
}

/// The way of the melt over one part.
pub struct Way {
    pub fill: Fill,
    /// The voxel of the greatest flow ratio: the place the melt has to work hardest to reach.
    pub worst: usize,
    /// Up to three voxels that fill last, the last first, each [`LAST_APART`] cells from the
    /// ones before it.
    pub last: Vec<usize>,
    /// Where two fronts meet, the longest way first.
    pub meets: Vec<Meeting>,
}

/// The ray-cast mesh of the part's own triangles, for [`Grid::build`].
pub fn mesh_of(tris: &[Tri]) -> Mesh {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let mut out = Vec::with_capacity(tris.len());
    for [a, b, c] in tris {
        for p in [*a, *b, *c] {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let x = cross(sub(*b, *a), sub(*c, *a));
        let area = len(x) / 2.0;
        if area > 1e-12 {
            out.push(MTri {
                a: *a,
                b: *b,
                c: *c,
                n: unit(x),
                face: 0,
                area,
            });
        }
    }
    Mesh {
        tris: out,
        lo,
        hi,
        index: Default::default(),
    }
}

/// The way of the melt from `gate` over the part of `tris`, on a grid of about half the nominal
/// wall. `pull` is the direction the mold opens: the air is seeded from the sides of the grid
/// that are not across the pull, so a hole along the pull reads as a hole.
pub fn way(tris: &[Tri], gate: V, wall: f64, pull: V) -> Result<Way, NoWay> {
    let mesh = mesh_of(tris);
    if mesh.tris.is_empty() {
        return Err(NoWay::NoInside);
    }
    let h = (wall / 2.0).max(0.05);
    let grid = Grid::build(&mesh, Grid::size_within(&mesh, h, FIT_VOXELS));
    if grid.is_empty() {
        return Err(NoWay::NoInside);
    }
    // A closed mesh gives every ray column an even count of crossings; a good share of odd
    // columns means the faces overlap or do not close, and the inside lies (CamCraftLabs#1471).
    if grid.odd > grid.columns / 100 + 16 {
        return Err(NoWay::Unsolid);
    }
    // A wall of less than two cells reads thicker than it is, and the ratio would read too low.
    if grid.h > wall / 2.0 {
        return Err(NoWay::Coarse);
    }
    let (g, d) = grid.nearest(gate).ok_or(NoWay::NoInside)?;
    if d > GATE_OFF * grid.h {
        return Err(NoWay::GateOff);
    }
    let f = flow::fill(grid, &[g], wall);
    let reach = f.reach();
    if reach < MIN_REACH {
        return Err(NoWay::Reach(reach));
    }
    let worst = (0..f.grid.len())
        .filter(|&i| f.reached(i))
        .max_by(|a, b| f.ratio[*a].total_cmp(&f.ratio[*b]))
        .ok_or(NoWay::NoInside)?;
    let last = last_places(&f);
    let holes = holes(&f.grid, pull);
    let meets = meetings(&f, &holes);
    Ok(Way {
        fill: f,
        worst,
        last,
        meets,
    })
}

/// The voxels that fill last, the last first, at most three, each [`LAST_APART`] cells from the
/// ones before it (our own choice: the last places of one corner are one place).
fn last_places(f: &Fill) -> Vec<usize> {
    let mut by_time: Vec<usize> = (0..f.grid.len()).filter(|&i| f.reached(i)).collect();
    by_time.sort_by(|a, b| f.time[*b].total_cmp(&f.time[*a]));
    let apart = LAST_APART * f.grid.h;
    let mut out: Vec<usize> = Vec::new();
    for &i in &by_time {
        if out.len() == 3 {
            break;
        }
        let c = f.grid.centre(i);
        if out.iter().all(|&j| len(sub(f.grid.centre(j), c)) >= apart) {
            out.push(i);
        }
    }
    out
}

/// The neighbour ids of `id` over every voxel of the grid (inside or not), on the 26 offsets.
fn neighbours_all(grid: &Grid, id: usize) -> Vec<usize> {
    let c = grid.coords(id);
    let mut out = Vec::new();
    for x in -1..=1i64 {
        for y in -1..=1i64 {
            for z in -1..=1i64 {
                if x == 0 && y == 0 && z == 0 {
                    continue;
                }
                let mut m = [0usize; 3];
                let mut on = true;
                for k in 0..3 {
                    let v = c[k] as i64 + [x, y, z][k];
                    if v < 0 || v >= grid.n[k] as i64 {
                        on = false;
                        break;
                    }
                    m[k] = v as usize;
                }
                if on {
                    out.push((m[0] * grid.n[1] + m[1]) * grid.n[2] + m[2]);
                }
            }
        }
    }
    out
}

/// True when the face of the grid along axis `k` at its low or high end faces across the pull:
/// the air is not seeded from there, so a hole along the pull is not air.
fn across_pull(k: usize, pull: V) -> bool {
    pull[k].abs() > 0.7
}

/// The openings and holes of the grid: the outside voxels the air beside the part cannot reach
/// from the sides that are not across the pull. A through hole along the pull, a blind pocket
/// and the space a core leaves all read as holes; the air over an open top does not, when the
/// pull is along Z.
fn holes(grid: &Grid, pull: V) -> Vec<Hole> {
    let n = grid.len();
    let mut air = vec![false; n];
    // A flood over the outside voxels from the seeded ones (an explicit stack: the grid can be
    // large and the recursion of a DFS would risk the stack).
    let mut stack: Vec<usize> = Vec::new();
    for (id, &inside) in grid.inside.iter().enumerate() {
        if inside {
            continue;
        }
        let c = grid.coords(id);
        let edge = (0..3).any(|k| {
            let at_end = c[k] == 0 || c[k] + 1 == grid.n[k];
            at_end && !across_pull(k, pull)
        });
        if edge {
            air[id] = true;
            stack.push(id);
        }
    }
    while let Some(id) = stack.pop() {
        for j in neighbours_all(grid, id) {
            if !grid.inside[j] && !air[j] {
                air[j] = true;
                stack.push(j);
            }
        }
    }
    let mut out = Vec::new();
    let mut seen = vec![false; n];
    for start in 0..n {
        if grid.inside[start] || air[start] || seen[start] {
            continue;
        }
        let mut group = vec![start];
        seen[start] = true;
        let mut stack = vec![start];
        while let Some(id) = stack.pop() {
            for j in neighbours_all(grid, id) {
                if !grid.inside[j] && !air[j] && !seen[j] {
                    seen[j] = true;
                    group.push(j);
                    stack.push(j);
                }
            }
        }
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        let mut mid = [0.0; 3];
        for &id in &group {
            let c = grid.centre(id);
            for k in 0..3 {
                lo[k] = lo[k].min(c[k]);
                hi[k] = hi[k].max(c[k]);
                mid[k] += c[k] / group.len() as f64;
            }
        }
        let mut extent = [0.0; 3];
        for k in 0..3 {
            extent[k] = hi[k] - lo[k] + grid.h;
        }
        extent.sort_by(f64::total_cmp);
        out.push(Hole {
            at: mid,
            across_mm: extent[1],
        });
    }
    out
}

/// Where the fronts of the fill meet, each group of meetings one meeting, the longest way first;
/// a meeting names the hole it went around when a hole lies upstream of it.
fn meetings(f: &Fill, holes: &[Hole]) -> Vec<Meeting> {
    let meets = f.meetings();
    let mut out: Vec<Meeting> = Vec::new();
    for line in flow::lines(f, &meets) {
        let Some(worst) = line.iter().min_by(|a, b| a.angle.total_cmp(&b.angle)) else {
            continue;
        };
        let at = flow::mid(f, worst);
        let from_gate_mm = f.length[worst.a].max(f.length[worst.b]);
        let hole = holes
            .iter()
            .find(|h| {
                let d = len(sub(h.at, at));
                d <= 8.0 * f.grid.h + h.across_mm && len(sub(h.at, gate_of(f))) < from_gate_mm
            })
            .cloned();
        out.push(Meeting {
            at,
            from_gate_mm,
            hole,
        });
    }
    out.sort_by(|a, b| b.from_gate_mm.total_cmp(&a.from_gate_mm));
    out.truncate(3);
    out
}

/// The gate voxel of the fill: the only voxel with no parent that was reached.
fn gate_of(f: &Fill) -> V {
    (0..f.grid.len())
        .find(|&i| f.reached(i) && f.parent[i] == usize::MAX)
        .map_or([0.0; 3], |i| f.grid.centre(i))
}
