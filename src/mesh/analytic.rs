//! Curved analytic faces (ADR-0001 §2.6, M3a and M3b): an `ADVANCED_FACE`
//! on a `CYLINDRICAL_SURFACE`, `CONICAL_SURFACE`, `SPHERICAL_SURFACE` or
//! `TOROIDAL_SURFACE`, as triangles whose boundary vertices are exactly its
//! edges' canonical polylines ([`super::edges`]), plus points on the
//! surface. The boundary walk, triangulation, flood, orientation check and
//! routes are [`super::face`]'s, shared with [`super::plane`].
//!
//! **Surfaces** (ISO 10303-42 §4.4), in the surface's frame (origin c, unit
//! axes x, y, z) with `e(u) = cos u·x + sin u·y`, as
//! `c + ρ(v)·e(u) + h(v)·z`: a cylinder of radius r has `(ρ, h) = (r, v)`,
//! a cone of radius r and semi-angle α `(r + v·tan α, v)`, a sphere of
//! radius r `(r·cos v, r·sin v)` and a torus of radii r > m
//! `(r + m·cos v, m·sin v)`. Each has (u, v) right-handed about its outward
//! normal `n = a·e(u) + b·z`, with `(a, b)` = (1, 0), (cos α, −sin α), and
//! (cos v, sin v) on the sphere and the torus. The cylinder and the cone
//! are developable, n constant along each ruling; the sphere and the torus
//! curve in both directions. A spindle or horn torus (m ≥ r) and a
//! `DEGENERATE_TOROIDAL_SURFACE` are routed (`surface:degenerate torus`).
//!
//! **Inversion after the on-surface check.** With `w = p − c`, ρ_p the
//! distance of p from the axis and `h = w·z`, a boundary point's distance
//! from the surface, `|ρ_p − r|`, `|ρ_p − (r + h·tan α)|·cos α` (on the
//! cone's nappe `r + h·tan α ≥ 0`), `||w| − r|` or
//! `|hypot(ρ_p − r, h) − m|`, must be within the context's uncertainty plus
//! f64's rounding of it, `8ε·(|p| + |c| + r + m)`, else the face is routed
//! (`curve:off-surface`). Then `u = atan2(w·y, w·x)`, and v is h,
//! `atan2(h, ρ_p)` or `atan2(h, ρ_p − r)`.
//!
//! **Poles.** A point within that tolerance of the axis is a pole, where u
//! is undefined: the cone's apex at `v = −r/tan α` (≤ 0), the sphere's
//! north or south pole at `v = ±π/2`. A torus has none. A pole is a run of
//! vertices along its line in (u, v), one 3-D point: from the u the loop
//! arrives with to the u it leaves with, a vertex every grid step, so no
//! triangle fanning from it spans more than a step. Walked with the face on
//! its left, a loop crosses a pole at the low end of v (the apex, the south
//! pole) towards +u and one at the high end towards −u (both reversed when
//! not `same_sense`), by more than 0 and at most 2π: a full turn when it
//! leaves along the edge it came by, as on a seam edge to the pole. The
//! pole line's triangles are degenerate and dropped. Each pole vertex's
//! normal is exact at its own u: the apex's ruling's, the sphere's axis.
//!
//! **u, and a torus' v, unwrapped; seams.** Along each loop, u is
//! unwrapped, and so is v on a torus, periodic in both: each point takes the
//! branch nearest its predecessor's. So a seam edge, used twice with
//! opposite senses, becomes the two sides of the cut, 2π apart, with one
//! 3-D point on both. A loop that comes back to its start a turn away wraps
//! the axis (in u) or the tube (a torus' v).
//!
//! **Virtual seam** (owner decision, ADR §2.6). Wrapping loops without a
//! seam edge, the corpus norm, are cut open by a constraint polyline that
//! adds no point on any edge, so the face stays watertight with its
//! neighbours. The rule is the same in either periodic direction k, a
//! torus' v as its u. Two loops that wrap once in k and not across,
//! oppositely: from A, the first point of one, it runs straight in (u, v)
//! to B, the point of the other nearest A in k (within π). When the other
//! direction is periodic too (a torus), B is moved by whole turns across to
//! the face's side of A within a turn: left of a loop walked +u is +v, left
//! of one walked +v is −u. One loop that wraps once in u, alone: the seam
//! runs to the pole on the face's side, a `VERTEX_LOOP`'s (on a sphere it
//! must be that pole, else `loop:pole`), or the cone's apex, or the
//! sphere's pole. Its interior points lie on the surface at the grid step.
//! It is used twice, at A and a turn on, so the loops and the seam's two
//! copies bound one simply connected domain: the first loop from A to
//! A + 2π, the seam to B + 2π, the second loop back to B, the seam back to
//! A. A seam that would cross or touch a loop is routed
//! (`loop:seam-crosses`); any other set of wrapping loops (three, two
//! turning alike, one wrapping both ways, one around a torus' tube alone)
//! is routed `loop:seam-unresolved`, and a `VERTEX_LOOP` that is no pole
//! (a torus' point) or a second one `loop:pole`.
//!
//! **One branch of u (and v).** Each loop is unwrapped from its own raw u
//! and v, so every loop but the domain's outer boundary (the cut-open loop,
//! else the loop of widest u span: a seam edge's, or a partial face's outer
//! loop) is moved by the multiple of 2π in each periodic direction that
//! puts it inside that boundary. Its
//! vertices shared with the boundary (A, B, any) decide nothing, and its
//! first other point decides: the translate of the boundary it lies inside,
//! tested at the point's own v, so a slanted seam, virtual or real, is met
//! where it runs. Every such point of a valid loop decides alike, so no
//! start vertex is special. The shared vertices then take the boundary's
//! (u, v), so the loops meet at one vertex. A loop across the seam crosses
//! one of its copies wherever it is put: `loop:seam-crosses` when the seam
//! is virtual (its segments go last), `rs-fail:cdt-crossing` when it is a
//! seam edge, which the loop's edges then cross. A loop whose vertices are
//! all shared stays at its raw branch: it meshes if that is the domain's,
//! else it routes `rs-fail:orientation`. The cost is O(m + Σ n + L·m) for a
//! boundary of m points and L loops of n points: one point of each loop is
//! tested against the boundary's at most 3 × 3 candidate translates, at
//! worst O(L·m).
//!
//! **Steiner grid.** The triangulation runs in scaled coordinates
//! `(u·s_u, v·s_v)`: on a cylinder or cone s_u the largest radius on the
//! boundary and s_v the length per unit v along a ruling (1, or 1/cos α);
//! on a sphere (r, r); on a torus (r + m, m), the outer equator's radius
//! and the tube's. Each curved direction takes half the circle step of its
//! radius, `min(a, 2·acos(1 − min(d/ρ, 1)))`: the pole lines' vertices and a
//! virtual seam's interior points are spaced by it. On a sphere and a
//! torus, both directions are curved, and a grid at those steps over the
//! domain's box is added, its points strictly inside a triangle inside the
//! face (so never on a constraint), every one counted against the cap
//! before any is inserted; then the centroid refinement below. On a
//! cylinder or cone the straight direction v takes no row: the bound depends on a
//! triangle's u span alone (below), and grid points beside a ruling edge
//! into the apex make folds, triangles (apex, two points of one ruling) that
//! the empty-circle test in (u, v) accepts. Instead, where a triangle breaks
//! the bound, its (u, v) centroid is added: strictly inside a triangle
//! inside the face, so never on a constraint. Up to 16 rounds; a face still
//! beyond the bound after them is routed (`rs-fail:deflection`), never
//! returned. A virtual seam's two copies, the poles' vertices and the
//! Steiner points share [`MAX_STEINER`], checked before each batch is
//! inserted: past it the face is routed (`too many points`).
//!
//! **The deflection bound, checked.** Every triangle is checked, and the
//! face is routed (`rs-fail:deflection`) unless, with 1e-9 relative allowed
//! for rounding, the angle between any two of its vertices' normals is at
//! most a, and an upper bound on its distance from the surface (ADR §2.6)
//! is at most d, or at most the chord bound B when the triangle lies on a
//! boundary chord (a constraint that is no virtual seam's):
//! - cylinder and cone: `ρ_max·(1 − cos(Δu/2))`, Δu ≤ π its u span. They
//!   are developable, so the bound depends on Δu alone, and a triangle on a
//!   boundary chord sags no more than a chord over its span: B = d.
//! - sphere: exactly `max(r − dist(c, T), uncertainty)`, the deepest point
//!   of T, its circumcentre's or a side's midpoint's.
//! - torus, Δu ≤ π: the vertices' meridian points `(ρ_i, h_i)` span a flat
//!   triangle t′ in the tube's circle, and each point of T lies at its
//!   point of t′ moved towards the axis by at most
//!   `W = ρ_max·(1 − cos(Δu/2))`. So it is at most
//!   `max(M + W, uncertainty + W)` from the torus, `M = m − dist((r, 0), t′)`,
//!   and `max(M, uncertainty + W)` when every `ρ_i ≤ r` (the inner half,
//!   where moving towards the axis moves out of the tube).
//! - B on a sphere and a torus: `R − √(R² − (4/3)·(2Rd − d²))`, R the
//!   surface's least radius of curvature (r; min(m, r − m)), at least d:
//!   the deepest an inscribed triangle whose sides each sag d can be (ADR
//!   §2.6's proof). An edge's chord already sags d, so the triangles on it
//!   can't all be held to d.
//!
//! **Folds.** A triangle at the apex whose 3-D area is under 1e-9 of its
//! two edges' product, or any triangle turned against one of its vertices'
//! normals, is a fold, and routes the face (`rs-fail:degenerate
//! triangle`). On a cone it is a guard, since without points along the
//! rulings none is made (#213). On a sphere, a pole vertex and two points
//! of one meridian (near the pole, where (u, v) distorts most) make one
//! the empty-circle test in (u, v) may accept, which the grid's centring
//! keeps clear of the pole lines: none is made in the tests.
//!
//! **Normals** are exact from the surface at each vertex's (u, v), flipped
//! by `same_sense` and again when the face is reversed in its shell.
//! Triangles wind counter-clockwise about them. Every coordinate is finite,
//! or the face is routed (`non-finite point`).

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::edges::{EdgePoint, Polylines, Tolerance};
use super::face::{Context, FaceMesh, MAX_STEINER, Route, Vertex, route, triangulate, walk};
use crate::graph::curve::{self, Elementary};
use crate::graph::{Graph, Node};

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The distance from `q` to the flat triangle `t`: to the foot of `q` on
/// its plane when that lies inside it, else to its nearest side.
fn to_triangle(q: [f64; 3], [a, b, c]: [[f64; 3]; 3]) -> f64 {
    let side = |a: [f64; 3], b: [f64; 3]| {
        let (e, w) = (sub(b, a), sub(q, a));
        let ee = dot(e, e);
        let t = if ee > 0. {
            (dot(w, e) / ee).clamp(0., 1.)
        } else {
            0.
        };
        let r = [0, 1, 2].map(|k| w[k] - t * e[k]);
        dot(r, r).sqrt()
    };
    let nearest = side(a, b).min(side(b, c)).min(side(c, a));
    let n = cross(sub(b, a), sub(c, a));
    let nn = dot(n, n);
    let left = |a: [f64; 3], b: [f64; 3]| dot(cross(sub(b, a), sub(q, a)), n) >= 0.;
    if nn > 0. && left(a, b) && left(b, c) && left(c, a) {
        (dot(sub(q, a), n) / nn.sqrt()).abs()
    } else {
        nearest
    }
}

/// Relative allowance for rounding in the deflection check.
const ROUNDING: f64 = 1e-9;

/// The most rounds of centroid refinement (module docs).
const ROUNDS: usize = 16;

/// A cylinder, cone, sphere or torus in mm (module docs), and the length
/// uncertainty its boundary points are checked within.
struct Surface {
    c: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    z: [f64; 3],
    r: f64,
    shape: Elementary,
    unc: f64,
}

/// A boundary point inverted: its u (raw, in (−π, π]) and v, and whether
/// it is the apex.
struct Inv {
    u: f64,
    v: f64,
    pole: bool,
}

/// A loop in unscaled (u, v), and its net turns in u and in v.
struct Loop {
    vs: Vec<Vertex>,
    turns: [f64; 2],
}

fn shift(v: Vertex, d: [f64; 2], cut: bool) -> Vertex {
    Vertex {
        uv: [v.uv[0] + d[0], v.uv[1] + d[1]],
        cut,
        ..v
    }
}

/// The direction a loop wraps once in, alone: 0 for u, 1 for v.
fn axis(turns: [f64; 2]) -> Option<usize> {
    match turns.map(f64::abs) {
        [1., 0.] => Some(0),
        [0., 1.] => Some(1),
        _ => None,
    }
}

impl Surface {
    /// ρ(v), the radius of the parallel at v.
    fn radius(&self, v: f64) -> f64 {
        match self.shape {
            Elementary::Cylinder => self.r,
            Elementary::Cone(t) => self.r + v * t.tan(),
            Elementary::Sphere => self.r * v.cos(),
            Elementary::Torus(m) => self.r + m * v.cos(),
        }
    }

    /// h(v), the height of the parallel at v.
    fn height(&self, v: f64) -> f64 {
        match self.shape {
            Elementary::Cylinder | Elementary::Cone(_) => v,
            Elementary::Sphere => self.r * v.sin(),
            Elementary::Torus(m) => m * v.sin(),
        }
    }

    /// Whether the surface curves in both directions (module docs).
    fn doubly_curved(&self) -> bool {
        matches!(self.shape, Elementary::Sphere | Elementary::Torus(_))
    }

    fn at(&self, [u, v]: [f64; 2]) -> [f64; 3] {
        let (rho, h) = (self.radius(v), self.height(v));
        let (s, c) = u.sin_cos();
        [0, 1, 2].map(|k| self.c[k] + rho * (c * self.x[k] + s * self.y[k]) + h * self.z[k])
    }

    /// The outward unit normal at (u, v).
    fn normal(&self, [u, v]: [f64; 2]) -> [f64; 3] {
        let (a, b) = match self.shape {
            Elementary::Cylinder => (1., 0.),
            Elementary::Cone(t) => (t.cos(), -t.sin()),
            Elementary::Sphere | Elementary::Torus(_) => (v.cos(), v.sin()),
        };
        let (s, c) = u.sin_cos();
        [0, 1, 2].map(|k| a * (c * self.x[k] + s * self.y[k]) + b * self.z[k])
    }

    /// The pole's v on the side `side` (+1: towards +v) of a loop that
    /// wraps once in u: the cone's apex (at v ≤ 0, whatever the side), the
    /// sphere's north or south pole.
    fn pole(&self, side: f64) -> Option<f64> {
        match self.shape {
            Elementary::Cone(t) => Some(-self.r / t.tan()),
            Elementary::Sphere => Some(FRAC_PI_2.copysign(side)),
            _ => None,
        }
    }

    /// `p`'s (u, v), after checking it lies on the surface within `unc`
    /// (module docs).
    fn invert(&self, p: [f64; 3], unc: f64) -> Result<Inv, Route> {
        let w = [0, 1, 2].map(|k| p[k] - self.c[k]);
        let (a, b, h) = (dot(w, self.x), dot(w, self.y), dot(w, self.z));
        let rho = a.hypot(b);
        let m = match self.shape {
            Elementary::Torus(m) => m,
            _ => 0.,
        };
        let tol =
            unc + 8. * f64::EPSILON * (dot(p, p).sqrt() + dot(self.c, self.c).sqrt() + self.r + m);
        let off = match self.shape {
            Elementary::Cylinder => rho - self.r,
            Elementary::Cone(t) => {
                let side = self.r + h * t.tan();
                if side < -tol {
                    return Err(route("curve:off-surface"));
                }
                (rho - side) * t.cos()
            }
            Elementary::Sphere => rho.hypot(h) - self.r,
            Elementary::Torus(m) => (rho - self.r).hypot(h) - m,
        };
        if off.is_nan() || off.abs() > tol {
            return Err(route("curve:off-surface"));
        }
        let (pole, v) = match self.shape {
            Elementary::Cone(_) if rho <= tol => (true, self.pole(-1.).unwrap_or(h)),
            Elementary::Sphere if rho <= tol => (true, FRAC_PI_2.copysign(h)),
            Elementary::Cylinder | Elementary::Cone(_) => (false, h),
            Elementary::Sphere => (false, h.atan2(rho)),
            Elementary::Torus(_) => (false, h.atan2(rho - self.r)),
        };
        Ok(Inv {
            u: b.atan2(a),
            v,
            pole,
        })
    }

    /// One loop in unscaled (u, v), unwrapped from its first point that is
    /// no pole, its poles split (module docs), for a face left of it when
    /// `same_sense`.
    fn unwrap(
        &self,
        pts: &[(EdgePoint, [f64; 3])],
        unc: f64,
        same_sense: bool,
    ) -> Result<Loop, Route> {
        let inv = pts
            .iter()
            .map(|&(_, p)| self.invert(p, unc))
            .collect::<Result<Vec<_>, _>>()?;
        let n = pts.len();
        let k0 = inv
            .iter()
            .position(|q| !q.pole)
            .ok_or(route("loop:degenerate"))?;
        let ss = if same_sense { 1. } else { -1. };
        let periodic_v = matches!(self.shape, Elementary::Torus(_));
        let near = |raw: f64, prev: f64| raw + TAU * ((prev - raw) / TAU).round();
        let vertex = |k: usize, uv: [f64; 2], pole: bool| Vertex {
            ep: Some(pts[k].0),
            p: pts[k].1,
            uv,
            pole,
            cut: false,
        };
        let (mut u, mut v) = (inv[k0].u, inv[k0].v);
        let mut vs = vec![vertex(k0, [u, v], false)];
        let mut pole: Option<usize> = None;
        for step in 1..=n {
            let k = (k0 + step) % n;
            let q = &inv[k];
            if q.pole {
                if pole.replace(k).is_some() {
                    return Err(route("loop:degenerate"));
                }
                continue;
            }
            let nu = match pole.take() {
                Some(pk) => {
                    // Towards +u about a pole at the low end of v (the apex,
                    // the south pole), −u at the high end, seen from the face.
                    let dir = if inv[pk].v > 0. { -ss } else { ss };
                    let mut turn = (dir * (q.u - u)).rem_euclid(TAU);
                    if turn == 0. {
                        turn = TAU;
                    }
                    let nu = u + dir * turn;
                    vs.push(vertex(pk, [u, inv[pk].v], true));
                    vs.push(vertex(pk, [nu, inv[pk].v], true));
                    nu
                }
                None => near(q.u, u),
            };
            let nv = if periodic_v { near(q.v, v) } else { q.v };
            if step == n {
                let turns = [nu - vs[0].uv[0], nv - vs[0].uv[1]].map(|d| (d / TAU).round());
                return Ok(Loop { vs, turns });
            }
            (u, v) = (nu, nv);
            vs.push(vertex(k, [u, v], false));
        }
        unreachable!("the loop closes at step n")
    }

    /// The scales `(s_u, s_v)` and grid steps (in scaled units) for the
    /// vertices `vs` (module docs).
    fn grid<'v>(
        &self,
        vs: impl Iterator<Item = &'v Vertex>,
        tol: Tolerance,
    ) -> ([f64; 2], [f64; 2]) {
        let (d, a) = (tol.linear(), tol.angular());
        let step = |rho: f64| a.min(2. * (1. - (d / rho).min(1.)).acos()) * rho / 2.;
        let per_v = match self.shape {
            Elementary::Sphere => return ([self.r; 2], [step(self.r); 2]),
            Elementary::Torus(m) => {
                let top = self.r + m;
                return ([top, m], [step(top), step(m)]);
            }
            Elementary::Cylinder => 1.,
            Elementary::Cone(t) => 1. / t.cos(),
        };
        let top = vs.map(|q| self.radius(q.uv[1])).fold(0., f64::max);
        // The rulings are straight: no point is needed along them (module
        // docs).
        ([top, per_v], [step(top), f64::INFINITY])
    }

    /// The virtual seam's interior points from `a` to `b` (unscaled), at
    /// most a grid step `h` (unscaled) apart. Both copies use these, so
    /// their 3-D points are one. More than [`MAX_STEINER`] is routed.
    fn seam(&self, a: [f64; 2], b: [f64; 2], h: [f64; 2]) -> Result<Vec<Vertex>, Route> {
        let n = ((b[0] - a[0]) / h[0])
            .abs()
            .max(((b[1] - a[1]) / h[1]).abs())
            .ceil()
            .max(1.);
        if n.is_nan() || n > MAX_STEINER as f64 {
            return Err(route("too many points"));
        }
        let n = n as usize;
        Ok((1..n)
            .map(|i| {
                let t = i as f64 / n as f64;
                let uv = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
                Vertex {
                    ep: None,
                    p: self.at(uv),
                    uv,
                    pole: false,
                    cut: true,
                }
            })
            .collect())
    }

    /// The bound a triangle on a boundary chord of a doubly curved surface
    /// is held to, at deflection `d` (module docs): `R − √(R² − y)` with
    /// `y = (4/3)·(2Rd − d²)`, R its least radius of curvature, written
    /// without cancellation; d where that is larger.
    fn chord_bound(&self, d: f64) -> f64 {
        let rb = match self.shape {
            Elementary::Sphere => self.r,
            Elementary::Torus(m) => m.min(self.r - m),
            _ => return d,
        };
        let e = d.min(rb);
        let y = 4. / 3. * e * (2. * rb - e);
        (y / (rb + (rb * rb - y).max(0.).sqrt())).max(d)
    }

    /// A doubly curved surface's distance from every point of the flat
    /// triangle `p`, at most, its vertices spanning `du` ≤ π in u (module
    /// docs).
    fn sag(&self, p: [[f64; 3]; 3], du: f64) -> f64 {
        match self.shape {
            Elementary::Torus(m) => {
                let q = p.map(|p| {
                    let w = sub(p, self.c);
                    [dot(w, self.x).hypot(dot(w, self.y)), dot(w, self.z), 0.]
                });
                let top = q.iter().map(|q| q[0]).fold(0., f64::max);
                let window = top * (1. - (du / 2.).cos());
                let meridian = m - to_triangle([self.r, 0., 0.], q);
                let inner = q.iter().all(|q| q[0] <= self.r);
                let below = meridian + if inner { 0. } else { window };
                below.max(self.unc + window)
            }
            _ => (self.r - to_triangle(self.c, p)).max(self.unc),
        }
    }

    /// Whether triangle `t` of `m` (vertices at unscaled `uv`, normals
    /// unflipped `n`) is within the deflection (module docs); `chord` when it
    /// lies on a boundary chord.
    fn within(
        &self,
        m: &FaceMesh,
        (uv, n): (&[[f64; 2]], &[[f64; 3]]),
        t: [u32; 3],
        chord: bool,
        tol: Tolerance,
    ) -> bool {
        let t = t.map(|i| i as usize);
        let (d, a) = (
            tol.linear() * (1. + ROUNDING),
            tol.angular() * (1. + ROUNDING),
        );
        let turn = |i: usize, j: usize| dot(n[t[i]], n[t[j]]).clamp(-1., 1.).acos();
        let us = t.map(|i| uv[i][0]);
        let du = us[0].max(us[1]).max(us[2]) - us[0].min(us[1]).min(us[2]);
        let top = t
            .map(|i| self.radius(uv[i][1]))
            .into_iter()
            .fold(0., f64::max);
        let bound = if chord {
            self.chord_bound(tol.linear()) * (1. + ROUNDING)
        } else {
            d
        };
        let sag = if self.doubly_curved() {
            self.sag(t.map(|i| m.point(i)), du)
        } else {
            top * (1. - (du / 2.).cos())
        };
        turn(0, 1).max(turn(1, 2)).max(turn(2, 0)) <= a
            && (du <= PI || matches!(self.shape, Elementary::Sphere))
            && sag <= bound
    }
}

/// Whether triangle `t` of `m` is a fold (module docs): turned against one
/// of its vertices' normals `n` (unflipped; the triangle wound clockwise in
/// (u, v) when `flip`), as two vertices on one meridian and the third at a
/// sphere's pole are; or, at a pole, of a 3-D area under 1e-9 of its two
/// edges' product, as two vertices on one ruling and the third at the
/// cone's apex are.
fn fold(m: &FaceMesh, n: &[[f64; 3]], pole: &[bool], t: [u32; 3], flip: bool) -> bool {
    let sign = if flip { -1. } else { 1. };
    let [a, b, c] = t.map(|i| m.point(i as usize));
    let (e, f) = (sub(b, a), sub(c, a));
    let x = cross(e, f);
    let turned = t.iter().any(|&i| sign * dot(x, n[i as usize]) <= 0.);
    turned
        || (t.iter().any(|&i| pole[i as usize])
            && dot(x, x).sqrt() <= ROUNDING * dot(e, e).sqrt() * dot(f, f).sqrt())
}

/// `lp` with a vertex on each grid column `u0 + k·du` along each pole's
/// line between its two ends, all one 3-D point: on the columns, so no
/// triangle joins a pole vertex to two points of one ruling, which would be
/// collinear in 3-D. Each vertex added takes one of `budget`; past it the
/// face is routed (`too many points`).
fn fill_poles(lp: &[Vertex], u0: f64, du: f64, budget: &mut usize) -> Result<Vec<Vertex>, Route> {
    let mut out = Vec::with_capacity(lp.len());
    for (k, a) in lp.iter().enumerate() {
        out.push(*a);
        let b = lp[(k + 1) % lp.len()];
        if a.pole && b.pole && a.p == b.p {
            let col = |u: f64| (u - u0) / du;
            let (i, j) = (col(a.uv[0]), col(b.uv[0]));
            if (j - i).is_nan() || (j - i).abs() > *budget as f64 {
                return Err(route("too many points"));
            }
            let ks: Vec<f64> = if i < j {
                (i.floor() as i64 + 1..=j.ceil() as i64 - 1)
                    .map(|k| k as f64)
                    .collect()
            } else {
                (j.floor() as i64 + 1..=i.ceil() as i64 - 1)
                    .rev()
                    .map(|k| k as f64)
                    .collect()
            };
            let before = out.len();
            out.extend(
                ks.into_iter()
                    .filter(|&k| k != i && k != j)
                    .map(|k| Vertex {
                        uv: [u0 + k * du, a.uv[1]],
                        ..*a
                    }),
            );
            *budget = budget
                .checked_sub(out.len() - before)
                .ok_or(route("too many points"))?;
        }
    }
    Ok(out)
}

/// Whether `q` lies inside the polygon `lp` in (u, v), by the even-odd
/// rule (a point on it may count either way).
fn encloses(lp: &[Vertex], [u, v]: [f64; 2]) -> bool {
    let mut odd = false;
    for (k, a) in lp.iter().enumerate() {
        let ([au, av], [bu, bv]) = (a.uv, lp[(k + 1) % lp.len()].uv);
        if (av > v) != (bv > v) && u < au + (v - av) / (bv - av) * (bu - au) {
            odd = !odd;
        }
    }
    odd
}

/// The segment of the polygon `lp` that `q` lies on (exactly, in f64), as
/// whether it is a virtual seam's: on it, inside and outside are undecided.
fn touch(lp: &[Vertex], [u, v]: [f64; 2]) -> Option<bool> {
    lp.iter().enumerate().find_map(|(k, a)| {
        let ([au, av], [bu, bv]) = (a.uv, lp[(k + 1) % lp.len()].uv);
        ((bu - au) * (v - av) == (bv - av) * (u - au)
            && u >= au.min(bu)
            && u <= au.max(bu)
            && v >= av.min(bv)
            && v <= av.max(bv))
        .then_some(a.cut)
    })
}

/// Moves every loop but `loops[r]`, the domain's outer boundary in (u, v),
/// into the one branch of u the domain covers (module docs).
///
/// A loop's vertices shared with the boundary (one 3-D point, bit for bit)
/// decide nothing. Its first other point decides: inside exactly one
/// 2π-translate of the boundary, the loop moves by that multiple; on a
/// boundary segment, the loops touch, and the face is routed as the
/// triangulation would (`loop:seam-crosses` on a virtual seam's segment,
/// else `rs-fail:cdt-touching`); inside none or several, the loop lies
/// outside the face and stays where it is, for the triangulation to route.
/// The shared vertices then take the boundary's (u, v) where they lie
/// within rounding of it, so the two loops meet at one vertex. Every point
/// of a valid loop but its shared ones lies strictly inside one translate,
/// so the start vertex doesn't matter; a loop across the seam is placed by
/// whichever point comes first, and crosses a seam copy either way, which
/// the triangulation routes. A loop all of whose vertices are shared stays
/// at its raw branch: it meshes if that is the domain's, else it routes
/// `rs-fail:orientation`.
///
/// **Cost:** a hash of the boundary's m points, one lookup per loop point,
/// and per loop one test of its deciding point against each of the at most
/// ⌈(u span of the boundary)/2π⌉ + 1 ≤ 3 candidate translates, O(m) each:
/// O(m + Σ n_l + L·m) for L loops of n_l points, at worst O(L·m), never a
/// product of a loop's points and the boundary's.
/// `uv` moved by `k` turns in u and in v.
fn at_k(uv: [f64; 2], k: [i64; 2]) -> [f64; 2] {
    [0, 1].map(|c| uv[c] + TAU * k[c] as f64)
}

fn branch(loops: &mut [Vec<Vertex>], r: usize, periodic_v: bool) -> Result<(), Route> {
    let range = |k: usize| {
        let c = || loops[r].iter().map(move |q| q.uv[k]);
        [c().fold(f64::MAX, f64::min), c().fold(f64::MIN, f64::max)]
    };
    let span = [range(0), range(1)];
    let mut shared: HashMap<[u64; 3], Vec<[f64; 2]>> = HashMap::new();
    for q in &loops[r] {
        shared.entry(q.p.map(f64::to_bits)).or_default().push(q.uv);
    }
    for l in 0..loops.len() {
        if l == r {
            continue;
        }
        let mut turn = None;
        if let Some(q) = loops[l]
            .iter()
            .find(|q| !shared.contains_key(&q.p.map(f64::to_bits)))
        {
            let ks = |k: usize| {
                let [lo, hi] = span[k];
                if k == 1 && !periodic_v {
                    return 0..=0;
                }
                ((lo - q.uv[k]) / TAU).ceil() as i64..=((hi - q.uv[k]) / TAU).floor() as i64
            };
            let ks: Vec<[i64; 2]> = ks(0).flat_map(|i| ks(1).map(move |j| [i, j])).collect();
            let ks = ks.into_iter();
            let at = |k: [i64; 2]| at_k(q.uv, k);
            if let Some(cut) = ks.clone().find_map(|k| touch(&loops[r], at(k))) {
                return Err(route(if cut {
                    "loop:seam-crosses"
                } else {
                    "rs-fail:cdt-touching"
                }));
            }
            let mut inside = ks.filter(|&k| encloses(&loops[r], at(k)));
            if let (Some(k), None) = (inside.next(), inside.next()) {
                turn = Some(k);
            }
        }
        for q in &mut loops[l] {
            if let Some(k) = turn {
                q.uv = at_k(q.uv, k);
            }
            let near = |w: &&[f64; 2]| (0..2).all(|c| (w[c] - q.uv[c]).abs() <= 1e-9);
            if let Some(w) = shared
                .get(&q.p.map(f64::to_bits))
                .and_then(|ws| ws.iter().find(near))
            {
                q.uv = *w;
            }
        }
    }
    Ok(())
}

/// Meshes the `ADVANCED_FACE` `face` on a cylinder or cone from `edges`,
/// which holds its edges' polylines, within `tol`; `reversed` when its shell
/// uses it reversed.
///
/// # Errors
/// The [`Route`] that sends it to OCCT (module docs and [`super::face`]):
/// another surface, an edge without a polyline, a boundary point off the
/// surface, wrapping loops no virtual seam resolves, a boundary the
/// triangulation can't take exactly, or a triangle beyond the deflection.
pub fn mesh(
    g: &Graph,
    face: Node,
    edges: &Polylines,
    ctx: Context,
    tol: Tolerance,
    reversed: bool,
) -> Result<FaceMesh, Route> {
    mesh_uv(g, face, edges, ctx, tol, reversed).map(|(m, _)| m)
}

/// [`mesh`], with every vertex's unscaled (u, v).
fn mesh_uv(
    g: &Graph,
    face: Node,
    edges: &Polylines,
    ctx: Context,
    tol: Tolerance,
    reversed: bool,
) -> Result<(FaceMesh, Vec<[f64; 2]>), Route> {
    let (bounds, surface, same_sense) = curve::advanced_face(g, face).map_err(Route::Face)?;
    if !(ctx.uncertainty.is_finite() && ctx.uncertainty > 0.) {
        return Err(route("no length uncertainty"));
    }
    let ([c, x, y, z], r, shape) =
        curve::elementary(g, surface, ctx.mm_per_unit, ctx.rad_per_unit).map_err(Route::Face)?;
    let s = Surface {
        c,
        x,
        y,
        z,
        r,
        shape,
        unc: ctx.uncertainty,
    };
    let (mut loops, mut wraps, mut apex) = (Vec::new(), Vec::new(), None);
    for &b in &bounds {
        if let Some(v) = curve::vertex_loop(g, b) {
            let p = curve::vertex(g, v, ctx.mm_per_unit).map_err(Route::Face)?;
            let q = s.invert(p, ctx.uncertainty)?;
            if !q.pole || apex.replace((p, q.v)).is_some() {
                return Err(route("loop:pole"));
            }
            continue;
        }
        let lp = s.unwrap(&walk(g, b, edges)?, ctx.uncertainty, same_sense)?;
        if lp.turns == [0.; 2] {
            loops.push(lp.vs);
        } else {
            wraps.push(lp);
        }
    }
    let all = || {
        loops
            .iter()
            .flatten()
            .chain(wraps.iter().flat_map(|l| &l.vs))
    };
    let (scale, h) = s.grid(all(), tol);
    let step = [h[0] / scale[0], h[1] / scale[1]];
    // The domain's outer boundary when a virtual seam cuts it open.
    let ss = if same_sense { 1. } else { -1. };
    let periodic_v = matches!(shape, Elementary::Torus(_));
    let turn = |t: [f64; 2]| t.map(|t| TAU * t);
    let outer = match wraps.as_slice() {
        [] if apex.is_none() => None,
        [one, two]
            if apex.is_none()
                && axis(one.turns).is_some()
                && one.turns == two.turns.map(|t| -t) =>
        {
            // Along k, the direction they wrap in; o, the other.
            let k = axis(one.turns).unwrap_or(0);
            let o = 1 - k;
            let a = one.vs[0];
            // B: a point of the other loop nearest A in k, a turn aside.
            let gap = |v: &Vertex| (v.uv[k] - a.uv[k] + PI).rem_euclid(TAU) - PI;
            let j = (0..two.vs.len())
                .filter(|&i| !two.vs[i].pole)
                .min_by(|&i, &l| gap(&two.vs[i]).abs().total_cmp(&gap(&two.vs[l]).abs()))
                .ok_or(route("loop:degenerate"))?;
            let b = two.vs[j];
            // Whole numbers of turns, so B moves by no rounding.
            let mut to_b = [0.; 2];
            to_b[k] = TAU * ((a.uv[k] + gap(&b) - b.uv[k]) / TAU).round();
            if o == 0 || periodic_v {
                // Periodic across too: B on the face's side of A, within a
                // turn (left of a loop walked +u is +v, of one walked +v −u).
                let side = if k == 0 { 1. } else { -1. } * one.turns[k] * ss;
                let delta = b.uv[o] - a.uv[o];
                let mut t = (side * delta).rem_euclid(TAU);
                if t == 0. {
                    t = TAU;
                }
                to_b[o] = TAU * ((side * t - delta) / TAU).round();
            }
            let wrap = turn(two.turns);
            let second: Vec<Vertex> = (two.vs[j..].iter().map(|&v| shift(v, to_b, false)))
                .chain(
                    two.vs[..j]
                        .iter()
                        .map(|&v| shift(v, [to_b[0] + wrap[0], to_b[1] + wrap[1]], false)),
                )
                .collect();
            let (b, on) = (second[0], turn(one.turns));
            let cut = s.seam(a.uv, b.uv, step)?;
            let mut lp = one.vs.clone();
            lp.push(shift(a, on, true));
            lp.extend(cut.iter().map(|&v| shift(v, on, true)));
            lp.extend(second.iter().map(|&v| shift(v, on, false)));
            lp.push(shift(b, [0.; 2], true));
            lp.extend(cut.iter().rev());
            Some((lp, cut.len()))
        }
        [one] if axis(one.turns) == Some(0) => {
            let side = one.turns[0] * ss;
            let va = s.pole(side).ok_or(route("loop:seam-unresolved"))?;
            // A VERTEX_LOOP's pole, on the sphere the one on the face's side.
            let p = match apex {
                Some((_, v)) if shape == Elementary::Sphere && v != va => {
                    return Err(route("loop:pole"));
                }
                Some((p, _)) => p,
                None => s.at([0., va]),
            };
            let a = one.vs[0];
            let on = turn(one.turns);
            let pole = Vertex {
                ep: None,
                p,
                uv: [a.uv[0] + on[0], va],
                pole: true,
                cut: false,
            };
            let cut = s.seam(a.uv, [a.uv[0], va], step)?;
            let mut lp = one.vs.clone();
            lp.push(shift(a, on, true));
            lp.extend(cut.iter().map(|&v| shift(v, on, true)));
            lp.push(pole);
            lp.push(shift(pole, on.map(|t| -t), true));
            lp.extend(cut.iter().rev());
            Some((lp, cut.len()))
        }
        _ => return Err(route("loop:seam-unresolved")),
    };
    // Seam, pole and Steiner points share one budget (module docs).
    let mut budget = MAX_STEINER;
    // The domain's outer boundary: the cut-open loop, else the loop of
    // widest u span, which encloses every other in (u, v).
    let span = |lp: &Vec<Vertex>| {
        let us = || lp.iter().map(|q| q.uv[0]);
        us().fold(f64::MIN, f64::max) - us().fold(f64::MAX, f64::min)
    };
    let r = match outer {
        Some((lp, n)) => {
            budget = budget.checked_sub(2 * n).ok_or(route("too many points"))?;
            loops.push(lp);
            Some(loops.len() - 1)
        }
        None => (0..loops.len()).max_by(|&i, &k| span(&loops[i]).total_cmp(&span(&loops[k]))),
    };
    if let Some(r) = r {
        branch(&mut loops, r, periodic_v)?;
    }
    // The domain's box in unscaled (u, v), and the grid's first column and
    // row: at the box's lower edge on a cylinder or cone; on a sphere or
    // torus centred in the box, so its edges and the poles on them lie half
    // a step to a step from the nearest row and column (module docs).
    let span = |k: usize| {
        let c = || loops.iter().flatten().map(move |q| q.uv[k]);
        [c().fold(f64::MAX, f64::min), c().fold(f64::MIN, f64::max)]
    };
    let boxed = [span(0), span(1)];
    let count = [0, 1].map(|k| ((boxed[k][1] - boxed[k][0]) / step[k]).floor());
    let first = [0, 1].map(|k| {
        let gap = (boxed[k][1] - boxed[k][0] - (count[k] - 1.) * step[k]) / 2.;
        if s.doubly_curved() && count[k] >= 1. {
            boxed[k][0] + gap
        } else {
            boxed[k][0]
        }
    });
    for lp in &mut loops {
        *lp = fill_poles(lp, first[0], step[0], &mut budget)?;
        for q in lp.iter_mut() {
            q.uv = [q.uv[0] * scale[0], q.uv[1] * scale[1]];
        }
    }
    let mut t = triangulate(&loops, same_sense)?;
    let at = |q: [f64; 2]| s.at([q[0] / scale[0], q[1] / scale[1]]);
    if s.doubly_curved() {
        // The Steiner grid, at the step of each direction (module docs),
        // every point counted against the cap before any is made.
        if !(count.iter().all(|c| c.is_finite()) && count[0] * count[1] <= budget as f64) {
            return Err(route("too many points"));
        }
        // Finite and at most MAX_STEINER: exact as integers.
        let (nu, nv) = (count[0] as usize, count[1] as usize);
        let cell = |i: usize, j: usize| {
            let (u, v) = (first[0] + i as f64 * step[0], first[1] + j as f64 * step[1]);
            [u * scale[0], v * scale[1]]
        };
        let grid: Vec<[f64; 2]> = (0..nu)
            .flat_map(|i| (0..nv).map(move |j| cell(i, j)))
            .collect();
        t.steiner(&grid, at, &mut budget)?;
    }
    for _ in 0..ROUNDS {
        let uv: Vec<[f64; 2]> =
            t.uv.iter()
                .map(|q| [q[0] / scale[0], q[1] / scale[1]])
                .collect();
        let n: Vec<[f64; 3]> = uv.iter().map(|&q| s.normal(q)).collect();
        let bad: Vec<[f64; 2]> = t
            .triangles()
            .into_iter()
            .zip(t.on_chord())
            .filter(|&(tr, chord)| !s.within(&t.mesh, (&uv, &n), tr, chord, tol))
            .map(|(tr, _)| tr)
            .map(|tr| {
                let q = tr.map(|i| t.uv[i as usize]);
                [0, 1].map(|k| (q[0][k] + q[1][k] + q[2][k]) / 3.)
            })
            .collect();
        if bad.is_empty() {
            break;
        }
        t.steiner(&bad, at, &mut budget)?;
    }
    let flip = same_sense == reversed;
    let chord = t.on_chord();
    let (mut m, uv, pole) = t.into_mesh(flip);
    let uv: Vec<[f64; 2]> = uv
        .iter()
        .map(|q| [q[0] / scale[0], q[1] / scale[1]])
        .collect();
    let n: Vec<[f64; 3]> = uv.iter().map(|&q| s.normal(q)).collect();
    if !m
        .triangles
        .iter()
        .zip(&chord)
        .all(|(&t, &c)| s.within(&m, (&uv, &n), t, c, tol))
    {
        return Err(route("rs-fail:deflection"));
    }
    if m.triangles.iter().any(|&t| fold(&m, &n, &pole, t, flip)) {
        return Err(route("rs-fail:degenerate triangle"));
    }
    m.normals(flip, |i| n[i]);
    let finite = |v: &[f64]| v.iter().all(|c| c.is_finite());
    if !(finite(&m.x)
        && finite(&m.y)
        && finite(&m.z)
        && finite(&m.nx)
        && finite(&m.ny)
        && finite(&m.nz))
    {
        return Err(route("non-finite point"));
    }
    Ok((m, uv))
}

#[cfg(test)]
mod tests;
