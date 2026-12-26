//! The grip the soft jaws share (CamCraftLabs#1294): the stretch of the tool direction the two
//! sides of the part reach over the faces that lie opposite each other. The review of #1366 found
//! that intersecting the full stretches of the two sides reports a grip the two jaws do not share
//! when each side is tall at a different place, so the placement drew a part that should be
//! refused. A face counts with its whole height only when another face of the other side lies
//! opposite it — it overlaps that face along the jaws and in height; a lug tall at a different
//! place along the jaws has no face opposite it, and does not count.
//! Provenance: our own geometry; the finding is the review of CamCraftLabs#1366.

use crate::brep::Face;
use crate::geom::{V, dot};
use crate::jaws_geo::TOUCH;

/// The stretch of `z` both sides reach over the faces that lie opposite each other: the tallest
/// stretch each side reaches over its opposite faces, crossed. Inverted (`[f64::MAX, f64::MIN]`)
/// when a side has no opposite face at all, and empty when the two stretches do not cross; the
/// placement then refuses the grip as it refuses any grip under the settings.
pub(crate) fn shared_up(one: &[&Face], other: &[&Face], x: V, z: V) -> [f64; 2] {
    let (a, b) = (side_up(one, other, x, z), side_up(other, one, x, z));
    if a[0] > a[1] || b[0] > b[1] {
        return [f64::MAX, f64::MIN];
    }
    [a[0].max(b[0]), a[1].min(b[1])]
}

/// The stretch of `z` the faces of one side reach over the faces that lie opposite: a face counts
/// with its whole height when a face of `against` overlaps it along `x` and in `z` by more than
/// [`TOUCH`], because the shop mills the block to the face it presses on.
fn side_up(faces: &[&Face], against: &[&Face], x: V, z: V) -> [f64; 2] {
    let mut out = [f64::MAX, f64::MIN];
    for f in faces {
        let (fs, fz) = (extent(f, x), extent(f, z));
        let opposite = against.iter().any(|g| {
            let (gs, gz) = (extent(g, x), extent(g, z));
            fs[1].min(gs[1]) - fs[0].max(gs[0]) > TOUCH
                && fz[1].min(gz[1]) - fz[0].max(gz[0]) > TOUCH
        });
        if opposite {
            out = [out[0].min(fz[0]), out[1].max(fz[1])];
        }
    }
    out
}

/// From where to where a face reaches along `a`.
fn extent(f: &Face, a: V) -> [f64; 2] {
    f.vertices
        .iter()
        .map(|v| dot(*v, a))
        .fold([f64::MAX, f64::MIN], |[lo, hi], t| [lo.min(t), hi.max(t)])
}

#[cfg(test)]
mod tests {
    use super::shared_up;
    use crate::brep::Face;

    /// A rectangle of the y = 0 plane: its corners at x0 to x1 along x and z0 to z1 along z.
    fn quad(x0: f64, x1: f64, z0: f64, z1: f64) -> Face {
        let vertices = [[x0, 0.0, z0], [x1, 0.0, z0], [x1, 0.0, z1], [x0, 0.0, z1]];
        Face {
            id: 0,
            kind: "plane".into(),
            area: (x1 - x0) * (z1 - z0),
            normal: [0.0, -1.0, 0.0],
            origin: Some(vertices[0]),
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            vertices: vertices.to_vec(),
        }
    }

    const X: [f64; 3] = [1.0, 0.0, 0.0];
    const Z: [f64; 3] = [0.0, 0.0, 1.0];

    /// A plate 0 to 80 with a lug 0 to 20 on one side and a lug 60 to 80 on the other: the lugs
    /// have no face opposite them, so the two sides share only the plate (the review of #1366).
    #[test]
    fn the_tall_sides_at_different_places_share_only_the_base() {
        let (plate, lug_a) = (quad(0.0, 80.0, 0.0, 2.0), quad(0.0, 20.0, 2.0, 17.0));
        let lug_b = quad(60.0, 80.0, 2.0, 17.0);
        let one = [&plate, &lug_a];
        let other = [&plate, &lug_b];
        let held = shared_up(&one, &other, X, Z);
        assert!(
            held[0].abs() < 1e-9 && (held[1] - 2.0).abs() < 1e-9,
            "{held:?}"
        );
    }

    /// The same lugs at the same place along the jaws: each lug has a face opposite it, and the
    /// two sides share the full height there.
    #[test]
    fn the_tall_sides_at_the_same_place_share_the_tall() {
        let (plate, lug_a) = (quad(0.0, 80.0, 0.0, 2.0), quad(0.0, 20.0, 2.0, 17.0));
        let lug_b = quad(0.0, 20.0, 2.0, 17.0);
        let one = [&plate, &lug_a];
        let other = [&plate, &lug_b];
        let held = shared_up(&one, &other, X, Z);
        assert!(
            held[0].abs() < 1e-9 && (held[1] - 17.0).abs() < 1e-9,
            "{held:?}"
        );
    }

    /// Sides that share no height at all: no face lies opposite, and the stretch is empty.
    #[test]
    fn no_opposite_face_gives_an_empty_stretch() {
        let low = quad(0.0, 80.0, 0.0, 2.0);
        let high = quad(0.0, 80.0, 5.0, 7.0);
        let one = [&low];
        let other = [&high];
        let held = shared_up(&one, &other, X, Z);
        assert!(held[0] > held[1], "{held:?}");
    }

    /// A leaning side counts with its whole face when it lies opposite the other side over the
    /// whole stretch, as the slanted faces of the stored parts do.
    #[test]
    fn a_leaning_side_counts_with_its_whole_face() {
        let tall = quad(0.0, 60.0, 0.0, 30.0);
        let leaning = quad(4.0, 60.0, 0.0, 30.0);
        let one = [&tall];
        let other = [&leaning];
        let held = shared_up(&one, &other, X, Z);
        assert!(
            held[0].abs() < 1e-9 && (held[1] - 30.0).abs() < 1e-9,
            "{held:?}"
        );
    }
}
