//! Spheres and tori (ADR-0001 §2.6, M3b, #212) on fixture faces, through
//! [`check`]: watertight, every interior triangle within d of the exact
//! surface and every triangle on a boundary chord within the chord bound,
//! the area within its bound, normals and winding in all four senses, and
//! every failure routed with its reason. Also the bounds themselves: the
//! mesher's deviation bound never below a dense sample of the true
//! deviation, and the chord bound exactly the worst case it is proven for.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6};

use super::*;
use crate::mesh::face::{Vertex, triangulate};

/// The chord bound for least radius of curvature `rb` at `d`, written
/// apart from the mesher's (ADR §2.6).
fn chord_bound(rb: f64, d: f64) -> f64 {
    (rb - (rb * rb - 4. / 3. * (2. * rb * d - d * d)).max(0.).sqrt()).max(d)
}

/// A surface of revolution about z through the origin: a sphere of radius
/// `m` when `big` is 0, else a torus of radii `big` > `m`. Its point at
/// (u, v) is `(big + m·cos v)·e(u) + m·sin v·z`.
#[derive(Clone, Copy)]
struct Rev {
    big: f64,
    m: f64,
}

const SPHERE: Rev = Rev { big: 0., m: 1. };
const TORUS: Rev = Rev { big: 3., m: 1. };

impl Rev {
    fn at(self, u: f64, v: f64) -> [f64; 3] {
        let rho = self.big + self.m * v.cos();
        [rho * u.cos(), rho * u.sin(), self.m * v.sin()]
    }

    /// The parallel at v, from u = 0 counter-clockwise about z.
    fn parallel(self, f: &mut F, v: f64) -> u32 {
        let o = [0., 0., self.m * v.sin()];
        f.circle(o, [0., 0., 1.], [1., 0., 0.], self.big + self.m * v.cos())
    }

    /// The meridian at u, its parameter v.
    fn meridian(self, f: &mut F, u: f64) -> u32 {
        let (s, c) = u.sin_cos();
        f.circle(
            [self.big * c, self.big * s, 0.],
            [s, -c, 0.],
            [c, s, 0.],
            self.m,
        )
    }

    fn surface(self, f: &mut F) -> u32 {
        if self.big == 0. {
            f.surface("SPHERICAL_SURFACE", [0.; 3], &num(self.m))
        } else {
            f.surface(
                "TOROIDAL_SURFACE",
                [0.; 3],
                &format!("{},{}", num(self.big), num(self.m)),
            )
        }
    }

    /// The area of u over `du` and v from `v0` to `v1`.
    fn area(self, du: f64, [v0, v1]: [f64; 2]) -> f64 {
        du * self.m * (self.big * (v1 - v0) + self.m * (v1.sin() - v0.sin()))
    }

    /// The parallel's length over `du` at v.
    fn length(self, du: f64, v: f64) -> f64 {
        du * (self.big + self.m * v.cos())
    }

    fn exact(self) -> Exact {
        let Rev { big, m } = self;
        let rb = if big == 0. { m } else { m.min(big - m) };
        Exact {
            dist: Box::new(move |p| {
                let rho = p[0].hypot(p[1]);
                ((rho - big).hypot(p[2]) - m).abs()
            }),
            normal: Box::new(move |p| {
                let l = p[0].hypot(p[1]);
                let core = [p[0] * big / l, p[1] * big / l, 0.];
                [0, 1, 2].map(|k| (p[k] - core[k]) / m)
            }),
            chord: Box::new(move |d| chord_bound(rb, d)),
            kappa: 1. / rb,
        }
    }
}

/// The bound of the (u, v) rectangle `[u0, u1] × [v0, v1]`: two parallels
/// and two meridians, counter-clockwise in (u, v), or clockwise as a
/// `hole`; and its curved edges' length.
fn rect(f: &mut F, s: Rev, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2], hole: bool) -> (u32, f64) {
    let p = [s.at(u0, v0), s.at(u1, v0), s.at(u1, v1), s.at(u0, v1)];
    let v: Vec<u32> = p.iter().map(|&q| f.vertex(q)).collect();
    let (pb, pt) = (s.parallel(f, v0), s.parallel(f, v1));
    let (ml, mr) = (s.meridian(f, u0), s.meridian(f, u1));
    let bottom = f.edge(v[0], v[1], pb);
    let right = f.edge(v[1], v[2], mr);
    let top = f.edge(v[3], v[2], pt);
    let left = f.edge(v[0], v[3], ml);
    let b = if hole {
        f.bound(&[(left, true), (top, true), (right, false), (bottom, false)])
    } else {
        f.bound(&[(bottom, true), (right, true), (top, false), (left, false)])
    };
    let du = u1 - u0;
    (
        b,
        s.length(du, v0) + s.length(du, v1) + 2. * s.m * (v1 - v0),
    )
}

/// A full parallel at v as one bound, walked +u when `up`.
fn ring(f: &mut F, s: Rev, v: f64, up: bool) -> u32 {
    let c = s.parallel(f, v);
    let p = f.vertex(s.at(0., v));
    let e = f.edge(p, p, c);
    f.bound(&[(e, up)])
}

/// The band of `s` between the parallels at `v0` < `v1`, no seam edge,
/// with the bounds `holes` too, facing out when `same_sense`.
fn band(f: &mut F, s: Rev, [v0, v1]: [f64; 2], holes: &[u32], same_sense: bool) -> u32 {
    let (lo, hi) = (ring(f, s, v0, same_sense), ring(f, s, v1, !same_sense));
    let surf = s.surface(f);
    f.face(&[&[lo, hi], holes].concat(), surf, same_sense)
}

fn mesh_ok(f: &F, face: u32, s: Rev, area: f64, length: f64) {
    let (g, p, m) = run(f, face);
    assert!(m.x.len() > m.points.len(), "Steiner points inside");
    check(&g, &p, face, &m, &s.exact(), area, length, 1.);
}

#[test]
fn a_full_sphere_with_its_seam_and_poles() {
    // OCCT's form: one meridian from the south pole to the north, twice.
    let mut f = F::default();
    let (vs, vn) = (f.vertex([0., 0., -1.]), f.vertex([0., 0., 1.]));
    let c = SPHERE.meridian(&mut f, 0.);
    let seam = f.edge(vs, vn, c);
    let surf = SPHERE.surface(&mut f);
    let b = f.bound(&[(seam, true), (seam, false)]);
    let face = f.face(&[b], surf, true);
    let (g, p, m) = run(&f, face);
    check(&g, &p, face, &m, &SPHERE.exact(), 4. * PI, 0., 1.);
    // Each pole is a run of vertices, one point, the axis their normal.
    for z in [-1., 1.] {
        let at: Vec<usize> = (0..m.x.len())
            .filter(|&i| m.point(i) == [0., 0., z])
            .collect();
        assert!(at.len() > 2, "pole {z}: {}", at.len());
        assert!(at.iter().all(|&i| (m.normal(i)[2] - z).abs() < 1e-15));
    }
}

#[test]
fn sphere_caps_down_to_a_pole() {
    // One parallel, no seam edge: the virtual seam runs to the pole on the
    // face's side, the north above a parallel walked +u, the south below one
    // walked −u; and the same with a VERTEX_LOOP at that pole.
    let v0 = FRAC_PI_6;
    for (up, area) in [
        (true, TAU * (1. - v0.sin())),
        (false, TAU * (1. + v0.sin())),
    ] {
        for vertex_loop in [false, true] {
            let mut f = F::default();
            let b = ring(&mut f, SPHERE, v0, up);
            let mut bounds = vec![b];
            if vertex_loop {
                let v = f.vertex([0., 0., if up { 1. } else { -1. }]);
                let lp = f.add(&format!("VERTEX_LOOP('',#{v})"));
                bounds.push(f.add(&format!("FACE_BOUND('',#{lp},.T.)")));
            }
            let surf = SPHERE.surface(&mut f);
            let face = f.face(&bounds, surf, true);
            mesh_ok(&f, face, SPHERE, area, SPHERE.length(TAU, v0));
        }
    }
}

#[test]
fn a_hemisphere_to_its_pole_along_a_seam_edge() {
    let mut f = F::default();
    let (ve, vn) = (f.vertex([1., 0., 0.]), f.vertex([0., 0., 1.]));
    let eq = SPHERE.parallel(&mut f, 0.);
    let eq = f.edge(ve, ve, eq);
    let mer = SPHERE.meridian(&mut f, 0.);
    let seam = f.edge(ve, vn, mer);
    let surf = SPHERE.surface(&mut f);
    let b = f.bound(&[(eq, true), (seam, true), (seam, false)]);
    let face = f.face(&[b], surf, true);
    mesh_ok(&f, face, SPHERE, TAU, TAU);
}

/// Holes at +u and −u and across u = ±π in `s` around `vc`: their bounds,
/// area and edges' length.
fn holes(f: &mut F, s: Rev, vc: f64) -> (Vec<u32>, f64, f64) {
    let (mut bounds, mut area, mut length) = (Vec::new(), 0., 0.);
    for (u, v) in [
        ([PI - 0.3, PI + 0.3], [vc - 0.2, vc + 0.2]),
        ([-FRAC_PI_2 - 0.2, -FRAC_PI_2 + 0.2], [vc + 0.1, vc + 0.4]),
        ([FRAC_PI_2 - 0.2, FRAC_PI_2 + 0.2], [vc - 0.4, vc - 0.1]),
    ] {
        let (b, l) = rect(f, s, u, v, true);
        bounds.push(b);
        area += s.area(u[1] - u[0], v);
        length += l;
    }
    (bounds, area, length)
}

#[test]
fn a_sphere_band_without_a_seam_edge_and_with_holes() {
    let v = [-FRAC_PI_4, FRAC_PI_3];
    let rings = SPHERE.length(TAU, v[0]) + SPHERE.length(TAU, v[1]);
    let mut f = F::default();
    let face = band(&mut f, SPHERE, v, &[], true);
    mesh_ok(&f, face, SPHERE, SPHERE.area(TAU, v), rings);
    let mut f = F::default();
    let (hs, area, length) = holes(&mut f, SPHERE, 0.);
    let face = band(&mut f, SPHERE, v, &hs, true);
    mesh_ok(&f, face, SPHERE, SPHERE.area(TAU, v) - area, rings + length);
}

#[test]
fn partial_tori_outside_and_across_u_and_v_pi() {
    // A quarter of the outer half, and a patch of the inner, saddle-shaped
    // half across u = ±π and v = ±π.
    for (u, v) in [
        ([0., FRAC_PI_2], [0., FRAC_PI_2]),
        ([0.75 * PI, 1.25 * PI], [0.75 * PI, 1.25 * PI]),
    ] {
        let mut f = F::default();
        let (b, length) = rect(&mut f, TORUS, u, v, false);
        let surf = TORUS.surface(&mut f);
        let face = f.face(&[b], surf, true);
        mesh_ok(&f, face, TORUS, TORUS.area(u[1] - u[0], v), length);
    }
}

#[test]
fn a_full_torus_with_seam_edges_both_ways() {
    // OCCT's form: the outer equator and the meridian at u = 0, both
    // through (4, 0, 0), each twice.
    let mut f = F::default();
    let v = f.vertex([4., 0., 0.]);
    let eq = TORUS.parallel(&mut f, 0.);
    let eq = f.edge(v, v, eq);
    let mer = TORUS.meridian(&mut f, 0.);
    let mer = f.edge(v, v, mer);
    let surf = TORUS.surface(&mut f);
    let b = f.bound(&[(eq, true), (mer, true), (eq, false), (mer, false)]);
    let face = f.face(&[b], surf, true);
    mesh_ok(&f, face, TORUS, 4. * PI * PI * 3., 0.);
}

#[test]
fn torus_bands_around_the_axis_without_a_seam_edge() {
    // Outside, and inside across v = π, where the second loop's raw v is a
    // turn below the first's; inside with holes across u = ±π and v = ±π.
    for v in [[-FRAC_PI_3, FRAC_PI_3], [2. * FRAC_PI_3, 4. * FRAC_PI_3]] {
        let rings = TORUS.length(TAU, v[0]) + TORUS.length(TAU, v[1]);
        let mut f = F::default();
        let face = band(&mut f, TORUS, v, &[], true);
        mesh_ok(&f, face, TORUS, TORUS.area(TAU, v), rings);
    }
    let v = [FRAC_PI_2, 1.5 * PI];
    let rings = TORUS.length(TAU, v[0]) + TORUS.length(TAU, v[1]);
    let mut f = F::default();
    let (hs, area, length) = holes(&mut f, TORUS, PI);
    let face = band(&mut f, TORUS, v, &hs, true);
    mesh_ok(&f, face, TORUS, TORUS.area(TAU, v) - area, rings + length);
}

#[test]
fn a_torus_elbow_with_and_without_a_seam_edge() {
    // u from 0 to π/2, all of v: two meridians (an elbow's ends), cut by a
    // virtual seam in v; then by a seam edge, the outer equator's arc.
    let mut f = F::default();
    let (p0, p1) = (TORUS.at(0., 0.), TORUS.at(FRAC_PI_2, 0.));
    let (v0, v1) = (f.vertex(p0), f.vertex(p1));
    let (c0, c1) = (
        TORUS.meridian(&mut f, 0.),
        TORUS.meridian(&mut f, FRAC_PI_2),
    );
    let (m0, m1) = (f.edge(v0, v0, c0), f.edge(v1, v1, c1));
    let surf = TORUS.surface(&mut f);
    let (b0, b1) = (f.bound(&[(m0, false)]), f.bound(&[(m1, true)]));
    let area = FRAC_PI_2 * TAU * 3.;
    for bounds in [[b0, b1], [b1, b0]] {
        let face = f.face(&bounds, surf, true);
        mesh_ok(&f, face, TORUS, area, 2. * TAU);
    }
    let eq = TORUS.parallel(&mut f, 0.);
    let arc = f.edge(v0, v1, eq);
    let b = f.bound(&[(arc, true), (m1, true), (arc, false), (m0, false)]);
    let face = f.face(&[b], surf, true);
    mesh_ok(&f, face, TORUS, area, 2. * TAU);
}

#[test]
fn normals_and_winding_in_all_four_senses_on_spheres_and_tori() {
    for same_sense in [true, false] {
        for reversed in [false, true] {
            let outward = if same_sense == reversed { -1. } else { 1. };
            for (s, v) in [
                (SPHERE, [-FRAC_PI_4, FRAC_PI_3]),
                (TORUS, [2. * FRAC_PI_3, 4. * FRAC_PI_3]),
            ] {
                let mut f = F::default();
                let face = band(&mut f, s, v, &[], same_sense);
                let (g, p, m) = run_with(&f, face, tol(), reversed);
                let rings = s.length(TAU, v[0]) + s.length(TAU, v[1]);
                let area = s.area(TAU, v);
                check(&g, &p, face, &m.unwrap(), &s.exact(), area, rings, outward);
            }
        }
    }
}

/// A closed degree-1 B-spline through `s`'s points at (u, v) in `uv`, the
/// first repeated last: a polyline on the surface.
fn polygon_on(f: &mut F, s: Rev, uv: &[[f64; 2]]) -> u32 {
    let mut refs: Vec<String> = uv
        .iter()
        .map(|&[u, v]| format!("#{}", f.pt(s.at(u, v))))
        .collect();
    refs.push(refs[0].clone());
    let n = uv.len();
    let mults: Vec<String> = (0..=n)
        .map(|k| if k == 0 || k == n { "2" } else { "1" }.to_string())
        .collect();
    let knots: Vec<String> = (0..=n).map(|k| num(k as f64)).collect();
    let bs = f.add(&format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',1,({}),.UNSPECIFIED.,.T.,.F.,({}),({}),.UNSPECIFIED.)",
        refs.join(","),
        mults.join(","),
        knots.join(",")
    ));
    let v = f.vertex(s.at(uv[0][0], uv[0][1]));
    f.edge(v, v, bs)
}

fn vertex_loop(f: &mut F, p: [f64; 3]) -> u32 {
    let v = f.vertex(p);
    let lp = f.add(&format!("VERTEX_LOOP('',#{v})"));
    f.add(&format!("FACE_BOUND('',#{lp},.T.)"))
}

fn routes(f: &F, face: u32, why: &'static str) {
    assert_eq!(
        run_with(f, face, tol(), false).2.unwrap_err(),
        reason(why),
        "{why}"
    );
}

#[test]
fn degenerate_tori_route() {
    // A spindle torus, and DEGENERATE_TOROIDAL_SURFACE.
    let mut f = F::default();
    let b = ring(&mut f, TORUS, 0., true);
    let ax = f.ax([0.; 3], [0., 0., 1.], [1., 0., 0.]);
    for record in [
        "TOROIDAL_SURFACE('',#{ax},1.,1.5)",
        "DEGENERATE_TOROIDAL_SURFACE('',#{ax},1.,1.5,.T.)",
    ] {
        let s = f.add(&record.replace("{ax}", &ax.to_string()));
        let face = f.face(&[b], s, true);
        routes(&f, face, "surface:degenerate torus");
    }
}

#[test]
fn vertex_loops_no_rule_settles_route() {
    // A full sphere bounded by a VERTEX_LOOP at each pole, ABC's form (a
    // design question), and a cap whose VERTEX_LOOP is the other pole.
    let mut f = F::default();
    let sphere = SPHERE.surface(&mut f);
    let (n, s) = (
        vertex_loop(&mut f, [0., 0., 1.]),
        vertex_loop(&mut f, [0., 0., -1.]),
    );
    let face = f.face(&[n, s], sphere, true);
    routes(&f, face, "loop:pole");
    let cap = ring(&mut f, SPHERE, FRAC_PI_6, true);
    let face = f.face(&[cap, s], sphere, true);
    routes(&f, face, "loop:pole");
    // A torus bounded by a VERTEX_LOOP alone, at a point no pole.
    let torus = TORUS.surface(&mut f);
    let lone = vertex_loop(&mut f, [4., 0., 0.]);
    let face = f.face(&[lone], torus, true);
    routes(&f, face, "loop:pole");
}

#[test]
fn torus_loops_no_seam_resolves_route() {
    // One parallel of a torus alone, and two loops that each wrap both
    // ways (a (1, 1) curve and its translate, opposite).
    let mut f = F::default();
    let torus = TORUS.surface(&mut f);
    let b = ring(&mut f, TORUS, 0., true);
    let face = f.face(&[b], torus, true);
    routes(&f, face, "loop:seam-unresolved");
    let knot = |f: &mut F, dv: f64, sense: bool| {
        let uv: Vec<[f64; 2]> = (0..256)
            .map(|k| {
                let t = TAU * f64::from(k) / 256.;
                [t, t + dv]
            })
            .collect();
        let e = polygon_on(f, TORUS, &uv);
        f.bound(&[(e, sense)])
    };
    let (k0, k1) = (knot(&mut f, 0., true), knot(&mut f, PI, false));
    let face = f.face(&[k0, k1], torus, true);
    routes(&f, face, "loop:seam-unresolved");
}

#[test]
fn a_sphere_band_off_its_sphere_routes() {
    // A band of the unit sphere on a sphere of radius 1.001.
    let mut f = F::default();
    let wide = f.surface("SPHERICAL_SURFACE", [0.; 3], "1.001");
    let (lo, hi) = (
        ring(&mut f, SPHERE, 0., true),
        ring(&mut f, SPHERE, 0.5, false),
    );
    let face = f.face(&[lo, hi], wide, true);
    routes(&f, face, "curve:off-surface");
}

#[test]
fn a_secant_triangle_on_a_sphere_routes() {
    // A triangle of lines between points of the sphere: its chords sag far
    // past the chord bound, and no point can bring them in.
    let mut f = F::default();
    let sphere = SPHERE.surface(&mut f);
    let pts = [SPHERE.at(0., 0.), SPHERE.at(0.5, 0.), SPHERE.at(0., 0.5)];
    let v: Vec<u32> = pts.iter().map(|&q| f.vertex(q)).collect();
    let e: Vec<u32> = (0..3)
        .map(|k| f.line(v[k], v[(k + 1) % 3], pts[k], pts[(k + 1) % 3]))
        .collect();
    let b = f.bound(&[(e[0], true), (e[1], true), (e[2], true)]);
    let face = f.face(&[b], sphere, true);
    routes(&f, face, "rs-fail:deflection");
}

#[test]
fn a_tiny_deflection_routes_before_any_point_is_triangulated() {
    // A band of a sphere of radius 20 at d = 1e-6 mm, and one of a torus of
    // radii 300 and 100 at 2e-6 mm: their meshes need millions of points,
    // past MAX_STEINER,
    // counted from their areas before the circles' tens of thousands of
    // points go into the triangulation (which takes the time: they lie on
    // one line in (u, v)). At d no larger than the uncertainty (1e-7 mm),
    // no triangle passes, which routes before anything too.
    let big = Rev { big: 0., m: 20. };
    for (s, d, why) in [
        (big, 1e-6, "too many points"),
        (Rev { big: 300., m: 100. }, 2e-6, "too many points"),
        (big, 1e-7, "deflection below uncertainty"),
        (SPHERE, 1e-9, "deflection below uncertainty"),
    ] {
        let mut f = F::default();
        let face = band(&mut f, s, [0., 0.5], &[], true);
        let tiny = Tolerance::from_mm(d, 0.3).unwrap();
        let g = f.graph();
        let p = Polylines::build(&g, g.of_type("EDGE_CURVE"), 1., tiny);
        crate::mesh::face::INSERTED.with(|n| n.set(0));
        let m = mesh(&g, node(&g, face), &p, CTX, tiny, false);
        assert_eq!(m.unwrap_err(), reason(why), "{d}");
        assert_eq!(
            crate::mesh::face::INSERTED.with(std::cell::Cell::get),
            0,
            "{d}"
        );
    }
}

#[test]
fn a_band_within_the_cap_still_meshes() {
    // The count is a lower bound: a band whose mesh fits is not routed.
    let mut f = F::default();
    let face = band(&mut f, SPHERE, [0., 0.5], &[], true);
    let fine = Tolerance::from_mm(1e-4, 0.3).unwrap();
    let (g, p, m) = run_with(&f, face, fine, false);
    let m = m.unwrap();
    check_within(
        &g,
        &p,
        face,
        &m,
        &SPHERE.exact(),
        [
            SPHERE.area(TAU, [0., 0.5]),
            SPHERE.length(TAU, 0.) + SPHERE.length(TAU, 0.5),
            1.,
        ],
        fine,
    );
}

/// The largest distance from `s` over an order-`n` barycentric grid of the
/// triangle `p`: at most its true deviation.
fn sampled(s: &Surface, p: [[f64; 3]; 3], n: u32) -> f64 {
    let mut worst = 0f64;
    for i in 0..=n {
        for j in 0..=n - i {
            let k = n - i - j;
            let q = [0, 1, 2].map(|c| {
                (f64::from(i) * p[0][c] + f64::from(j) * p[1][c] + f64::from(k) * p[2][c])
                    / f64::from(n)
            });
            let w = sub(q, s.c);
            let rho = dot(w, s.x).hypot(dot(w, s.y));
            let dist = match s.shape {
                Elementary::Torus(m) => ((rho - s.r).hypot(dot(w, s.z)) - m).abs(),
                _ => (dot(w, w).sqrt() - s.r).abs(),
            };
            worst = worst.max(dist);
        }
    }
    worst
}

fn surface(shape: Elementary, r: f64) -> Surface {
    Surface {
        c: [0.; 3],
        x: [1., 0., 0.],
        y: [0., 1., 0.],
        z: [0., 0., 1.],
        r,
        shape,
        unc: 0.,
    }
}

#[test]
fn the_deviation_bound_holds_and_is_tight() {
    // Triangles of every shape at every place on both surfaces: the bound
    // is never below a dense sample of the true deviation, and on the sphere
    // it is that deviation (the circumcentre's, or a side's midpoint's).
    let cases: [(Elementary, f64, [f64; 2]); 3] = [
        (Elementary::Sphere, 1., [0., 0.]),
        (Elementary::Torus(1.), 3., [0., 0.]),
        (Elementary::Torus(1.), 3., [0., PI]),
    ];
    for (shape, r, [u0, v0]) in cases {
        let s = surface(shape, r);
        let mut n = 0;
        for (du, dv) in [(0.2, 0.), (0., 0.2), (0.2, 0.2), (0.3, -0.1), (0.05, 0.3)] {
            for apex in [[0.5, 0.5], [0., 1.], [1., 0.3], [0.5, -0.5], [0.1, 0.05]] {
                let uv = [
                    [u0, v0],
                    [u0 + du, v0 + dv],
                    [u0 + apex[0] * 0.2, v0 + apex[1] * 0.2],
                ];
                let p = uv.map(|[u, v]| s.at([u, v]));
                if to_triangle(s.c, p) == 0. || cross(sub(p[1], p[0]), sub(p[2], p[0])) == [0.; 3] {
                    continue;
                }
                let us = uv.map(|q| q[0]);
                let span = us.iter().fold(f64::MIN, |a, &b| a.max(b))
                    - us.iter().fold(f64::MAX, |a, &b| a.min(b));
                let (bound, worst) = (s.sag(p, span), sampled(&s, p, 64));
                assert!(
                    bound >= worst * (1. - 1e-9),
                    "{shape:?} at {uv:?}: {bound} < {worst}"
                );
                if shape == Elementary::Sphere {
                    assert!(bound <= worst * 1.01, "{uv:?}: {bound} > {worst}");
                }
                n += 1;
            }
        }
        assert!(n >= 20, "{n} triangles");
    }
}

#[test]
fn the_chord_bound_is_the_equilateral_worst_case() {
    // On a sphere of radius R, the equilateral triangle whose sides each sag
    // exactly d deviates by the chord bound, at its circumcentre (ADR §2.6).
    for (r, d) in [(1., 1e-3), (10., 0.05), (2., 0.4)] {
        let s = surface(Elementary::Sphere, r);
        let half = (2. * r * d - d * d).sqrt();
        let side = 2. * half;
        // Its vertices on the circle of radius side/√3 about the pole.
        let rc = side / 3f64.sqrt();
        let v = (rc / r).acos();
        let p = [0., 1., 2.].map(|k| s.at([TAU * k / 3., v]));
        let sides = [0, 1, 2].map(|k| {
            let e = sub(p[(k + 1) % 3], p[k]);
            dot(e, e).sqrt()
        });
        assert!(sides.iter().all(|&l| (l - side).abs() < 1e-12 * r));
        let deepest = r - to_triangle(s.c, p);
        assert!((s.chord_bound(d) - deepest).abs() <= 1e-12 * r, "{r} {d}");
        assert!((chord_bound(r, d) - deepest).abs() <= 1e-12 * r);
        assert!(deepest > 4. / 3. * d && deepest < 4. / 3. * d * (1. + d / r));
    }
    // On a torus, its least radius of curvature: the minor one, or the
    // inner equator's.
    for m in [1., 2.] {
        let b = surface(Elementary::Torus(m), 3.).chord_bound(1e-3);
        assert!((b - chord_bound(1., 1e-3)).abs() <= 1e-15, "{m}");
    }
    // Developable surfaces keep d.
    assert_eq!(surface(Elementary::Cylinder, 1.).chord_bound(1e-3), 1e-3);
}

#[test]
fn only_a_triangle_on_a_boundary_chord_takes_the_chord_bound() {
    // The unit square in (u, v) and its centre, four triangles each on one
    // side: on a chord, but for the side that is a virtual seam's.
    let sq = |cut: bool| -> Vec<Vertex> {
        [[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
            .iter()
            .enumerate()
            .map(|(k, &uv)| Vertex {
                ep: None,
                p: [uv[0], uv[1], 0.],
                uv,
                pole: false,
                cut: cut && k == 0,
            })
            .collect()
    };
    for cut in [false, true] {
        let mut t = triangulate(&[sq(cut)], true).unwrap();
        let mut budget = 1;
        t.steiner(&[[0.5, 0.5]], |q| [q[0], q[1], 0.], &mut budget)
            .unwrap();
        let (tris, chord) = (t.triangles(), t.on_chord());
        assert_eq!(tris.len(), 4);
        for (tr, on) in tris.iter().zip(chord) {
            // The seam's side is the one from vertex 0 to vertex 1.
            let seam = tr.contains(&0) && tr.contains(&1);
            assert_eq!(on, !(cut && seam), "{tr:?}, cut {cut}");
        }
    }
    // And `within` applies it: a sag between d and the chord bound passes
    // on a chord only.
    let s = surface(Elementary::Sphere, 1.);
    let tol = tol();
    let d = tol.linear();
    let half = (2. * d - d * d).sqrt();
    let rc = 2. * half / 3f64.sqrt();
    let v = (rc).acos();
    let uv: Vec<[f64; 2]> = [0., 1., 2.]
        .iter()
        .map(|k| [TAU * k / 3. / 1., v])
        .collect();
    let mut m = FaceMesh::default();
    for &q in &uv {
        m.push(s.at(q));
    }
    let n: Vec<[f64; 3]> = uv.iter().map(|&q| s.normal(q)).collect();
    let t = [0, 1, 2];
    assert!(s.within(&m, (&uv, &n), t, true, tol));
    assert!(!s.within(&m, (&uv, &n), t, false, tol));
}

#[test]
fn a_fold_at_a_pole_is_found() {
    // The north pole at u = 0 and two points of the meridian at u = −0.02:
    // nearly in that meridian's plane, turned against the pole's normal
    // whichever way it is wound; a fan triangle from the pole is no fold.
    let s = surface(Elementary::Sphere, 1.);
    let uv = [[0., FRAC_PI_2], [-0.02, 1.5], [-0.02, 1.4], [0.02, 1.5]];
    let mut m = FaceMesh::default();
    for &q in &uv {
        m.push(s.at(q));
    }
    let n: Vec<[f64; 3]> = uv.iter().map(|&q| s.normal(q)).collect();
    let pole = [true, false, false, false];
    for flip in [false, true] {
        assert!(
            fold(&m, &n, &pole, [0, 2, 1], flip, 1e-7)
                || fold(&m, &n, &pole, [0, 1, 2], flip, 1e-7)
        );
    }
    // The fan triangle (pole, u = −0.02, u = 0.02), wound counter-clockwise
    // in (u, v), and as the mesh writes it when flipped.
    assert!(!fold(&m, &n, &pole, [0, 1, 3], false, 1e-7));
    assert!(!fold(&m, &n, &pole, [0, 3, 1], true, 1e-7));
    // A triangle no higher than the uncertainty is a segment within it: the
    // first fold, under an uncertainty above its height, is none.
    let tall = |t: [u32; 3]| {
        let [a, b, c] = t.map(|i| m.point(i as usize));
        let x = cross(sub(b, a), sub(c, a));
        let longest = [sub(b, a), sub(c, a), sub(c, b)]
            .map(|e| dot(e, e).sqrt())
            .into_iter()
            .fold(0., f64::max);
        dot(x, x).sqrt() / longest
    };
    for t in [[0, 2, 1], [0, 1, 2]] {
        let h = tall(t);
        assert!(
            !fold(&m, &n, &pole, t, false, 1.01 * h) && !fold(&m, &n, &pole, t, true, 1.01 * h)
        );
    }
}

/// The mesh's 3-D area.
fn mesh_area(m: &FaceMesh) -> f64 {
    m.triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| m.point(i as usize));
            let x = cross(sub(b, a), sub(c, a));
            dot(x, x).sqrt() / 2.
        })
        .sum()
}

/// `∫ f(x, g(x)) dx` over one turn of the closed polygon `pts` (x, g), by
/// Simpson's rule on each segment: its own interpolation, exactly.
fn along(pts: &[[f64; 2]], f: impl Fn(f64, f64) -> f64) -> f64 {
    let n = pts.len();
    let mut sum = 0.;
    for i in 0..n {
        let (p, mut q) = (pts[i], pts[(i + 1) % n]);
        if i + 1 == n {
            q[0] += TAU * (p[0] - pts[0][0]).signum();
        }
        let at = |t: f64| f(p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1]));
        let k = 16;
        let h = 1. / f64::from(k);
        let s: f64 = (0..=k)
            .map(|j| {
                let w = if j == 0 || j == k {
                    1.
                } else if j % 2 == 1 {
                    4.
                } else {
                    2.
                };
                w * at(f64::from(j) * h)
            })
            .sum();
        sum += s * h / 3. * (q[0] - p[0]);
    }
    sum.abs()
}

/// Thin torus bands whose two loops slope, sampled at different points, so
/// a point of one nearest another's in k sits beside it in the other
/// direction by more than the band is wide: around the axis (`k` = 0, the
/// loops `v = c + s·sin u`) or around the tube (an elbow, `u = c + s·sin
/// v`). Every start placement and both bound orders mesh, with their area.
fn slanted_bands(k: usize) {
    let tol = Tolerance::from_mm(0.05, 0.3).unwrap();
    // B, a sample of the other loop nearest A in k, sits up to s·π/n =
    // 0.052 beside A's crossing, more than the band's width w.
    let (n, s, w, c) = (60, 1., 0.03, 0.3);
    let at = |x: f64, y: f64| if k == 0 { [x, y] } else { [y, x] };
    // The loops' (x, y): x along the wrap, y across it.
    let curve = |off: f64, phase: f64| -> Vec<[f64; 2]> {
        (0..n)
            .map(|i| {
                let x = TAU * (f64::from(i) + phase) / f64::from(n);
                [x, c + off + s * x.sin()]
            })
            .collect()
    };
    let Rev { big, m } = TORUS;
    let element = |x: f64, y: f64| {
        let [_, v] = at(x, y);
        if k == 0 {
            // ∫ from 0 to v of m·(big + m·cos v) dv.
            m * (big * v + m * v.sin())
        } else {
            y * m * (big + m * v.cos())
        }
    };
    let mut bad = Vec::new();
    for phase in [0.25, 0.5] {
        let (lo, hi) = (curve(0., 0.), curve(w, phase));
        let area = along(&hi, element) - along(&lo, element);
        for start in 0..n {
            for hi_first in [false, true] {
                let mut f = F::default();
                let rot = |l: &[[f64; 2]], up: bool| {
                    let mut l: Vec<[f64; 2]> = l.to_vec();
                    l.rotate_left(start as usize);
                    if !up {
                        l.reverse();
                    }
                    l.into_iter().map(|[x, y]| at(x, y)).collect::<Vec<_>>()
                };
                // The face is left of each: +u then −u around the axis;
                // around the tube, −v at the lower u, +v at the upper.
                let (lo_uv, hi_uv) = (rot(&lo, k == 0), rot(&hi, k == 1));
                let length: f64 = [&lo_uv, &hi_uv]
                    .iter()
                    .flat_map(|l| {
                        (0..l.len()).map(|i| {
                            let (p, q) = (l[i], l[(i + 1) % l.len()]);
                            let e = sub(TORUS.at(q[0], q[1]), TORUS.at(p[0], p[1]));
                            dot(e, e).sqrt()
                        })
                    })
                    .sum();
                let (el, eh) = (
                    polygon_on(&mut f, TORUS, &lo_uv),
                    polygon_on(&mut f, TORUS, &hi_uv),
                );
                let (bl, bh) = (f.bound(&[(el, true)]), f.bound(&[(eh, true)]));
                let surf = TORUS.surface(&mut f);
                let bounds = if hi_first { [bh, bl] } else { [bl, bh] };
                let face = f.face(&bounds, surf, true);
                let (g, p, m) = run_with(&f, face, tol, false);
                let slack = area
                    * ((1. + chord_bound(1., tol.linear())).powi(2) / tol.angular().cos() - 1.)
                    + tol.linear() * length;
                match m {
                    Ok(m) if (mesh_area(&m) - area).abs() <= slack => {
                        check_within(&g, &p, face, &m, &TORUS.exact(), [area, length, 1.], tol);
                    }
                    Ok(m) => bad.push(format!(
                        "phase {phase} start {start} hi first {hi_first}: area {} for {area}",
                        mesh_area(&m)
                    )),
                    Err(e) => bad.push(format!("phase {phase} start {start}: {e:?}")),
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of {}: {bad:#?}", bad.len(), 4 * n);
}

#[test]
fn thin_slanted_torus_bands_around_the_axis_mesh_as_bands() {
    slanted_bands(0);
}

#[test]
fn thin_slanted_torus_elbows_mesh_as_bands() {
    slanted_bands(1);
}

#[test]
fn a_full_sphere_with_its_seam_at_any_angle() {
    // Up the seam to the north pole and back down it: about each pole a
    // whole turn, whatever rounding leaves of the u at either side.
    let mut bad = Vec::new();
    for k in 0..200 {
        let a = TAU * (f64::from(k) + 0.37) / 200. - PI;
        let mut f = F::default();
        let (vs, vn) = (f.vertex([0., 0., -1.]), f.vertex([0., 0., 1.]));
        let c = SPHERE.meridian(&mut f, a);
        let seam = f.edge(vs, vn, c);
        let surf = SPHERE.surface(&mut f);
        let b = f.bound(&[(seam, true), (seam, false)]);
        let face = f.face(&[b], surf, true);
        let coarse = Tolerance::from_mm(0.01, 0.3).unwrap();
        match run_with(&f, face, coarse, false).2 {
            Ok(m) if (mesh_area(&m) - 4. * PI).abs() <= 4. * PI * 0.05 => {}
            Ok(m) => bad.push(format!("{a}: area {}", mesh_area(&m))),
            Err(e) => bad.push(format!("{a}: {e:?}")),
        }
    }
    assert!(bad.is_empty(), "{} of 200: {bad:#?}", bad.len());
}

/// The octant u ∈ [0, π/2] above the equator, its corner at the north
/// pole a partial turn; its loop reversed and the face's `same_sense` .F.
/// when not `same_sense`.
fn octant(same_sense: bool) {
    let mut f = F::default();
    let (v0, v1, vn) = (
        f.vertex([1., 0., 0.]),
        f.vertex([0., 1., 0.]),
        f.vertex([0., 0., 1.]),
    );
    let eq = SPHERE.parallel(&mut f, 0.);
    let eq = f.edge(v0, v1, eq);
    let (m0, m1) = (
        SPHERE.meridian(&mut f, 0.),
        SPHERE.meridian(&mut f, FRAC_PI_2),
    );
    let (m0, m1) = (f.edge(v0, vn, m0), f.edge(v1, vn, m1));
    let b = if same_sense {
        f.bound(&[(eq, true), (m1, true), (m0, false)])
    } else {
        f.bound(&[(m0, true), (m1, false), (eq, false)])
    };
    let surf = SPHERE.surface(&mut f);
    let face = f.face(&[b], surf, same_sense);
    let (g, p, m) = run(&f, face);
    let out = if same_sense { 1. } else { -1. };
    check(
        &g,
        &p,
        face,
        &m,
        &SPHERE.exact(),
        FRAC_PI_2,
        PI / 2. + PI,
        out,
    );
}

#[test]
fn an_octant_turns_a_quarter_about_its_pole() {
    octant(true);
}

#[test]
fn an_octant_against_the_sphere_s_sense() {
    octant(false);
}

/// The hemisphere x > 0 as one loop: up the meridian u = π/2 and down
/// u = −π/2, through both poles inside its one edge, a degree-1 B-spline;
/// its points at the poles when `at_poles`, else every point a third of a
/// step off them, so its segments there pass the axis.
fn through_poles(at_poles: bool) -> (F, u32) {
    let n = 96;
    let off = if at_poles { 0. } else { 1. / 3. };
    let mut uv = Vec::new();
    for (u, dir) in [(FRAC_PI_2, 1.), (-FRAC_PI_2, -1.)] {
        for i in 0..n {
            let v = dir * (-FRAC_PI_2 + PI * (f64::from(i) + off) / f64::from(n));
            uv.push([u, v]);
        }
    }
    let first = uv.iter().position(|q| q[1].abs() < 0.1).unwrap();
    uv.rotate_left(first);
    let mut f = F::default();
    let e = polygon_on(&mut f, SPHERE, &uv);
    let b = f.bound(&[(e, true)]);
    let surf = SPHERE.surface(&mut f);
    let face = f.face(&[b], surf, true);
    (f, face)
}

#[test]
fn a_loop_through_both_poles_at_its_points_meshes() {
    let (f, face) = through_poles(true);
    let m = run(&f, face).2;
    assert!(
        (mesh_area(&m) - TAU).abs() <= TAU * 0.01,
        "{}",
        mesh_area(&m)
    );
    // The hemisphere x > 0: walked up at y > 0 and down at y < 0, the loop
    // turns counter-clockwise seen from +x, outside.
    assert!(m.x.iter().all(|&x| x >= -1e-12));
    assert!(m.x.iter().any(|&x| x > 0.5));
}

#[test]
fn a_loop_through_a_pole_between_its_points_routes() {
    let (f, face) = through_poles(false);
    routes(&f, face, "loop:through pole");
}

#[test]
fn a_torus_domain_covering_more_than_once_routes() {
    // The check itself (module docs): a band, the whole of (u, v) once (and
    // in rounding), either way round, pass; a turn too large by a thin
    // band's width, by a hair or by a whole turn routes.
    let at = |u: f64, v: f64| Vertex {
        ep: None,
        p: [0.; 3],
        uv: [u, v],
        pole: false,
        cut: false,
    };
    let rect = |h: f64, ccw: bool| {
        let mut lp = vec![at(0., 0.), at(TAU, 0.), at(TAU, h), at(0., h)];
        if !ccw {
            lp.reverse();
        }
        lp
    };
    for ccw in [true, false] {
        for h in [0.3, TAU, TAU * (1. + 1e-12), TAU * (1. - 1e-12)] {
            assert!(at_most_once(&rect(h, ccw)).is_ok(), "{h}");
        }
        for h in [TAU + 0.03, TAU + 1e-6, 2. * TAU] {
            assert_eq!(
                at_most_once(&rect(h, ccw)).unwrap_err(),
                reason("loop:seam-unresolved"),
                "{h}"
            );
        }
    }
}

/// The whole torus `s` cut along its parallel at `v0`, the one edge both
/// its bounds use, from its vertex at `u0`.
fn cut_along_a_ring(s: Rev, u0: f64, v0: f64, same_sense: bool) -> (F, u32) {
    let mut f = F::default();
    let o = [0., 0., s.m * v0.sin()];
    let c = f.circle(
        o,
        [0., 0., 1.],
        [u0.cos(), u0.sin(), 0.],
        s.big + s.m * v0.cos(),
    );
    let p = f.vertex(s.at(u0, v0));
    let e = f.edge(p, p, c);
    let (a, b) = (f.bound(&[(e, true)]), f.bound(&[(e, false)]));
    let surf = s.surface(&mut f);
    let face = f.face(&[a, b], surf, same_sense);
    (f, face)
}

#[test]
fn a_whole_torus_cut_along_one_ring_meshes_at_every_placement() {
    // Its domain covers (u, v)'s 4π² exactly, so rounding alone would
    // decide a check at 4π²: it meshes, the whole torus, at every ring,
    // start and sense (module docs).
    let tol = Tolerance::from_mm(0.02, 0.3).unwrap();
    let whole = TORUS.area(TAU, [0., TAU]);
    for same_sense in [true, false] {
        for i in 0..12 {
            let v0 = -PI + TAU * (f64::from(i) + 0.25) / 12.;
            for j in 0..6 {
                let u0 = TAU * f64::from(j) / 6. + 0.1;
                let (f, face) = cut_along_a_ring(TORUS, u0, v0, same_sense);
                let (_, _, m) = run_with(&f, face, tol, false);
                let m = m.unwrap_or_else(|e| panic!("v0 {v0}, u0 {u0}, {same_sense}: {e:?}"));
                let length = 2. * TORUS.length(TAU, v0);
                let slack = whole
                    * ((1. + chord_bound(1., tol.linear())).powi(2) / tol.angular().cos() - 1.)
                    + tol.linear() * length;
                assert!(
                    (mesh_area(&m) - whole).abs() <= slack,
                    "v0 {v0}, u0 {u0}, {same_sense}: area {} of {whole}",
                    mesh_area(&m)
                );
                // Outward as the face's sense says, at every vertex.
                let sign = if same_sense { 1. } else { -1. };
                for k in 0..m.x.len() {
                    let (q, n) = ([m.x[k], m.y[k], m.z[k]], [m.nx[k], m.ny[k], m.nz[k]]);
                    let out = (TORUS.exact().normal)(q);
                    assert!(sign * dot(n, out) > 0.99, "v0 {v0}, u0 {u0}, {same_sense}");
                }
            }
        }
    }
}

#[test]
fn the_count_holds_near_the_cap() {
    // Bands of a sphere (radius 20) and a torus (radii 300 and 100) at the
    // d where the count, written here apart from the mesher's (module
    // docs), is 1.7 and 2.3 times MAX_STEINER: the first passes it and
    // stops (`test: counted`), the second routes, both before any point is
    // triangulated. A count twice too high routes the first, half as high
    // passes the second.
    let cap = MAX_STEINER as f64;
    for s in [Rev { big: 0., m: 20. }, Rev { big: 300., m: 100. }] {
        let need = |d: f64| {
            let rb = if s.big == 0. {
                s.m
            } else {
                s.m.min(s.big - s.m)
            };
            let b = chord_bound(rb, d);
            let triangles = if s.big == 0. {
                s.area(TAU, [0., 0.5]) / (0.75 * 3f64.sqrt() * (2. * s.m * b - b * b))
            } else {
                let span = |r: f64| 2. * (1. - b / r).acos();
                TAU * 0.5 / (span(s.big - s.m) * 2. * span(s.m) / 2.)
            };
            triangles / 2. - 1.
        };
        for (times, why) in [(1.7, "test: counted"), (2.3, "too many points")] {
            let (mut lo, mut hi) = (1e-9f64, 1f64);
            for _ in 0..200 {
                let mid = (lo * hi).sqrt();
                if need(mid) > times * cap {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let mut f = F::default();
            let face = band(&mut f, s, [0., 0.5], &[], true);
            let fine = Tolerance::from_mm(hi, 0.3).unwrap();
            let g = f.graph();
            let p = Polylines::build(&g, g.of_type("EDGE_CURVE"), 1., fine);
            crate::mesh::face::INSERTED.with(|n| n.set(0));
            COUNT_ONLY.with(|c| c.set(true));
            let m = mesh(&g, node(&g, face), &p, CTX, fine, false);
            COUNT_ONLY.with(|c| c.set(false));
            assert_eq!(m.unwrap_err(), reason(why), "{} at d {hi}", s.big);
            assert_eq!(
                crate::mesh::face::INSERTED.with(std::cell::Cell::get),
                0,
                "{} at d {hi}",
                s.big
            );
        }
    }
}
