//! The part turned square to the voxels of the way of the feed (CamCraftLabs#1424): the pull is up
//! and the side with the most area faces along X. A wall that runs across the grid at an angle needs
//! more voxels than one along it, so the same part said less of the way when it was turned.
//! Provenance: our own geometry.

use crate::mesh::frame;
use machinability::geom::{Mesh, Tri, V, add, cross, dot, len, scale, unit};

/// The turned axes, in the part's own frame.
#[derive(Debug, Clone, Copy)]
pub struct Square([V; 3]);

/// The least angle between two groups of sides, in degrees.
const APART: usize = 1;
const GROUPS: usize = 90 / APART;

impl Square {
    /// The axes for `mesh` with the pull `pull`; None for a pull of no length.
    pub fn of(mesh: &Mesh, pull: V) -> Option<Square> {
        let (x, y, up) = frame(pull).ok()?;
        // The area of the sides by their angle about the pull; opposite and square ones are one group.
        let mut area = [0.0; GROUPS];
        let sides = || {
            mesh.tris.iter().filter_map(|t| {
                let side = add(t.n, scale(up, -dot(t.n, up)));
                (len(side) > 0.99).then(|| {
                    let turn = dot(side, y).atan2(dot(side, x)).to_degrees();
                    let group = (turn.rem_euclid(90.0) / APART as f64).round() as usize;
                    (group % GROUPS, t.area, side)
                })
            })
        };
        for (group, a, _) in sides() {
            area[group] += a;
        }
        let most = (0..GROUPS).max_by(|a, b| area[*a].total_cmp(&area[*b]))?;
        // The largest triangle of the group has the exact angle.
        let u = sides()
            .filter(|(group, _, _)| *group == most)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(x, |(_, _, side)| unit(side));
        Some(Square([u, cross(up, u), up]))
    }

    /// The point or direction `p` of the part, in the turned frame.
    pub fn turn(&self, p: V) -> V {
        self.0.map(|axis| dot(p, axis))
    }

    /// The point `p` of the turned frame, in the part's own.
    pub fn back(&self, p: V) -> V {
        let [u, v, w] = self.0;
        add(add(scale(u, p[0]), scale(v, p[1])), scale(w, p[2]))
    }

    /// `mesh` in the turned frame.
    pub fn mesh(&self, mesh: &Mesh) -> Mesh {
        let tris: Vec<Tri> = mesh
            .tris
            .iter()
            .map(|t| Tri {
                a: self.turn(t.a),
                b: self.turn(t.b),
                c: self.turn(t.c),
                n: self.turn(t.n),
                face: t.face,
                area: t.area,
            })
            .collect();
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in tris.iter().flat_map(|t| [t.a, t.b, t.c]) {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Mesh {
            tris,
            lo,
            hi,
            index: Default::default(),
        }
    }
}
