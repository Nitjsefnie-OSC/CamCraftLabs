//! The soft jaws on a part with gaps in its two sides (CamCraftLabs#1294): a slot or a notch in the
//! middle leaves the jaws in the middle of the part, and the jaws hold a gear by the tips of its
//! teeth.

#[path = "common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::{cross, sub, unit};
use machinability::jaws::{self, JawType, Jaws, Refusal, Sizes};
use machinability::plan::{Hold, Setup};
use shapes::{P, Shape, Z, down, up, walls};

/// The thickness of the plate.
const THICK: f64 = 12.0;

/// A piece of the plate along x: from, to, how far a notch goes into the front, and its height.
type Piece = [f64; 4];

/// A plate 160 long, 60 wide at one end and 50 at the other. Its front and its back are one face
/// each, also with a slot or a notch in them.
fn plate(pieces: &[Piece]) -> Brep {
    let half = |x: f64| 30.0 - 5.0 * x / 160.0;
    let row = |[a, b, notch, _]: Piece| {
        let front = |x: f64| [x, notch - half(x)];
        [front(a), front(b), [b, half(b)], [a, half(a)]]
    };
    let quad = |a: P, b: P, z: f64| vec![at(a, 0.0), at(b, 0.0), at(b, z), at(a, z)];
    let mut s = Shape::default();
    let bottom = pieces.iter().map(|p| down(&row(*p), 0.0));
    s.plane([0.0, 0.0, -1.0], bottom.collect());
    let (mut front, mut back) = (Vec::new(), Vec::new());
    for p in pieces {
        let r = row(*p);
        s.plane(Z, vec![up(&r, p[3])]);
        back.push(quad(r[2], r[3], p[3]));
        if p[2] > 0.0 {
            s.plane(unit([5.0, -160.0, 0.0]), vec![quad(r[0], r[1], p[3])]);
        } else {
            front.push(quad(r[0], r[1], p[3]));
        }
    }
    s.plane(unit([5.0, -160.0, 0.0]), front);
    s.plane(unit([5.0, 160.0, 0.0]), back);
    let (first, last) = (row(pieces[0]), row(pieces[pieces.len() - 1]));
    s.plane([-1.0, 0.0, 0.0], vec![quad(first[3], first[0], THICK)]);
    s.plane([1.0, 0.0, 0.0], vec![quad(last[1], last[2], THICK)]);
    // The two walls of the slot or the notch, which is the middle piece.
    if let [a, m, b] = pieces {
        let (a, r, b) = (row(*a), row(*m), row(*b));
        let (left, right) = if m[2] > 0.0 {
            (quad(a[1], r[0], THICK), quad(r[1], b[0], THICK))
        } else {
            let lift = |q: Vec<[f64; 3]>| -> Vec<[f64; 3]> {
                let up = |v: [f64; 3]| [v[0], v[1], v[2].max(m[3])];
                q.into_iter().map(up).collect()
            };
            (lift(quad(a[1], a[2], THICK)), lift(quad(b[3], b[0], THICK)))
        };
        s.plane([1.0, 0.0, 0.0], vec![left]);
        s.plane([-1.0, 0.0, 0.0], vec![right]);
    }
    s.done()
}

fn at(p: P, z: f64) -> [f64; 3] {
    [p[0], p[1], z]
}

/// A gear with straight flanks: `teeth` teeth of the module `m`, 15 thick.
fn gear(teeth: usize, m: f64) -> Brep {
    let pitch = std::f64::consts::TAU / teeth as f64;
    let r = m * teeth as f64 / 2.0;
    let mut outline: Vec<P> = Vec::new();
    for k in 0..teeth {
        // Half the width of a tooth at its foot and at its tip.
        for (radius, wide) in [
            (r - 1.25 * m, -1.1),
            (r + m, -0.35),
            (r + m, 0.35),
            (r - 1.25 * m, 1.1),
        ] {
            let (sin, cos) = (k as f64 * pitch + wide * m / r).sin_cos();
            outline.push([radius * cos, radius * sin]);
        }
    }
    let mut s = Shape::default();
    let fan = |i: usize| [[0.0, 0.0], outline[i], outline[(i + 1) % outline.len()]];
    let all = 0..outline.len();
    let bottom = all.clone().map(|i| down(&fan(i), 0.0)).collect();
    s.plane([0.0, 0.0, -1.0], bottom);
    s.plane(Z, all.map(|i| up(&fan(i), 15.0)).collect());
    walls(&mut s, &outline, &outline, 0.0, 15.0);
    s.done()
}

/// The jaws close on the two long sides: the faces of `cut` are cut in this setup.
fn place(b: &Brep, cut: &[f64]) -> Result<Jaws, Refusal> {
    let ends = b.faces.iter().filter(|f| cut.contains(&f.normal[0]));
    let setup = Setup {
        side: "here".into(),
        direction: Z,
        faces: ends.map(|f| f.id).collect(),
        hold: Hold::None,
    };
    let sizes = Sizes::load().expect("the 4 in jaw sizes");
    let s = Settings::default();
    jaws::place(b, (&setup, &[]), JawType::Soft, &s, &sizes)
}

#[test]
fn a_slot_or_a_notch_leaves_the_jaws_in_the_middle() {
    let whole = |a: f64, b: f64| [a, b, 0.0, THICK];
    let plain = vec![whole(0.0, 160.0)];
    let gap =
        |a: f64, b: f64, notch: f64, z: f64| vec![whole(0.0, a), [a, b, notch, z], whole(b, 160.0)];
    for (what, pieces, less) in [
        ("plain", plain, 0.0),
        ("slot", gap(76.0, 84.0, 0.0, 5.0), 8.0),
        ("notch", gap(75.0, 85.0, 6.0, THICK), 10.0),
        ("notch out of the middle", gap(50.0, 60.0, 6.0, THICK), 10.0),
    ] {
        let b = plate(&pieces);
        for f in &b.faces {
            let t = f.triangles[0].map(|i| f.vertices[i]);
            let n = unit(cross(sub(t[1], t[0]), sub(t[2], t[0])));
            let same = n.iter().zip(f.normal).all(|(a, b)| (a - b).abs() < 1e-6);
            assert!(same, "{what}: face {} looks to {n:?}", f.id);
        }
        let j = place(&b, &[-1.0, 1.0]).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let middle = j.middle()[0];
        assert!((middle - 80.0).abs() < 2.0, "{what}: at {middle}");
        assert!((j.grip_height - THICK).abs() < 1e-3, "{what}: {j:?}");
        // As wide as the jaws, without the gap.
        let long = j.grip_length;
        assert!((long - (101.6 - less)).abs() < 0.1, "{what}: {long}");
        assert!(jaws::overlap(&b, &j).is_none(), "{what}: the jaws clear it");
    }
}

#[test]
fn a_gear_is_held_by_the_tips_of_its_teeth() {
    for m in [1.5, 2.0, 3.0] {
        for teeth in [12, 20, 24] {
            let what = format!("{teeth} teeth of module {m}");
            let b = gear(teeth, m);
            let j = place(&b, &[]).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert!((j.grip_height - 15.0).abs() < 1e-3, "{what}: {j:?}");
            assert!(jaws::overlap(&b, &j).is_none(), "{what}: the jaws clear it");
        }
    }
}
