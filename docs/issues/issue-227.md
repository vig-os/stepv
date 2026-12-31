---
type: issue
state: open
created: 2026-12-31T06:35:08Z
updated: 2026-12-31T06:35:08Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/227
comments: 0
labels: chore
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:32.233Z
---

# [Issue 227]: [chore(mesh): Steiner points near boundary chords fold on spheres and tori (#222)](https://github.com/vig-os/stepv/issues/227)

On a doubly curved surface the image of a straight (u, v) segment is no geodesic, so a boundary edge's 3-D chord strays tangentially from its (u, v) image, by up to the chord's sag (all of it where the edge's curvature lies in the tangent plane, as a torus parallel at the tube's top does). A Steiner point nearer the chord in (u, v) than that lies on the chord's far side in 3-D, and its triangle turns against the surface's normals: a fold, which M3b routes (`rs-fail:degenerate triangle`).

#222 keeps grid points half a step from the boundary, which removed most such folds in its slanted-band tests, but centroid refinement still lands points near chords: 33 of 715 sphere and torus faces in nist-pmi and occt-import-js route this way (round 2, sandbox golden), most on tori (e.g. nist_stc_10_asme1_ap242-e2.stp, nist_ctc_05).

Acceptance: refinement keeps its points out of each chord's stray band (or splits the bad triangle elsewhere), the share routed for it falls, and a fixture with a parallel at a torus' top or bottom meshes.

Refs: #212
