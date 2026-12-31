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
//! leaves along the edge it came by, as on a seam edge to the pole, taken
//! as the nearest whole turn when rounding leaves within 1e-9 of one, and
//! the next point at its own u moved by whole turns. A loop that passes a
//! sphere's pole between two of its points (a polyline segment within the
//! uncertainty of the axis, u jumping by π) is routed (`loop:through
//! pole`), since rounding would pick the side; one with a point at the
//! pole crosses it as above. The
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
//! direction is periodic too (a torus), the other loop is moved by whole
//! turns across to the face's side of A within a turn (left of a loop
//! walked +u is +v, left of one walked +v is −u), measured where it crosses
//! A's own k, not at B, whose k differs: on a slanted loop, by more than a
//! thin band is wide. As an independent check, a torus face so cut open
//! must cover (u, v)'s whole 4π² at most once, which one a turn too large
//! covers more than (`loop:seam-unresolved`). The whole torus cut along one
//! ring that both its bounds use covers exactly 4π², and so meshes: the
//! check allows rounding (1e-9 relative) above 4π², and a domain a turn
//! too large exceeds it by the face's own (u, v) area. So the check misses
//! only a face whose (u, v) area is under 4π²·1e-9, a band under
//! 2π·1e-9 ≈ 6.3e-9 rad wide: at most 6.3e-9·(m + r) mm across, within the
//! 1e-7 mm floor of the uncertainty only on a torus with m + r under
//! 16 mm, wider beyond. One loop that wraps once in u, alone: the seam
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
//! face (so never on a constraint) and at least half the smaller step from
//! every boundary segment, every one counted against the cap before any is
//! inserted; then the centroid refinement below. Nearer the boundary its
//! own points resolve the face, and a point nearer a chord than the chord
//! strays from its (u, v) image on the surface (on a doubly curved surface
//! the image of a straight (u, v) segment is no geodesic) lies on the
//! chord's far side in 3-D: a fold. Before anything is triangulated, a face
//! whose mesh certainly needs more points than twice what is left of the
//! cap is routed (`too many points`): any triangle within B covers at most
//! `(3√3/4)·(2rB − B²)` of a sphere, and at most `2·acos(1 − B/(r − m))` by
//! `4·acos(1 − B/m)` of a torus' (u, v) (its window and meridian bounds,
//! below), so the face's area gives the triangles needed, and a
//! triangulation has at most two per vertex, plus two per hole. A face
//! whose uncertainty is at least d is routed first (`deflection below
//! uncertainty`): no triangle's bound is below the uncertainty. On a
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
//! triangle`). A triangle no higher over its longest side than the
//! uncertainty is a segment within it, its normal noise, and never turned
//! (two boundary points one in (u, v) but apart across the surface within
//! the uncertainty make such slivers). On a cone it is a guard, since
//! without points along the rulings none is made (#213). On a sphere, a
//! pole vertex and two points of one meridian (near the pole, where (u, v)
//! distorts most) make one the empty-circle test in (u, v) may accept,
//! which the grid's centring keeps clear of the pole lines; and on either
//! surface a point nearer a boundary chord than the chord strays (above).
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

#[cfg(test)]
thread_local! {
    /// Set, a face that passes the up-front count routes `test: counted`
    /// right after it: the tests' way to check the count near the cap
    /// without triangulating a million points.
    static COUNT_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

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
        let mut last = k0;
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
                    // The turn about the pole, in (0, 2π]: a whole one when
                    // it is within rounding of none (out and back along one
                    // meridian), and q at its own u moved by whole turns.
                    let mut turn = (dir * (q.u - u)).rem_euclid(TAU);
                    if turn <= ROUNDING * TAU || turn >= TAU * (1. - ROUNDING) {
                        turn = TAU;
                    }
                    let nu = q.u + TAU * ((u + dir * turn - q.u) / TAU).round();
                    vs.push(vertex(pk, [u, inv[pk].v], true));
                    vs.push(vertex(pk, [nu, inv[pk].v], true));
                    nu
                }
                None => {
                    // A sphere's loop through a pole between two points:
                    // u jumps by π there, and rounding would pick the side
                    // (module docs).
                    if self.shape == Elementary::Sphere
                        && self.passes_axis(pts[last].1, pts[k].1, unc)
                    {
                        return Err(route("loop:through pole"));
                    }
                    near(q.u, u)
                }
            };
            last = k;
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

    /// A lower bound on the vertices of any mesh of the domain `loops`
    /// (unscaled (u, v), the outer and its holes) whose triangles all meet
    /// the chord bound B (module docs): its area over the largest a
    /// triangle within B can cover, two triangles per vertex, less one per
    /// hole; 0 off a sphere or torus. On a sphere the area is the 3-D one,
    /// a triangle within B having `ρ² ≤ 2RB − B²` (ρ its circumradius, or
    /// half its longest side when obtuse) and so at most `(3√3/4)·ρ²`; on a
    /// torus the (u, v) one, a triangle within B spanning at most
    /// `2·acos(1 − B/(r − m))` in u and `4·acos(1 − B/m)` in v, half their
    /// product at most.
    ///
    /// On a sphere it is not strictly a lower bound: a flat triangle's area
    /// is less than that of the piece of sphere it stands for, by a factor
    /// `1 + O(ρ²/R²)`, up to about 4.8 at ρ = R, so the count can be over by
    /// that factor. That is harmless: a face routes only at more than twice
    /// what is left of the cap (the seams and poles take little of it), some
    /// 2·10⁶ points, which on a sphere of area at most 4πR² needs `ρ/R`
    /// under 0.002, where the factor is under `1 + 10⁻⁵`.
    fn least_points(&self, loops: &[Vec<Vertex>], tol: Tolerance) -> f64 {
        let b = self.chord_bound(tol.linear());
        // Σ ∮ u·w(v) dv, by Simpson's rule per segment: ∫∫ w(v) du dv over
        // the domain, its holes walked against the outer.
        let weighed = |w: &dyn Fn(f64) -> f64| {
            let sum: f64 = loops
                .iter()
                .flat_map(|lp| (0..lp.len()).map(move |k| (lp[k].uv, lp[(k + 1) % lp.len()].uv)))
                .map(|(p, q)| {
                    let at = |t: f64| (p[0] + t * (q[0] - p[0])) * w(p[1] + t * (q[1] - p[1]));
                    (at(0.) + 4. * at(0.5) + at(1.)) / 6. * (q[1] - p[1])
                })
                .sum();
            sum.abs()
        };
        let triangles = match self.shape {
            Elementary::Sphere => {
                let r = self.r;
                let a = weighed(&|v: f64| r * r * v.cos());
                // Every triangle on the sphere has ρ ≤ r.
                let rho2 = if b < r { 2. * r * b - b * b } else { r * r };
                a / (0.75 * 3f64.sqrt() * rho2)
            }
            Elementary::Torus(m) => {
                let span = |rho: f64| 2. * (1. - b / rho).clamp(-1., 1.).acos();
                weighed(&|_| 1.) / (span(self.r - m) * 2. * span(m) / 2.)
            }
            _ => return 0.,
        };
        triangles / 2. - (loops.len() as f64 - 1.)
    }

    /// Whether the segment from `p` to `q` passes the axis within `unc`
    /// (and rounding), seen along it.
    fn passes_axis(&self, p: [f64; 3], q: [f64; 3], unc: f64) -> bool {
        let flat = |p: [f64; 3]| {
            let w = sub(p, self.c);
            [dot(w, self.x), dot(w, self.y)]
        };
        let (a, b) = (flat(p), flat(q));
        let e = [b[0] - a[0], b[1] - a[1]];
        let ee = e[0] * e[0] + e[1] * e[1];
        let t = if ee > 0. {
            (-(a[0] * e[0] + a[1] * e[1]) / ee).clamp(0., 1.)
        } else {
            0.
        };
        let tol =
            unc + 8. * f64::EPSILON * (dot(p, p).sqrt() + dot(self.c, self.c).sqrt() + self.r);
        (a[0] + t * e[0]).hypot(a[1] + t * e[1]) <= tol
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
/// cone's apex are. A triangle no higher over its longest side than the
/// uncertainty `unc` is a segment within it, its normal noise: never turned.
fn fold(m: &FaceMesh, n: &[[f64; 3]], pole: &[bool], t: [u32; 3], flip: bool, unc: f64) -> bool {
    let sign = if flip { -1. } else { 1. };
    let [a, b, c] = t.map(|i| m.point(i as usize));
    let (e, f) = (sub(b, a), sub(c, a));
    let x = cross(e, f);
    let longest = [e, f, sub(c, b)]
        .map(|e| dot(e, e).sqrt())
        .into_iter()
        .fold(0., f64::max);
    let turned =
        dot(x, x).sqrt() > unc * longest && t.iter().any(|&i| sign * dot(x, n[i as usize]) <= 0.);
    turned
        || (t.iter().any(|&i| pole[i as usize])
            && dot(x, x).sqrt() <= ROUNDING * dot(e, e).sqrt() * dot(f, f).sqrt())
}

/// A segment's two ends in (u, v).
type Segment = ([f64; 2], [f64; 2]);

/// The points of `grid` at least `gap` from every segment of `loops`, all
/// in scaled (u, v): the boundary's own points resolve the face nearer it,
/// and a point nearer a chord than the chord strays from its (u, v) image
/// on the surface would make a triangle turned against its normals (module
/// docs). Segments are hashed into square cells of side `gap`; each cell a
/// segment's box covers takes one of `budget` while the hash is built, and
/// is given back after, so a long segment routes (`too many points`)
/// instead of filling memory. O(cells + grid · segments per cell).
fn clear_of(
    loops: &[Vec<Vertex>],
    grid: Vec<[f64; 2]>,
    gap: f64,
    budget: &mut usize,
) -> Result<Vec<[f64; 2]>, Route> {
    let cell = |q: [f64; 2]| q.map(|c| (c / gap).floor() as i64);
    let mut cells: HashMap<[i64; 2], Vec<Segment>> = HashMap::new();
    let mut taken = 0usize;
    for lp in loops {
        for k in 0..lp.len() {
            let (a, b) = (lp[k].uv, lp[(k + 1) % lp.len()].uv);
            let lo = cell([a[0].min(b[0]), a[1].min(b[1])]);
            let hi = cell([a[0].max(b[0]), a[1].max(b[1])]);
            let n = (hi[0] - lo[0] + 1) as f64 * (hi[1] - lo[1] + 1) as f64;
            if n.is_nan() || n > (*budget - taken) as f64 {
                return Err(route("too many points"));
            }
            taken += n as usize;
            for i in lo[0]..=hi[0] {
                for j in lo[1]..=hi[1] {
                    cells.entry([i, j]).or_default().push((a, b));
                }
            }
        }
    }
    let far = |q: [f64; 2]| {
        let [ci, cj] = cell(q);
        (ci - 1..=ci + 1).all(|i| {
            (cj - 1..=cj + 1).all(|j| {
                cells.get(&[i, j]).is_none_or(|ss| {
                    ss.iter().all(|&(a, b)| {
                        let (e, w) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
                        let ee = e[0] * e[0] + e[1] * e[1];
                        let t = if ee > 0. {
                            ((w[0] * e[0] + w[1] * e[1]) / ee).clamp(0., 1.)
                        } else {
                            0.
                        };
                        (w[0] - t * e[0]).hypot(w[1] - t * e[1]) >= gap
                    })
                })
            })
        })
    };
    Ok(grid.into_iter().filter(|&q| far(q)).collect())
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

/// The signed area of the polygon `lp` in (u, v), positive
/// counter-clockwise.
fn area(lp: &[Vertex]) -> f64 {
    let n = lp.len();
    (0..n)
        .map(|k| {
            let ([au, av], [bu, bv]) = (lp[k].uv, lp[(k + 1) % n].uv);
            au * bv - bu * av
        })
        .sum::<f64>()
        / 2.
}

/// An independent check of a torus domain `lp` cut open: it covers the
/// whole of (u, v), 4π², at most once, within rounding; a domain a turn too
/// large covers more (module docs).
fn at_most_once(lp: &[Vertex]) -> Result<(), Route> {
    if area(lp).abs() <= TAU * TAU * (1. + ROUNDING) {
        Ok(())
    } else {
        Err(route("loop:seam-unresolved"))
    }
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

/// `uv` moved by `k` turns in u and in v.
fn at_k(uv: [f64; 2], k: [i64; 2]) -> [f64; 2] {
    [0, 1].map(|c| uv[c] + TAU * k[c] as f64)
}

/// Moves every loop but `loops[r]`, the domain's outer boundary in (u, v),
/// into the one branch of u (and of v, when `periodic_v`) the domain
/// covers (module docs).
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

/// Meshes the `ADVANCED_FACE` `face` on a cylinder, cone, sphere or torus
/// from `edges`, which holds its edges' polylines, within `tol`; `reversed`
/// when its shell uses it reversed.
///
/// # Errors
/// The [`Route`] that sends it to OCCT (module docs and [`super::face`]):
/// another surface or a degenerate torus, an edge without a polyline, a
/// boundary point off the surface, a loop through a pole between its
/// points, wrapping loops no virtual seam resolves, a deflection no larger
/// than the uncertainty, more points than the cap, a boundary the
/// triangulation can't take exactly, a fold, or a triangle beyond the
/// deflection.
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
    // On a sphere or torus no triangle's deviation bound is below the
    // uncertainty: at d no larger, no interior triangle could pass.
    if s.doubly_curved() && ctx.uncertainty >= tol.linear() {
        return Err(route("deflection below uncertainty"));
    }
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
            let wrap = turn(two.turns);
            if o == 0 || periodic_v {
                // Periodic across too: the other loop on the face's side of
                // A, within a turn (left of a loop walked +u is +v, of one
                // walked +v −u), measured where it crosses A's own k, not
                // at B, whose k differs (module docs).
                let side = if k == 0 { 1. } else { -1. } * one.turns[k] * ss;
                let (x, ahead) = (a.uv[k], |c: f64| {
                    let t = (side * (c - a.uv[o])).rem_euclid(TAU);
                    if t == 0. { TAU } else { t }
                });
                let m = two.vs.len();
                let c = (0..m)
                    .flat_map(|i| {
                        let (p, mut q) = (two.vs[i].uv, two.vs[(i + 1) % m].uv);
                        if i + 1 == m {
                            q = [q[0] + wrap[0], q[1] + wrap[1]];
                        }
                        let (lo, hi) = (p[k].min(q[k]), p[k].max(q[k]));
                        let n = ((lo - x) / TAU).ceil() as i64..=((hi - x) / TAU).floor() as i64;
                        n.map(move |n| {
                            let f = if hi > lo {
                                (x + TAU * n as f64 - p[k]) / (q[k] - p[k])
                            } else {
                                0.
                            };
                            p[o] + f * (q[o] - p[o])
                        })
                    })
                    .min_by(|&c, &e| ahead(c).total_cmp(&ahead(e)))
                    .ok_or(route("loop:degenerate"))?;
                to_b[o] = TAU * ((a.uv[o] + side * ahead(c) - c) / TAU).round();
            }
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
            if periodic_v {
                at_most_once(&lp)?;
            }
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
    }
    // Before any point is triangulated: a face whose mesh certainly needs
    // more Steiner points than are left routes (module docs).
    let held = loops.iter().map(Vec::len).sum::<usize>() as f64;
    if s.least_points(&loops, tol) - held > 2. * budget as f64 {
        return Err(route("too many points"));
    }
    #[cfg(test)]
    if COUNT_ONLY.with(std::cell::Cell::get) {
        return Err(route("test: counted"));
    }
    for lp in &mut loops {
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
        let grid = clear_of(&loops, grid, h[0].min(h[1]) / 2., &mut budget)?;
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
    if m.triangles
        .iter()
        .any(|&t| fold(&m, &n, &pole, t, flip, s.unc))
    {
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
