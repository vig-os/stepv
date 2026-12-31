---
type: issue
state: open
created: 2026-12-31T05:47:34Z
updated: 2026-12-31T06:49:14Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/224
comments: 0
labels: chore
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:33.585Z
---

# [Issue 224]: [chore(mesh): a sphere band at d = 1e-9 mm takes minutes before it routes too many points (#222)](https://github.com/vig-os/stepv/issues/224)

In M3b (#222) a unit-sphere band between v = 0 and v = 0.5 at d = 1e-9 mm ran for more than 240 s (nextest's terminate-after) before it routed. The grid is counted against `MAX_STEINER` before any point is made, so the time goes before that check: the edge polylines (up to `MAX_SEGMENTS` points per circle) and their constraint triangulation, or the steps between. The cause is not located. The test now uses 1e-7 mm (18 s on aarch64-darwin, the debug test profile).

Acceptance: locate the time; a face whose grid or boundary would exceed the cap routes in well under a second (a bound on the expected point count from the loops' lengths and d, before the CDT), with the 1e-9 mm case as a test.

Refs: #212
