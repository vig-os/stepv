---
type: issue
state: open
created: 2026-12-31T05:54:40Z
updated: 2026-12-31T05:54:40Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/225
comments: 0
labels: feature
assignees: none
milestone: Coverage: Rust meshing
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:33.151Z
---

# [Issue 225]: [feat(mesh): spheres and tori bounded by VERTEX_LOOPs mesh in Rust](https://github.com/vig-os/stepv/issues/225)

Split from #212 (M3b). These faces route to OCCT today with `loop:pole`. They are valid STEP and should mesh in Rust once coverage work starts.

| Face | ABC (300 files) |
|---|---|
| Full sphere bounded by a `VERTEX_LOOP` at each pole | 29, plus 38 with holes |
| Torus bounded only by a `VERTEX_LOOP` at a regular point | 6 |
| Torus with a `VERTEX_LOOP` beside edge loops | 192 |

A full torus with no edge loop is among them. The first step is a decision in ADR-0001 §2.6 on what such a loop bounds and where the domain is cut. A cut at a loop-free u or v (and both, for the full torus) adds no point to any edge.

**Decided for the MVP (architect, 2026-12-31):** routing is right; it is counted and has a reason.

Refs: #212, #115

