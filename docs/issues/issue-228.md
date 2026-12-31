---
type: issue
state: open
created: 2026-12-31T06:35:10Z
updated: 2026-12-31T06:35:10Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/228
comments: 0
labels: chore
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:31.733Z
---

# [Issue 228]: [chore(mesh): spade's CDT takes seconds on loops whose points are collinear in (u, v) (#222)](https://github.com/vig-os/stepv/issues/228)

Inserting a circle's points into spade's triangulation, when they lie on one line in (u, v) (a parallel of a sphere or torus, a cylinder's circle), takes about 21 s for two circles of 7,000 points each (#222 round 2, measured with timing prints in `mesh_uv`). #222 routes faces whose mesh certainly needs more points than the cap before the triangulation, so they no longer pay it, but a face within the cap with many collinear boundary points still does.

Acceptance: insert the boundary points in an order that avoids the degenerate collinear phase (e.g. alternate loops, or a few non-collinear points first), with a test that counts the work or bounds it, not wall-clock.

Refs: #212
