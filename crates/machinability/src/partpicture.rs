//! The picture of a part for the saved report of both plugins (CamCraftLabs#1415): the whole part
//! from the usual corner, grey, with the faces of the first step in blue, or from where they can be
//! seen. It says that the step is blue only when it is. No dots and no numbers.
//! Provenance: our own drawing on render.rs.

use crate::brep::Brep;
use crate::geom::{Mesh, Tri, add, dot, len, scale, sub};
use crate::render::{Camera, H, Scene, View, W, picture};
use std::collections::BTreeMap;

/// The part, and the faces of the step: far apart in lightness, so they differ on grey paper too.
const PART: (u8, u8, u8) = (178, 184, 194);
const STEP: (u8, u8, u8) = (48, 84, 140);
/// The most triangles of a picture (our own limit): one is about 110 bytes of the page, and a
/// page of more than about 1 MB is slow on a phone.
const MOST: usize = 10_000;

/// The triangles, cut in halves until no side is longer than `most`: the picture sorts whole
/// triangles by depth, and a long one would let a pocket behind it show through.
pub(crate) fn cut(tris: impl Iterator<Item = Tri>, most: f64) -> Vec<Tri> {
    let mut open: Vec<Tri> = tris.collect();
    let mut done = Vec::new();
    while let Some(t) = open.pop() {
        let (ab, bc, ca) = (len(sub(t.a, t.b)), len(sub(t.b, t.c)), len(sub(t.c, t.a)));
        let (a, b, c) = if ab >= bc && ab >= ca {
            (t.a, t.b, t.c)
        } else if bc >= ca {
            (t.b, t.c, t.a)
        } else {
            (t.c, t.a, t.b)
        };
        if ab.max(bc).max(ca) <= most {
            done.push(t);
            continue;
        }
        let m = scale(add(a, b), 0.5);
        open.push(Tri { a, b: m, c, ..t });
        open.push(Tri { a: m, b, c, ..t });
    }
    done
}

/// The pixels of blue that make a picture good, and those without which none is said to be there
/// (our own limits; a picture has 640 x 440).
const GOOD: usize = 40;
const LEAST: usize = 4;

/// The lines under a picture: of the part alone, with the step in blue, and with the step in blue
/// as seen from below.
pub struct Captions<'a> {
    pub part: &'a str,
    pub step: &'a str,
    pub below: &'a str,
}

/// The triangles of the part that look at the viewer, cut for the picture; none when they are so
/// many that the page would be too large.
fn seen(mesh: &Mesh, size: f64, view: View) -> Option<Mesh> {
    let (eye, _) = view.axes();
    // The back of a closed part is never seen.
    let front = mesh.tris.iter().filter(|t| dot(t.n, eye) > 0.0);
    let front: Vec<Tri> = front.copied().collect();
    if front.is_empty() || front.len() > MOST {
        return None;
    }
    let tris = cut(front.into_iter(), size / 8.0);
    (tris.len() <= MOST).then(|| Mesh {
        tris,
        ..Mesh::default()
    })
}

/// The part with `faces` in blue as SVG, and the line of `captions` that is true for it: from the
/// usual corner, else from the other corner or from below when that shows the faces better. When
/// no view shows them, the part alone. None for a part with very many triangles.
pub fn svg<'a>(brep: &Brep, faces: &[usize], captions: &Captions<'a>) -> Option<(String, &'a str)> {
    let whole = Mesh::from_brep(brep);
    let (lo, hi) = brep.bbox();
    let size = (0..3).map(|k| hi[k] - lo[k]).fold(1.0, f64::max);
    let mut mesh = seen(&whole, size, View::Iso)?;
    let (mut view, mut most) = (View::Iso, blue(&mesh, faces, View::Iso));
    for other in [View::IsoBack, View::Bottom] {
        if most >= GOOD || faces.is_empty() {
            break;
        }
        if let Some(m) = seen(&whole, size, other) {
            let n = blue(&m, faces, other);
            if n >= LEAST && n > most {
                (view, most, mesh) = (other, n, m);
            }
        }
    }
    let shown = most >= LEAST;
    let caption = match view {
        _ if !shown => captions.part,
        View::Bottom => captions.below,
        _ => captions.step,
    };
    let colour = |id: usize| match shown && faces.contains(&id) {
        true => STEP,
        false => PART,
    };
    let colours: BTreeMap<_, _> = brep.faces.iter().map(|f| (f.id, colour(f.id))).collect();
    let scene = Scene {
        mesh: &mesh,
        colours,
        dots: Vec::new(),
        lines: Vec::new(),
        label: caption.to_string(),
    };
    Some((picture(&scene, view), caption))
}

/// The pixels of the picture of `mesh` that show one of `faces`: the nearest triangle counts.
fn blue(mesh: &Mesh, faces: &[usize], view: View) -> usize {
    let cam = Camera::new(view, mesh);
    let (wide, high) = (W as usize, H as usize);
    // The depth of the nearest triangle, and whether it is one of the faces.
    let mut near = vec![(f64::MIN, false); wide * high];
    for t in &mesh.tris {
        let [a, b, c] = [t.a, t.b, t.c].map(|p| cam.project(p));
        let deep = [t.a, t.b, t.c].map(|p| dot(p, cam.w));
        let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
        if area.abs() < 1e-9 {
            continue;
        }
        let mine = faces.contains(&t.face);
        let span = |p: [f64; 3], most: usize| {
            let lo = p.into_iter().fold(f64::MAX, f64::min).max(0.0) as usize;
            let hi = p.into_iter().fold(0.0, f64::max).ceil() as usize;
            lo..hi.min(most)
        };
        for y in span([a.1, b.1, c.1], high) {
            for x in span([a.0, b.0, c.0], wide) {
                let (px, py) = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
                let v = (px * (c.1 - a.1) - (c.0 - a.0) * py) / area;
                let u = ((b.0 - a.0) * py - px * (b.1 - a.1)) / area;
                if v < 0.0 || u < 0.0 || u + v > 1.0 {
                    continue;
                }
                let depth = deep[0] * (1.0 - u - v) + deep[1] * v + deep[2] * u;
                if let Some(p) = near.get_mut(y * wide + x).filter(|p| depth > p.0) {
                    *p = (depth, mine);
                }
            }
        }
    }
    near.iter().filter(|p| p.1).count()
}
