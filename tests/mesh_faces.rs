//! `mesh::plane` (ADR-0001 §2.6, M2) and `mesh::analytic` (M3a, M3b)
//! against OCCT, the golden reference: every planar face's Rust mesh area
//! equals the kernel's `--topology` face area (`BRepGProp` on the exact
//! face) within 1e-6 relative, and every cylinder's, cone's, sphere's and
//! torus' within the deflection's bound.
//!
//! **Cylinders and cones.** Their mesh is inscribed, its triangles' normals
//! within a of the surface's, so it projects onto the surface with a
//! Jacobian of at least cos a: its area is the exact face's within
//! `A·(1 − cos a)`, plus `d·L` for the strip between the chords of its
//! curved edges (length L) and their curves, plus the vertex gaps below.
//!
//! **Spheres and tori.** Their triangles lie within the chord bound B of
//! the surface (ADR §2.6), on either side of it on a torus' inner half. A
//! flat element at distance δ from the surface, its normal within θ of the
//! surface's, covers `(1 + δ·κ₁)·(1 + δ·κ₂)/cos θ` of area per unit of the
//! surface's, κ₁ and κ₂ its principal curvatures; with |δ| ≤ B, θ ≤ a and
//! κ the largest |κ_i|, that lies in `[(1 − κ·B)², (1 + κ·B)²/cos a]`. So
//! the mesh area is the exact face's within `A·((1 + κ·B)²/cos a − 1)`, plus
//! `d·L` and the vertex gaps. That holds while κ·B < 1, where the mesh
//! projects onto the surface one to one. θ ≤ a is assumed, not checked: the
//! mesher compares a triangle's normal with the surface's at its vertices
//! only, and inside it the surface's turns by up to κ times the triangle's
//! size more, which the slack doesn't cover.
//!
//! **Every compared face can fail.** A face counts as within its bound only
//! if its whole slack, relative part and bound together, is under half its
//! area, so a mesh of no area, of half the area or of twice it fails. Its
//! mesh at the file's d, the one users get, is always checked: where its
//! slack there is finite, it must be within it, or the face fails. A face
//! whose slack there is half its area or more (a small radius, or a narrow
//! face along curved edges) is then meshed again, at the largest d/2ⁿ that
//! its radius, area and edges predict brings the slack under 0.4 of it;
//! on a sphere or torus, where Rust meshes only above the uncertainty,
//! else at the largest d above it so predicted, or, where even the
//! smallest is predicted past 0.4 but under a half, under halfway from
//! there to a half. It must fit there too. One for which
//! no d tried is predicted to decide, or whose finer mesh routes or still
//! misses the half, is listed by name with its reason, never passed. The
//! area a slack is taken against is always OCCT's, never the mesh's own:
//! in an unjoined part, that of each unused OCCT face of the face's kind
//! its mesh at the file's d is within the slack of, the nearest first.
//!
//! **The exact boundary.** The mesh is bounded by chords of the edge
//! polylines, OCCT's area by the exact curves. So the mesh area is compared
//! after adding, chord by chord, the exact area between each chord and its
//! curve: a circle's segment `r²/2·(φ − sin φ)` and an ellipse's
//! `A·B/2·(Δt − sin Δt)`, positive when the face lies on the curve's
//! centre side of the chord. A line adds nothing, so a face bounded by
//! lines alone compares its mesh area as is. What can't be exact is bounded,
//! and such a face passes within 1e-6 relative plus its bound:
//! - a B-spline chord lies within d of its curve, so it adds at most
//!   `d·|chord|` either way;
//! - a vertex g off one of its lines or conics (a file may write them apart,
//!   within its uncertainty; Rust's face follows the vertex, OCCT's the
//!   curve) moves every edge it ends, by at most `g·(L + 2g)` each. A vertex
//!   off beyond the uncertainty leaves the face undefined: it is counted,
//!   not compared, and Rust should route it (#207).
//!
//! **The context** is [`Context::of`]'s: the declared uncertainty, floored at
//! 1e-7 mm (#210). Faces meshed or routed under a floored context are
//! counted as `uncertainty:floored`.
//!
//! **The face join** (G7's, `graph_colors`): the kernel reports a part's
//! faces in transfer order, with no STEP ids until M5, and
//! [`stepv::graph::Colors::parts`] lists a product's faces in that order. A
//! product's kernel parts are those of every leaf it is, one per prototype.
//! A part's faces are joined by position, and the join is checked, never
//! assumed: the counts agree, each pair is planar on both sides or on
//! neither, and every kernel mesh vertex of a face lies in the graph's
//! conservative box of its partner (G4). Where it fails (XCAF splits or
//! healing reorders), each Rust area must fit an unused OCCT face's of its
//! kind,
//! the tightest bounds first. A file the kernel or the graph can't read, a
//! face whose area fits no OCCT face, or a planar Rust normal not parallel
//! to OCCT's fails the gate. Faces Rust routes are counted by reason.
//!
//! `STEPV_CORPUS` (paths, `:`-separated, files or directories) adds the
//! local corpus. The perforated plate (ABC `00000046`, named by
//! `STEPV_PLATE`) is meshed apart, Rust only, with its time and peak RSS
//! reported. `STEPV_TIMING` names a file whose planar, cylinder and cone
//! faces are all meshed in Rust, timed, with the share meshed.
//! `STEPV_SHOW_ROUTE` names a route reason whose faces are listed.

mod corpus;
mod stepgen;

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use corpus::{apply, corpus_files, edges_of, invert, kernel_summary};
use stepgen::{F, part_file};
use stepv::Deflection;
use stepv::graph::{self, Bound, Graph, Node, Value};
use stepv::mesh::{Context, FaceMesh, Polylines, Tolerance, analytic, plane};
use stepv::topology::{self, Surface};

#[derive(Default, Debug)]
struct Tally {
    products: usize,
    /// Multi-file products, whose geometry is in other files.
    external: usize,
    /// Planar faces compared exactly, and within a bound (B-spline chords,
    /// vertices off their curves).
    exact: usize,
    bounded: usize,
    /// Parts whose join failed, and the faces they matched by value.
    unjoined: usize,
    by_value: usize,
    /// The largest relative area difference over the compared faces.
    worst: f64,
    /// Faces whose OCCT normal is opposite to Rust's (shell orientation).
    opposite: usize,
    routed: BTreeMap<String, usize>,
    /// Faces meshed or routed under a floored context (#210).
    floored: usize,
    /// The graph's faces in the compared parts (kept in the planar tally).
    faces: usize,
    /// Meshed faces with a vertex off its curve beyond the uncertainty, not
    /// compared (#207).
    inconsistent: usize,
    failing: Vec<String>,
    not_compared: Vec<String>,
    /// Faces whose slack at the file's d is at least half their area, those
    /// of them with no finite slack there (κ·B ≥ 1), and those compared at a
    /// finer d.
    coarse: usize,
    unbounded: usize,
    refined: usize,
    /// Faces whose slack stays at least half their area at every d tried,
    /// or whose finer mesh routes: listed, not compared.
    undecided: Vec<String>,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// What the golden compares: faces on planes, on cylinders or cones, and
/// on spheres or tori.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Plane = 0,
    Analytic = 1,
    Doubly = 2,
}

const KINDS: [Kind; 3] = [Kind::Plane, Kind::Analytic, Kind::Doubly];

/// `face`'s [`Kind`], if it is an `ADVANCED_FACE` of one.
fn kind(g: &Graph, face: Node) -> Option<Kind> {
    if !g.is_a(face, "ADVANCED_FACE") {
        return None;
    }
    let s = g.args(face).ok().and_then(|a| at(a.get(2)))?;
    if g.is_a(s, "PLANE") {
        Some(Kind::Plane)
    } else if g.is_a(s, "CYLINDRICAL_SURFACE") || g.is_a(s, "CONICAL_SURFACE") {
        Some(Kind::Analytic)
    } else if [
        "SPHERICAL_SURFACE",
        "TOROIDAL_SURFACE",
        "DEGENERATE_TOROIDAL_SURFACE",
    ]
    .iter()
    .any(|t| g.is_a(s, t))
    {
        Some(Kind::Doubly)
    } else {
        None
    }
}

/// A sphere's or torus' `κ·B`: its largest curvature κ (1/r; 1/min(m, r − m))
/// times its chord bound B at `d` (ADR §2.6), at `s` mm per unit; `None`
/// for a degenerate torus, which Rust routes.
fn curvature_bound(g: &Graph, face: Node, s: f64, d: f64) -> Option<f64> {
    let surf = g.args(face).ok().and_then(|a| at(a.get(2)))?;
    let a = g.args(surf).ok()?;
    let r = real(a.get(2))? * s;
    let rb = if g.is_a(surf, "SPHERICAL_SURFACE") {
        r
    } else {
        let m = real(a.get(3))? * s;
        m.min(r - m)
    };
    if rb.is_nan() || rb <= 0. {
        return None;
    }
    let b = (rb - (rb * rb - 4. / 3. * (2. * rb * d - d * d)).max(0.).sqrt()).max(d);
    Some(b / rb)
}

/// An OCCT face's [`Kind`].
fn occt_kind(f: &topology::Face) -> Option<Kind> {
    match f.surface {
        Surface::Plane { .. } => Some(Kind::Plane),
        Surface::Cylinder { .. } | Surface::Cone { .. } => Some(Kind::Analytic),
        Surface::Sphere { .. } | Surface::Torus { .. } => Some(Kind::Doubly),
        _ => None,
    }
}

/// The sum of the mesh's triangle areas.
fn area(m: &FaceMesh) -> f64 {
    m.triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| m.point(i as usize));
            norm(cross(sub(b, a), sub(c, a))) / 2.
        })
        .sum()
}

fn refs(v: Option<&Value<'_>>) -> Vec<Node> {
    match v {
        Some(Value::List(l)) => l
            .iter()
            .filter_map(|x| match x {
                Value::Ref(n) => Some(*n),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn at(v: Option<&Value<'_>>) -> Option<Node> {
    match v? {
        Value::Ref(n) => Some(*n),
        _ => None,
    }
}

fn real(v: Option<&Value<'_>>) -> Option<f64> {
    match v? {
        Value::Real(x) => Some(*x),
        Value::Int(i) => Some(*i as f64),
        Value::Typed(_, v) => real(Some(v)),
        _ => None,
    }
}

/// A `CARTESIAN_POINT` or `DIRECTION`'s three coordinates.
fn triple(g: &Graph, n: Node) -> Option<[f64; 3]> {
    let a = g.args(n).ok()?;
    let Some(Value::List(c)) = a.get(1) else {
        return None;
    };
    Some([real(c.first())?, real(c.get(1))?, real(c.get(2))?])
}

/// A circle or an ellipse in mm: `c + a·cos t·x + b·sin t·(z × x)`.
#[derive(Clone, Copy)]
struct Conic {
    c: [f64; 3],
    x: [f64; 3],
    z: [f64; 3],
    a: f64,
    b: f64,
}

/// An edge's conic, at `s` mm per unit; `None` for anything else.
fn conic(g: &Graph, edge: Node, s: f64) -> Option<Conic> {
    let mut c = at(g.args(edge).ok()?.get(3))?;
    while g.is_a(c, "SURFACE_CURVE") || g.is_a(c, "SEAM_CURVE") {
        c = at(g.args(c).ok()?.get(1))?;
    }
    let circle = g.is_a(c, "CIRCLE");
    if !circle && !g.is_a(c, "ELLIPSE") {
        return None;
    }
    let a = g.args(c).ok()?;
    let ax = g.args(at(a.get(1))?).ok()?;
    let o = triple(g, at(ax.get(1))?)?.map(|x| x * s);
    let z = triple(g, at(ax.get(2))?)?;
    let z = z.map(|v| v / norm(z));
    // A circle's x axis is any perpendicular: only angles between points
    // on it are used.
    let r = match at(ax.get(3)).and_then(|r| triple(g, r)) {
        Some(r) => r,
        None if circle => {
            let k = (0..3).min_by(|&i, &j| z[i].abs().total_cmp(&z[j].abs()))?;
            let mut e = [0.; 3];
            e[k] = 1.;
            e
        }
        None => return None,
    };
    let x = sub(r, z.map(|v| v * dot(r, z)));
    let x = x.map(|v| v / norm(x));
    let ra = real(a.get(2))? * s;
    let rb = if circle { ra } else { real(a.get(3))? * s };
    Some(Conic {
        c: o,
        x,
        z,
        a: ra,
        b: rb,
    })
}

/// The distances of `edge`'s two vertices from its line or conic, at `s`
/// mm per unit (0 on B-splines, which M1b checks), less f64's rounding of them (as
/// `mesh::plane` allows it), with the vertices: a file may write them
/// apart, within its uncertainty.
fn vertex_gaps(g: &Graph, edge: Node, s: f64) -> Option<[(Node, f64); 2]> {
    let e = g.args(edge).ok()?;
    let mut c = at(e.get(3))?;
    while g.is_a(c, "SURFACE_CURVE") || g.is_a(c, "SEAM_CURVE") {
        c = at(g.args(c).ok()?.get(1))?;
    }
    let gap = |k: usize| -> Option<(Node, f64)> {
        let v = at(e.get(k))?;
        let q = triple(g, at(g.args(v).ok()?.get(1))?)?.map(|x| x * s);
        let gap = if g.is_a(c, "LINE") {
            let a = g.args(c).ok()?;
            let o = triple(g, at(a.get(1))?)?.map(|x| x * s);
            let dir = triple(g, at(g.args(at(a.get(2))?).ok()?.get(1))?)?;
            let rounding = 8. * f64::EPSILON * (norm(q) + norm(o));
            (norm(cross(sub(q, o), dir)) / norm(dir) - rounding).max(0.)
        } else if let Some(k) = conic(g, edge, s) {
            // In the conic's frame; off an ellipse to first order, |F|/|∇F|
            // with F = (u/a)² + (v/b)² − 1, exact on a circle.
            let w = sub(q, k.c);
            let (u, v, h) = (dot(w, k.x), dot(w, cross(k.z, k.x)), dot(w, k.z));
            let f = (u / k.a).powi(2) + (v / k.b).powi(2) - 1.;
            let grad = (2. * u / (k.a * k.a)).hypot(2. * v / (k.b * k.b));
            let off = if k.a == k.b {
                u.hypot(v) - k.a
            } else {
                f / grad
            };
            let rounding = 8. * f64::EPSILON * (norm(q) + norm(k.c) + k.a.max(k.b));
            (h.hypot(off) - rounding).max(0.)
        } else {
            0.
        };
        Some((v, gap))
    };
    Some([gap(1)?, gap(2)?])
}

/// The edges of `face`'s bounds.
fn face_edges(g: &Graph, face: Node) -> Vec<Node> {
    let Ok(a) = g.args(face) else {
        return Vec::new();
    };
    refs(a.get(1))
        .into_iter()
        .filter_map(|b| at(g.args(b).ok()?.get(1)))
        .flat_map(|lp| g.args(lp).map(|a| refs(a.get(1))).unwrap_or_default())
        .filter_map(|oe| at(g.args(oe).ok()?.get(3)))
        .collect()
}

/// A face's area as compared with OCCT's (module docs).
#[derive(Clone, Copy, Debug)]
struct Measured {
    /// The mesh area, plus on a plane the exact chord-to-curve areas.
    area: f64,
    /// The relative slack: [`rel_at`] at the face's d.
    rel: f64,
    /// How far the exact area can be from `area`: `d·chords` for the chords
    /// of curved edges (B-splines on a plane), and `gaps` for vertices off
    /// their curves.
    bound: f64,
    chords: f64,
    gaps: f64,
    /// The face's outward normal, with its shell's orientation unknown.
    normal: [f64; 3],
    /// The largest distance of a vertex from one of its curves.
    gap: f64,
}

/// `face`'s [`Measured`] area, from its mesh `m` of kind `k`; `None` when a
/// loop can't be read.
fn measure(
    g: &Graph,
    face: Node,
    k: Kind,
    m: &FaceMesh,
    p: &Polylines,
    s: f64,
    tol: Tolerance,
) -> Option<Measured> {
    let d = tol.linear();
    let n = m.normal(0);
    let (mut exact, mut gaps_bound, mut chords) = (0., 0., 0.);
    // How far each vertex is from any of its curves: moving it onto them
    // moves every edge it ends.
    let mut gaps: HashMap<Node, f64> = HashMap::new();
    for b in refs(g.args(face).ok()?.get(1)) {
        for oe in refs(g.args(at(g.args(b).ok()?.get(1))?).ok()?.get(1)) {
            let edge = at(g.args(oe).ok()?.get(3))?;
            for (v, gap) in vertex_gaps(g, edge, s)? {
                let e = gaps.entry(v).or_default();
                *e = e.max(gap);
            }
        }
    }
    for b in refs(g.args(face).ok()?.get(1)) {
        let a = g.args(b).ok()?;
        let sign = match a.get(2)? {
            Value::Enum("T") => 1.,
            _ => -1.,
        };
        for oe in refs(g.args(at(a.get(1))?).ok()?.get(1)) {
            let edge = at(g.args(oe).ok()?.get(3))?;
            let pts: Vec<[f64; 3]> = p.oriented(g, oe).ok()?.map(|(_, q)| q).collect();
            let length: f64 = pts.windows(2).map(|w| norm(sub(w[1], w[0]))).sum();
            let [(v1, _), (v2, _)] = vertex_gaps(g, edge, s)?;
            let gap = gaps[&v1].max(gaps[&v2]);
            gaps_bound += gap * (length + 2. * gap);
            let curve = conic(g, edge, s);
            let mut basis = at(g.args(edge).ok()?.get(3))?;
            while g.is_a(basis, "SURFACE_CURVE") || g.is_a(basis, "SEAM_CURVE") {
                basis = at(g.args(basis).ok()?.get(1))?;
            }
            for w in pts.windows(2) {
                let (u, v) = (w[0], w[1]);
                match curve {
                    _ if k != Kind::Plane => {
                        if !g.is_a(basis, "LINE") {
                            chords += norm(sub(v, u));
                        }
                    }
                    Some(Conic {
                        c,
                        x,
                        z,
                        a: ra,
                        b: rb,
                    }) => {
                        let y = cross(z, x);
                        let t = |q: [f64; 3]| {
                            let r = sub(q, c);
                            (dot(r, y) / rb).atan2(dot(r, x) / ra)
                        };
                        let dt = (t(v) - t(u)).rem_euclid(std::f64::consts::TAU);
                        let dt = dt.min(std::f64::consts::TAU - dt);
                        let seg = ra * rb / 2. * (dt - dt.sin());
                        let left = dot(cross(sub(v, u), sub(c, u)), n) > 0.;
                        exact += sign * if left { seg } else { -seg };
                    }
                    None if g.is_a(basis, "LINE") => {}
                    None => chords += norm(sub(v, u)),
                }
            }
        }
    }
    Some(Measured {
        area: area(m) + exact,
        rel: rel_at(g, face, k, s, tol),
        bound: d * chords + gaps_bound,
        chords,
        gaps: gaps_bound,
        normal: n,
        gap: gaps.values().fold(0., |a, &b| f64::max(a, b)),
    })
}

/// The relative slack of a face of kind `k` at `tol` (module docs): 1e-6,
/// plus 1 − cos a on a cylinder or cone, and `(1 + κ·B)²/cos a − 1` on a
/// sphere or torus while κ·B < 1, infinite past it.
fn rel_at(g: &Graph, face: Node, k: Kind, s: f64, tol: Tolerance) -> f64 {
    let a = tol.angular();
    match k {
        Kind::Plane => 1e-6,
        Kind::Analytic => 1e-6 + (1. - a.cos()),
        Kind::Doubly => match curvature_bound(g, face, s, tol.linear()) {
            Some(kb) if kb < 1. => 1e-6 + (1. + kb).powi(2) / a.cos() - 1.,
            _ => f64::INFINITY,
        },
    }
}

impl Measured {
    /// The whole slack against an area `x`.
    fn slack(&self, x: f64) -> f64 {
        self.rel * x + self.bound
    }

    /// Whether the slack against `x` is under half of it, so that a mesh of
    /// no area, half the area or twice it can't fit.
    fn decides(&self, x: f64) -> bool {
        self.slack(x) < 0.5 * x
    }

    /// Whether OCCT's `occt` area is this one's within the slack, which
    /// must decide.
    fn fits(&self, occt: f64) -> bool {
        self.decides(occt) && (self.area - occt).abs() <= self.slack(occt)
    }

    /// The same measure with the mesh area `area`.
    fn with(&self, area: f64) -> Self {
        Self { area, ..*self }
    }

    /// Counts a match: exact when its bound is under a tenth of the gate's
    /// 1e-6 (rounding in the file's vertices); a cylinder's or cone's is
    /// always within its bound, the worst relative difference recorded; so
    /// is a sphere's or torus'.
    fn tally(&self, occt: f64, all: &mut Tally) {
        assert!(
            [0., occt / 2., 2. * occt]
                .iter()
                .all(|&a| !self.with(a).fits(occt)),
            "a compared face that couldn't fail: area {occt}, slack {}",
            self.slack(occt)
        );
        if self.rel > 1e-6 {
            all.bounded += 1;
            all.worst = all.worst.max((self.area - occt).abs() / occt);
        } else if self.bound > 1e-7 * occt {
            all.bounded += 1;
        } else {
            all.exact += 1;
            all.worst = all.worst.max((self.area - occt).abs() / occt);
        }
    }
}

/// A kernel part's faces' mesh vertices, in its product's coordinates.
fn face_points(part: &stepv::Part, placement: &[f64; 12]) -> Vec<Vec<[f64; 3]>> {
    let back = invert(placement);
    let mut points = vec![Vec::new(); part.faces.len()];
    for (t, &f) in part.mesh.face_ids.iter().enumerate() {
        for &v in &part.mesh.indices[t * 3..t * 3 + 3] {
            let x = &part.mesh.positions[v as usize * 3..v as usize * 3 + 3];
            points[f as usize].push(apply(&back, [x[0], x[1], x[2]].map(f64::from)));
        }
    }
    points
}

/// Whether `face` is an `ADVANCED_FACE` on a `PLANE`.
fn on_plane(g: &Graph, face: Node) -> bool {
    kind(g, face) == Some(Kind::Plane)
}

/// Why the position join of `graph`'s faces to a prototype's fails, if it
/// does (module docs).
fn join_fails(
    g: &Graph,
    b: &graph::Bounds,
    graph: &[Node],
    proto: &topology::Prototype,
    points: &[Vec<[f64; 3]>],
) -> Option<String> {
    if graph.len() != proto.faces.len() {
        return Some(format!("{} faces, OCCT {}", graph.len(), proto.faces.len()));
    }
    for (k, (&f, of)) in graph.iter().zip(&proto.faces).enumerate() {
        if kind(g, f) != occt_kind(of) {
            return Some(format!("face {k} #{}: its kind on one side", g.id(f).0));
        }
        if let Bound::Box(bb) = b.node(f) {
            let size = (0..3).map(|k| bb.max[k] - bb.min[k]).fold(0., f64::max);
            let out = points[k].iter().any(|q| {
                let slack = 1e-6 * (size + corpus::norm(*q)).max(1.);
                (0..3).any(|i| q[i] < bb.min[i] - slack || q[i] > bb.max[i] + slack)
            });
            if out {
                return Some(format!("face {k} #{}: outside its box", g.id(f).0));
            }
        }
    }
    None
}

/// One product's faces, meshed: each graph face on a plane, cylinder or
/// cone with its [`Measured`] area, or routed (counted in `all`).
struct Rust<'a> {
    g: &'a Graph,
    polylines: Polylines,
    ctx: Context,
    tol: Tolerance,
}

impl Rust<'_> {
    /// `f`'s mesh at `tol` from `polylines`, or the reason it routes.
    fn mesh_at(
        &self,
        f: Node,
        k: Kind,
        polylines: &Polylines,
        tol: Tolerance,
    ) -> Result<FaceMesh, String> {
        match k {
            Kind::Plane => plane::mesh(self.g, f, polylines, self.ctx, false),
            Kind::Analytic | Kind::Doubly => {
                analytic::mesh(self.g, f, polylines, self.ctx, tol, false)
            }
        }
        .map_err(|r| r.to_string())
    }

    /// `f`'s [`Measured`] area at the file's d; `None` when it routes, its
    /// boundary can't be read or a vertex is off its curve beyond the
    /// uncertainty, each counted in `all`.
    fn at_files_d(&self, f: Node, k: Kind, here: &str, all: &mut Tally) -> Option<Measured> {
        all.floored += usize::from(self.ctx.floored);
        let mesh = match self.mesh_at(f, k, &self.polylines, self.tol) {
            Ok(m) => m,
            Err(r) => {
                // `STEPV_SHOW_ROUTE` names a reason whose faces are listed.
                if std::env::var("STEPV_SHOW_ROUTE").is_ok_and(|s| s == r) {
                    eprintln!("{here} face #{}: {r}", self.g.id(f).0);
                }
                *all.routed.entry(r).or_default() += 1;
                return None;
            }
        };
        let s = self.ctx.mm_per_unit;
        let Some(m) = measure(self.g, f, k, &mesh, &self.polylines, s, self.tol) else {
            all.failing
                .push(format!("{here} face #{}: boundary unread", self.g.id(f).0));
            return None;
        };
        // A vertex off its curve beyond the uncertainty: the file defines no
        // exact face, and Rust should route it (#207).
        if m.gap > self.ctx.uncertainty {
            all.inconsistent += 1;
            return None;
        }
        all.unbounded += usize::from(!m.rel.is_finite());
        Some(m.with(m.area * WRONG_AT_D.with(Cell::get)))
    }

    /// `m`, `f`'s measure at the file's d, against the reference area `x`,
    /// an OCCT face's (module docs). With a finite slack it must be within
    /// it, or the face fails; where the slack decides, that is the verdict.
    /// Else `f` is meshed again at the largest d/2ⁿ whose slack, predicted
    /// from the face's radius (its κ·B), its curved edges' length and `x`,
    /// is under 0.4 of `x`; on a sphere or torus, where Rust meshes only
    /// above the uncertainty (it routes a d no larger), else at the largest
    /// d above it predicted under 0.4, or, where even the smallest is
    /// predicted past that but under a half, under halfway from there to a
    /// half. That mesh must fit too. `finer` keeps the finer
    /// meshes by d, for the next candidate `x`. No verdict depends on `m`'s
    /// area but through `|m.area − x|`: its slack comes from the file.
    fn against(
        &self,
        f: Node,
        k: Kind,
        m: &Measured,
        x: f64,
        finer: &mut HashMap<u64, Result<Measured, Verdict>>,
    ) -> Verdict {
        let (d, a) = (self.tol.linear(), self.tol.angular());
        let off = |m: &Measured, d: f64| {
            format!(
                "area {} at d = {d}, OCCT {x} (rel {:.2e}, slack {:.2e})",
                m.area,
                (m.area - x).abs() / x,
                m.slack(x)
            )
        };
        if m.rel.is_finite() && (m.area - x).abs() > m.slack(x) {
            return Verdict::Fails(format!("{}, the file's d", off(m, d)));
        }
        if m.decides(x) {
            return Verdict::Fits(*m, false);
        }
        let s = self.ctx.mm_per_unit;
        let predicted =
            |t: Tolerance| rel_at(self.g, f, k, s, t) * x + t.linear() * m.chords + m.gaps;
        let floor = if k == Kind::Doubly {
            self.ctx.uncertainty
        } else {
            0.
        };
        // Past the halvings, on a sphere or torus: the largest d above the
        // floor predicted under 0.4 of `x`, by bisection; where even the
        // smallest d is predicted past that, under halfway from its
        // prediction to a half (just above the uncertainty no torus
        // triangle passes, so the margin keeps d off it too).
        let lowest = Tolerance::from_mm(floor.next_up(), a).map(|t| predicted(t) / x);
        let goal = match lowest {
            Some(p) if floor > 0. && p < 0.5 => Some(f64::max(0.4, (p + 0.5) / 2.)),
            _ => None,
        };
        let last = goal.and_then(|q| {
            let below = |l: f64| Tolerance::from_mm(l, a).filter(|&t| predicted(t) < q * x);
            let (mut lo, mut hi) = (floor.next_up(), d);
            for _ in 0..64 {
                let mid = 0.5 * (lo + hi);
                if below(mid).is_some() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            below(lo)
        });
        let Some(t) = (1..=24)
            .filter_map(|n| Tolerance::from_mm(d / f64::from(1u32 << n), a))
            .take_while(|t| t.linear() > floor)
            .find(|&t| predicted(t) < 0.4 * x)
            .or(last)
        else {
            return Verdict::Undecided(format!(
                "slack {:.3} of OCCT's {x} at d = {d}, its vertex gaps {:.3}, no d down to \
                 {floor} predicted under a half",
                m.slack(x) / x,
                m.gaps / x
            ));
        };
        let fine = finer.entry(t.linear().to_bits()).or_insert_with(|| {
            let polylines = Polylines::build(self.g, face_edges(self.g, f), s, t);
            let mesh = self
                .mesh_at(f, k, &polylines, t)
                .map_err(|r| Verdict::Undecided(format!("routed at d = {}: {r}", t.linear())))?;
            measure(self.g, f, k, &mesh, &polylines, s, t)
                .ok_or_else(|| Verdict::Fails(format!("boundary unread at d = {}", t.linear())))
        });
        match &*fine {
            Err(v) => v.clone(),
            Ok(fm) if !fm.decides(x) => Verdict::Undecided(format!(
                "slack {:.3} of OCCT's {x} at d = {}",
                fm.slack(x) / x,
                t.linear()
            )),
            Ok(fm) if !fm.fits(x) => Verdict::Fails(off(fm, t.linear())),
            Ok(fm) => Verdict::Fits(*fm, true),
        }
    }

    /// Compares `faces` with OCCT's `occt` faces by value, where the join by
    /// position fails: each Rust face must fit an OCCT face's area of its
    /// kind, each OCCT face used once, the tightest bounds matched first so
    /// a loose one can't take another face's partner.
    fn by_value(&self, faces: &[Node], occt: &[&topology::Face], here: &str, all: &mut [Tally; 3]) {
        for k in KINDS {
            self.by_value_of(k, faces, occt, here, &mut all[k as usize]);
        }
    }

    /// [`Self::by_value`] for faces of kind `k`. A face's reference areas
    /// are the unused OCCT faces' its mesh at the file's d is within the
    /// slack of (every one, where that slack isn't finite), the nearest
    /// first, each judged by [`Self::against`]: the first it fits is its
    /// partner. One that fits none fails, a mesh of no area included,
    /// unless against one of them its slack decides at no d tried.
    fn by_value_of(
        &self,
        k: Kind,
        faces: &[Node],
        occt: &[&topology::Face],
        here: &str,
        all: &mut Tally,
    ) {
        let mut left: Vec<f64> = occt
            .iter()
            .filter(|f| occt_kind(f) == Some(k))
            .map(|f| f.area)
            .collect();
        let mut mine: Vec<(Node, Measured)> = faces
            .iter()
            .filter(|&&f| kind(self.g, f) == Some(k))
            .filter_map(|&f| Some((f, self.at_files_d(f, k, here, all)?)))
            .collect();
        mine.sort_by(|a, b| a.1.bound.total_cmp(&b.1.bound));
        for (f, m) in mine {
            let id = self.g.id(f).0;
            let gap = |j: usize| (left[j] - m.area).abs();
            let mut near: Vec<usize> = (0..left.len())
                .filter(|&j| !m.rel.is_finite() || gap(j) <= m.slack(left[j]))
                .collect();
            near.sort_by(|&i, &j| gap(i).total_cmp(&gap(j)));
            let (mut finer, mut undecided) = (HashMap::new(), None);
            let mut partner = None;
            for j in near {
                match self.against(f, k, &m, left[j], &mut finer) {
                    Verdict::Fits(fm, refined) => {
                        partner = Some((j, fm, refined));
                        break;
                    }
                    Verdict::Undecided(why) => {
                        undecided.get_or_insert(format!("against OCCT's {}: {why}", left[j]));
                    }
                    Verdict::Fails(_) => {}
                }
            }
            match (partner, undecided) {
                (Some((j, fm, refined)), _) => {
                    let x = left.swap_remove(j);
                    all.coarse += usize::from(!m.decides(x));
                    all.refined += usize::from(refined);
                    fm.tally(x, all);
                    all.by_value += 1;
                }
                (None, Some(why)) => {
                    all.coarse += 1;
                    all.undecided
                        .push(format!("{here} face #{id}: {why} (unjoined)"));
                }
                (None, None) => all.failing.push(format!(
                    "{here} face #{id}: area {} at the file's d fits no OCCT {k:?} face \
                     (unjoined)",
                    m.area
                )),
            }
        }
    }
}

/// A face's verdict against a reference area.
#[derive(Clone, Debug)]
enum Verdict {
    /// Within its bound, at the file's d or (`true`) at a finer one.
    Fits(Measured, bool),
    Fails(String),
    /// Its slack decides at no d tried, or its finer mesh routes.
    Undecided(String),
}

thread_local! {
    /// Test-only: the factor on every mesh area at the file's d, a wrong
    /// mesh injected (1 in the golden).
    static WRONG_AT_D: Cell<f64> = const { Cell::new(1.) };
    /// Test-only: every part compared by value, as if its join failed.
    static UNJOINED: Cell<bool> = const { Cell::new(false) };
}

fn check(input: &Path, all: &mut [Tally; 3]) -> Result<(), String> {
    let g = Graph::open(input).map_err(|e| format!("graph: {e}"))?;
    let s = graph::structure(&g).map_err(|e| format!("structure: {e}"))?;
    let b = graph::bounds(&g, &s);
    let colors = graph::colors(&g);
    let (scene, topo, summary) = kernel_summary(input)?;
    if scene.parts.len() != topo.parts.len() {
        return Err("mesh and topology parts differ".into());
    }
    let d = summary.linear_abs;
    let tol = Tolerance::from_mm(d, Deflection::PREVIEW.angular_deg.to_radians())
        .ok_or("no deflection")?;
    let multi_file = g.of_type("DOCUMENT_FILE").next().is_some();
    let file = input.file_name().unwrap().to_string_lossy().into_owned();
    // Each product once, with the kernel parts of every leaf it is, one per
    // prototype: instances repeat a prototype, and XCAF can show one graph
    // product as several leaves.
    let mut order: Vec<(usize, usize)> = Vec::new();
    let mut kernel_parts: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut seen = HashSet::new();
    for (leaf, parts) in topology::parts_per_leaf(&topo.tree).iter().enumerate() {
        let path = s.leaf_path(leaf as u64).ok_or("no leaf path")?;
        let p = path.0.last().unwrap().0;
        let mine = kernel_parts.entry(p).or_insert_with(|| {
            order.push((p, leaf));
            Vec::new()
        });
        for &i in parts {
            if seen.insert((p, topo.parts[i].prototype)) {
                mine.push(i);
            }
        }
    }
    for &(p, leaf) in &order {
        let parts = &kernel_parts[&p];
        let mine = colors.parts(&g, &s, p);
        if multi_file && mine.iter().all(|m| m.faces.is_empty()) {
            all[0].external += 1;
            continue;
        }
        all[0].products += 1;
        all[0].faces += mine.iter().map(|m| m.faces.len()).sum::<usize>();
        let me = &s.products[p];
        let edges = edges_of(&g, &me.bodies);
        let ctx = me.bodies.first().map_or_else(
            || Context::new(me.mm_per_unit, 1., None),
            |&r| Context::of(&g, r),
        );
        let rust = Rust {
            g: &g,
            polylines: Polylines::build(&g, edges.iter().copied(), me.mm_per_unit, tol),
            ctx,
            tol,
        };
        let here = format!("{file} leaf {leaf}");
        let proto = |i: usize| &topo.prototypes[topo.parts[i].prototype];
        if mine.len() != parts.len() {
            // XCAF split the product unlike the graph: the leaf by value.
            all[0].unjoined += 1;
            let faces: Vec<Node> = mine
                .iter()
                .flat_map(|m| m.faces.iter().map(|f| f.face))
                .collect();
            let occt: Vec<_> = parts.iter().flat_map(|&i| &proto(i).faces).collect();
            rust.by_value(&faces, &occt, &here, all);
            continue;
        }
        for (&i, m) in parts.iter().zip(&mine) {
            let faces: Vec<Node> = m.faces.iter().map(|f| f.face).collect();
            let points = face_points(&scene.parts[i], &topo.parts[i].transform);
            if UNJOINED.with(Cell::get) || join_fails(&g, &b, &faces, proto(i), &points).is_some() {
                all[0].unjoined += 1;
                let occt: Vec<_> = proto(i).faces.iter().collect();
                rust.by_value(&faces, &occt, &here, all);
                continue;
            }
            for (&f, of) in faces.iter().zip(&proto(i).faces) {
                let Some(k) = occt_kind(of) else {
                    continue;
                };
                let all = &mut all[k as usize];
                let Some(m) = rust.at_files_d(f, k, &here, all) else {
                    continue;
                };
                let id = g.id(f).0;
                all.coarse += usize::from(!m.decides(of.area));
                let m = match rust.against(f, k, &m, of.area, &mut HashMap::new()) {
                    Verdict::Fits(m, refined) => {
                        all.refined += usize::from(refined);
                        m
                    }
                    Verdict::Fails(why) => {
                        all.failing.push(format!("{here} face #{id}: {why}"));
                        continue;
                    }
                    Verdict::Undecided(why) => {
                        all.undecided.push(format!("{here} face #{id}: {why}"));
                        continue;
                    }
                };
                m.tally(of.area, all);
                let Surface::Plane { normal, .. } = of.surface else {
                    continue;
                };
                // OCCT's normal is outward in the shell: Rust's ± it.
                let c = dot(m.normal, normal);
                if c.abs() < 1. - 1e-9 {
                    let n = m.normal;
                    all.failing
                        .push(format!("{here} face #{id}: normal {n:?}, OCCT {normal:?}"));
                } else if c < 0. {
                    all.opposite += 1;
                }
            }
        }
    }
    Ok(())
}

fn run(files: &[PathBuf]) -> [Tally; 3] {
    let mut all = [Tally::default(), Tally::default(), Tally::default()];
    for f in files {
        let stem = f.file_stem().unwrap_or_default();
        // The multi-file assemblies' top files: their parts live in other files.
        if stem == "s1-c5-214" || stem == "s1_pe_214" {
            continue;
        }
        if let Err(e) = check(f, &mut all) {
            all[0].not_compared.push(format!("{}: {e}", f.display()));
        }
    }
    let t = &all[0];
    let within: usize = all.iter().map(|t| t.exact + t.bounded).sum();
    eprintln!(
        "mesh faces: {} files, {} products ({} with external geometry skipped), {} faces; {} \
         matched by value in {} unjoined parts; {} files not compared; {within} faces compared \
         and within their bound, {:.1}% of the faces",
        files.len(),
        t.products,
        t.external,
        t.faces,
        all.iter().map(|t| t.by_value).sum::<usize>(),
        t.unjoined,
        t.not_compared.len(),
        100. * within as f64 / t.faces.max(1) as f64
    );
    for (name, t) in ["planar", "cylinder and cone", "sphere and torus"]
        .iter()
        .zip(&all)
    {
        eprintln!(
            "mesh faces, {name}: {} matched exactly, {} within their bound (worst {:.2e} \
             relative); {} routed {:?}; {} with a vertex off its curve beyond the uncertainty, \
             not compared (#207); {} under a floored uncertainty (uncertainty:floored, #210); \
             {} with a slack of half their area or more at the file's d ({} of them with no \
             finite slack there, κ·B ≥ 1), {} of them compared at a finer d, {} not compared \
             {:?}; {} failing; {} normals opposite to OCCT's",
            t.exact,
            t.bounded,
            t.worst,
            t.routed.values().sum::<usize>(),
            t.routed,
            t.inconsistent,
            t.floored,
            t.coarse,
            t.unbounded,
            t.refined,
            t.undecided.len(),
            t.undecided,
            t.failing.len(),
            t.opposite,
        );
    }
    assert!(
        all[0].not_compared.is_empty(),
        "{} files not compared:\n{}",
        all[0].not_compared.len(),
        all[0].not_compared.join("\n")
    );
    let failing: Vec<&String> = all.iter().flat_map(|t| &t.failing).collect();
    assert!(
        failing.is_empty(),
        "{} failing:\n{}",
        failing.len(),
        failing
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(all[0].exact + all[0].bounded > 0, "no planar face compared");
    all
}

/// A shaft's band: a cylinder of radius 2 from z = 0 to 10, bounded by two
/// circles and no seam edge (ABC's form).
fn shaft() -> PathBuf {
    let mut f = F::new();
    let faces = f.shaft([0.; 3], 2., 10., false);
    let item = f.item(&faces, false);
    part_file("shaft.step", 1e-7, &item, &f.out)
}

/// A sphere's band, radius 2 from z = −1 to 1.5, and a torus' band, radii 5
/// and 1 from v = −π/3 to π/3: each bounded by two circles and no seam edge
/// (ABC's form), a surface model of two faces.
fn belts() -> PathBuf {
    let mut f = F::new();
    let a = f.ax([0.; 3]);
    let sphere = f.add(&format!("SPHERICAL_SURFACE('',#{a},2.)"));
    let ring = |f: &mut F, z: f64, r: f64, up: bool| f.circle_bound([0., 0., z], r, up);
    let lo = ring(&mut f, -1., 3f64.sqrt(), true);
    let hi = ring(&mut f, 1.5, 1.75f64.sqrt(), false);
    let ball = f.face(&[lo, hi], sphere);
    let a = f.ax([20., 0., 0.]);
    let torus = f.add(&format!("TOROIDAL_SURFACE('',#{a},5.,1.)"));
    let (z, r) = (std::f64::consts::FRAC_PI_3.sin(), 5.5);
    let lo = f.circle_bound([20., 0., -z], r, true);
    let hi = f.circle_bound([20., 0., z], r, false);
    let donut = f.face(&[lo, hi], torus);
    let item = f.item(&[ball, donut], false);
    part_file("belts.step", 1e-7, &item, &f.out)
}

/// A 20 × 12 mm plate with 3 × 2 circular holes of radius 1.5: lines
/// counter-clockwise outside, circles walked clockwise inside.
fn perforated_plate() -> PathBuf {
    let mut f = F::new();
    let corners = [[0., 0., 0.], [20., 0., 0.], [20., 12., 0.], [0., 12., 0.]];
    let v: Vec<u32> = corners
        .iter()
        .map(|&c| {
            let p = f.pt(c);
            f.add(&format!("VERTEX_POINT('',#{p})"))
        })
        .collect();
    let mut oes = Vec::new();
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let dir = sub(b, a).map(|x| x / norm(sub(b, a)));
        let p = f.pt(a);
        let dn = f.add(&format!(
            "DIRECTION('',({:?},{:?},{:?}))",
            dir[0], dir[1], dir[2]
        ));
        let vec = f.add(&format!("VECTOR('',#{dn},{:?})", norm(sub(b, a))));
        let l = f.add(&format!("LINE('',#{p},#{vec})"));
        let e = f.add(&format!(
            "EDGE_CURVE('',#{},#{},#{l},.T.)",
            v[k],
            v[(k + 1) % 4]
        ));
        oes.push(f.add(&format!("ORIENTED_EDGE('',*,*,#{e},.T.)")));
    }
    let l: Vec<String> = oes.iter().map(|e| format!("#{e}")).collect();
    let lp = f.add(&format!("EDGE_LOOP('',({}))", l.join(",")));
    let mut bounds = vec![f.add(&format!("FACE_OUTER_BOUND('',#{lp},.T.)"))];
    for i in 0..3 {
        for j in 0..2 {
            let c = [4. + 6. * f64::from(i), 3. + 6. * f64::from(j), 0.];
            bounds.push(f.circle_bound(c, 1.5, false));
        }
    }
    let ax = f.ax([0.; 3]);
    let plane = f.add(&format!("PLANE('',#{ax})"));
    let face = f.face(&bounds, plane);
    let item = f.item(&[face], false);
    part_file("perforated-plate.step", 1e-7, &item, &f.out)
}

/// tests/data's files and the generated ones. `multifile/bracket.step` is
/// left out: its parts' geometry is in the other files, which the kernel
/// reads and the graph doesn't (#92).
fn tests_data() -> Vec<PathBuf> {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let mut files = [
        "assembly.step",
        "no-pcurves.step",
        "multifile/plate.stp",
        "multifile/pin.stp",
    ]
    .map(|f| data.join(f))
    .to_vec();
    files.push(perforated_plate());
    files.push(shaft());
    files.push(belts());
    files
}

/// A 0.5 mm band about the outer equator of a torus of radii 20 and 5
/// (v from −0.05 to 0.05, 78.5 mm²), bounded by two circles, and a shaft
/// 280 mm off that makes the file's d about 0.31 mm: there the strip
/// between the band's chords and its rings, d·L, is more than its area, so
/// the golden meshes it again at d/8.
fn narrow_band() -> PathBuf {
    let mut f = F::new();
    let a = f.ax([0.; 3]);
    let torus = f.add(&format!("TOROIDAL_SURFACE('',#{a},20.,5.)"));
    let (z, r) = (5. * 0.05f64.sin(), 20. + 5. * 0.05f64.cos());
    let lo = f.circle_bound([0., 0., -z], r, true);
    let hi = f.circle_bound([0., 0., z], r, false);
    let mut faces = vec![f.face(&[lo, hi], torus)];
    faces.extend(f.shaft([280., 0., 0.], 2., 10., false));
    let item = f.item(&faces, false);
    part_file("narrow-band.step", 1e-7, &item, &f.out)
}

/// The golden, one run at a time: under `cargo test` its tests share a
/// process, in which the kernel's outputs and the generated files are named
/// by the process and the file alone.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static GOLDEN: Mutex<()> = Mutex::new(());
    GOLDEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The message of the golden's caught `run`, which must have failed.
fn failure(r: std::thread::Result<[Tally; 3]>) -> String {
    let e = r.expect_err("the golden passed");
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .unwrap_or_default()
}

#[test]
fn tests_data_faces_match_occts_areas() {
    let _one = one_at_a_time();
    let all = run(&tests_data());
    assert!(
        all[0].exact >= 2,
        "the plate and tests/data's planes compare"
    );
    assert!(all[1].bounded >= 1, "the shaft's band compares");
    assert!(
        all[2].bounded >= 2,
        "the sphere's and the torus' bands compare"
    );
}

#[test]
fn a_wrong_mesh_at_the_files_d_fails_though_a_finer_one_fits() {
    // The re-review's case (PR #222): the narrow band, meshed at the
    // file's d as the whole torus (3,948 mm²), was compared at d/8 only,
    // and passed. Here its mesh at the file's d is made three times its
    // area, outside its slack there, and its finer mesh left alone.
    let _one = one_at_a_time();
    let files = [narrow_band(), perforated_plate()];
    WRONG_AT_D.with(|c| c.set(3.));
    let r = std::panic::catch_unwind(|| run(&files));
    WRONG_AT_D.with(|c| c.set(1.));
    let why = failure(r);
    assert!(
        why.contains("narrow-band.step") && why.contains("the file's d"),
        "{why}"
    );
}

#[test]
fn a_mesh_of_no_area_fits_no_occt_face_in_an_unjoined_part() {
    // Every part compared by value, every mesh area at the file's d made
    // 0: a face of each kind fails, against OCCT's areas, never its own 0
    // (which at 8f78309 left such a face "not compared").
    let _one = one_at_a_time();
    let files = tests_data();
    UNJOINED.with(|c| c.set(true));
    WRONG_AT_D.with(|c| c.set(0.));
    let r = std::panic::catch_unwind(|| run(&files));
    WRONG_AT_D.with(|c| c.set(1.));
    UNJOINED.with(|c| c.set(false));
    let why = failure(r);
    for k in KINDS {
        assert!(
            why.contains(&format!("fits no OCCT {k:?} face (unjoined)")),
            "{k:?}: {why}"
        );
    }
}

#[test]
fn corpus_faces_match_occts_areas() {
    if let Some(files) = corpus_files("mesh_faces") {
        let _one = one_at_a_time();
        let all = run(&files);
        assert!(all[1].bounded > 0, "no cylinder or cone compared");
        assert!(all[2].bounded > 0, "no sphere or torus compared");
    }
}

#[test]
fn a_mesh_of_no_half_or_twice_the_area_never_fits() {
    // Whatever slack a face has, at its widest the golden's sphere at κ·B
    // just under 1, a mesh of no area, half the area or twice it doesn't
    // fit: a counted face can always fail.
    let occt = 7.;
    let widest = 4. / 20f64.to_radians().cos() - 1.;
    for rel in [1e-6, 1. - 20f64.to_radians().cos(), 0.25, 0.5, 1., widest] {
        for bound in [0., 0.1, 0.25, 0.49, 0.5, 1., 3.].map(|b| b * occt) {
            let m = Measured {
                area: occt,
                rel,
                bound,
                chords: 0.,
                gaps: bound,
                normal: [0., 0., 1.],
                gap: 0.,
            };
            for a in [0., occt / 2., 2. * occt] {
                assert!(
                    !m.with(a).fits(occt),
                    "{a} fits at rel {rel}, bound {bound}"
                );
            }
        }
    }
}

/// HEAD_BACK.stp's face #314 (CAx-IF s1-c5-214, in occt-import-js): half a
/// zone of a sphere of radius 60 mm, bounded by a meridian B-spline through
/// both poles and a B-spline half circle of about 18 mm radius at
/// x = 192.76 mm. Its exact area, 10,788.757 mm², is R² times its loop's solid
/// angle, computed apart from Rust and OCCT: the loop's circles and
/// B-splines evaluated from the file (de Boor), 32,000 points an edge, the
/// solid angle summed by Van Oosterom and Strackee's formula from a point
/// inside; 2,000 and 8,000 points give 10,788.7569 and 10,788.7567. Its
/// B-splines lie up to 2.4e-4 mm off the sphere, so the face is defined to
/// about 0.1 mm². OCCT gives 34,438.8 mm², the rest of the sphere, and
/// 10,789.4 mm² once the sphere's reference direction is turned by 1°,
/// the shape unchanged (#229). Rust's mesh at d = 0.01 mm (the file's uncertainty is
/// 0.005 mm) and a = 0.5° must fit it within a slack under 0.1% of it,
/// which Rust's area at the file's d, 10,775.3 mm², would not.
#[test]
fn head_back_s_half_zone_has_its_exact_area() {
    const EXACT: f64 = 10_788.757;
    let test = "head_back_s_half_zone_has_its_exact_area";
    let Some(files) = corpus_files(test) else {
        return;
    };
    let Some(file) = files
        .iter()
        .find(|f| f.file_name().is_some_and(|n| n == "HEAD_BACK.stp"))
    else {
        eprintln!("{test}: SKIPPED, STEPV_CORPUS has no HEAD_BACK.stp");
        return;
    };
    let g = Graph::open(file).unwrap();
    let s = graph::structure(&g).unwrap();
    let me = s
        .products
        .iter()
        .find(|p| !p.bodies.is_empty())
        .expect("a product with a body");
    let face = g.node(graph::StepId(314)).expect("face #314");
    assert!(g.is_a(face, "ADVANCED_FACE"));
    let mm = me.mm_per_unit;
    let tol = Tolerance::from_mm(0.01, 0.5f64.to_radians()).unwrap();
    let polylines = Polylines::build(&g, face_edges(&g, face), mm, tol);
    let ctx = Context::of(&g, me.bodies[0]);
    let mesh = analytic::mesh(&g, face, &polylines, ctx, tol, false).expect("#314 meshes");
    let m = measure(&g, face, Kind::Doubly, &mesh, &polylines, mm, tol).unwrap();
    eprintln!(
        "{test}: area {} mm², exact {EXACT}, slack {}",
        m.area,
        m.slack(EXACT)
    );
    assert!(m.slack(EXACT) < 1e-3 * EXACT, "slack {}", m.slack(EXACT));
    assert!(!m.with(10_775.3).fits(EXACT));
    assert!(m.fits(EXACT), "area {}, exact {EXACT}", m.area);
}

/// Peak resident memory of this process, in bytes.
fn peak_rss() -> u64 {
    let mut r = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: getrusage writes the struct it is given.
    let r = unsafe {
        libc::getrusage(libc::RUSAGE_SELF, r.as_mut_ptr());
        r.assume_init()
    };
    let kb = if cfg!(target_os = "macos") { 1 } else { 1024 };
    u64::try_from(r.ru_maxrss).unwrap_or(0) * kb
}

#[test]
fn abc_00000046_perforated_plate_meshes() {
    // ABC 00000046: two planar faces with 2,499 holes each (plan.md, S1,
    // says about 1,250), where OCCT's BRepMesh takes 7.7 s and 4.2 GB at
    // 30°.
    // `STEPV_PLATE` names the file, as `STEPV_CORPUS` names the corpus:
    // unset, the test skips loudly; set to a path that isn't a file, it
    // fails.
    let Some(file) = std::env::var_os("STEPV_PLATE") else {
        let _ = writeln!(
            std::io::stderr(),
            "mesh_faces plate: SKIPPED, nothing meshed: STEPV_PLATE is unset"
        );
        return;
    };
    let file = PathBuf::from(file);
    assert!(
        file.is_file(),
        "STEPV_PLATE={} is not a file",
        file.display()
    );
    let t = Instant::now();
    let g = Graph::open(&file).unwrap();
    let s = graph::structure(&g).unwrap();
    let diag = match graph::bounds(&g, &s).model() {
        Bound::Box(b) => b.diagonal(),
        Bound::Unknown(r) => panic!("no model box: {r}"),
    };
    let tol = Tolerance::new(Deflection::PREVIEW, diag).unwrap();
    let me = &s.products[0];
    let read = t.elapsed();
    let t = Instant::now();
    let edges = edges_of(&g, &me.bodies);
    let p = Polylines::build(&g, edges.iter().copied(), me.mm_per_unit, tol);
    let polylines = t.elapsed();
    let t = Instant::now();
    let ctx = Context::of(&g, me.bodies[0]);
    let (mut faces, mut holes, mut triangles) = (0, 0, 0);
    let mut routed = BTreeMap::new();
    for f in g.of_type("ADVANCED_FACE").filter(|&f| on_plane(&g, f)) {
        match plane::mesh(&g, f, &p, ctx, false) {
            Ok(m) => {
                faces += 1;
                holes = holes.max(refs(g.args(f).unwrap().get(1)).len() - 1);
                triangles += m.triangles.len();
            }
            Err(r) => *routed.entry(r.to_string()).or_insert(0usize) += 1,
        }
    }
    let meshed = t.elapsed();
    eprintln!(
        "mesh_faces plate: {} planar faces meshed (up to {holes} holes), {triangles} triangles, \
         routed {routed:?}; read + structure + boxes {:.2} s, polylines {:.2} s, faces {:.3} s; \
         peak RSS {:.0} MB (OCCT: 7.7 s, 4.2 GB)",
        faces,
        read.as_secs_f64(),
        polylines.as_secs_f64(),
        meshed.as_secs_f64(),
        peak_rss() as f64 / 1e6
    );
    assert!(routed.is_empty(), "{routed:?}");
    assert!(holes >= 2499, "the plate's faces have their holes");
}

#[test]
fn a_files_faces_mesh_in_rust_timed() {
    // `STEPV_TIMING` names a file (Ultimaker's 9066.STEP): every product's
    // planar, cylinder and cone faces meshed in Rust, the share of all its
    // faces meshed, and the time. Unset, the test skips loudly.
    let Some(file) = std::env::var_os("STEPV_TIMING") else {
        let _ = writeln!(
            std::io::stderr(),
            "mesh_faces timing: SKIPPED, nothing meshed: STEPV_TIMING is unset"
        );
        return;
    };
    let file = PathBuf::from(file);
    assert!(
        file.is_file(),
        "STEPV_TIMING={} is not a file",
        file.display()
    );
    let t = Instant::now();
    let g = Graph::open(&file).unwrap();
    let s = graph::structure(&g).unwrap();
    let diag = match graph::bounds(&g, &s).model() {
        Bound::Box(b) => b.diagonal(),
        Bound::Unknown(r) => panic!("no model box: {r}"),
    };
    let tol = Tolerance::new(Deflection::PREVIEW, diag).unwrap();
    let read = t.elapsed();
    let t = Instant::now();
    let (mut all, mut meshed, mut triangles) = ([0usize; 3], [0usize; 3], 0);
    let mut routed: BTreeMap<String, usize> = BTreeMap::new();
    let mut faces = 0;
    let colors = graph::colors(&g);
    for (i, me) in s
        .products
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.bodies.is_empty())
    {
        let edges = edges_of(&g, &me.bodies);
        let p = Polylines::build(&g, edges.iter().copied(), me.mm_per_unit, tol);
        let ctx = Context::of(&g, me.bodies[0]);
        let mine: Vec<Node> = colors
            .parts(&g, &s, i)
            .iter()
            .flat_map(|m| m.faces.iter().map(|f| f.face))
            .collect();
        faces += mine.len();
        for f in mine {
            let Some(k) = kind(&g, f) else { continue };
            all[k as usize] += 1;
            let m = match k {
                Kind::Plane => plane::mesh(&g, f, &p, ctx, false),
                Kind::Analytic | Kind::Doubly => analytic::mesh(&g, f, &p, ctx, tol, false),
            };
            match m {
                Ok(m) => {
                    meshed[k as usize] += 1;
                    triangles += m.triangles.len();
                }
                Err(r) => *routed.entry(r.to_string()).or_default() += 1,
            }
        }
    }
    let meshing = t.elapsed();
    eprintln!(
        "mesh_faces timing: {faces} faces; planar {}/{}, cylinder or cone {}/{} and sphere or \
         torus {}/{} meshed in Rust ({:.1}% of all faces), {triangles} triangles, routed \
         {routed:?}; read + structure + boxes {:.2} s, edges + faces {:.2} s",
        meshed[0],
        all[0],
        meshed[1],
        all[1],
        meshed[2],
        all[2],
        100. * meshed.iter().sum::<usize>() as f64 / faces.max(1) as f64,
        read.as_secs_f64(),
        meshing.as_secs_f64()
    );
}
