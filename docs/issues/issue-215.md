---
type: issue
state: open
created: 2026-11-28T13:26:39Z
updated: 2026-11-28T13:26:39Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/215
comments: 0
labels: none
assignees: none
milestone: none
projects: none
parent: none
children: none
synced: 2026-11-29T10:04:29.648Z
---

# [Issue 215]: [mesh::plane: library API to mesh faces from primitive loops (no STEP graph required)](https://github.com/vig-os/stepv/issues/215)

## Ask
A library API that meshes planar faces from **primitive loops**, without requiring a STEP `Graph`/`Node`:

```rust
mesh::plane::from_loops(outer: &[Edge], holes: &[Vec<Edge>], ctx: &MeshCtx) -> FaceMesh
```

`Edge` covers line, circular arc and B-spline segments, which are the edge kinds M1a/M1b already support.

## Why
[nerdmachines/ee](https://github.com/nerdmachines/ee), a PCB toolkit, wants to mesh per-layer copper and free space. That is planar faces with thousands of holes: tracks as capsules, pads, plane zones with thermal reliefs and antipads, and the board outline with its cutouts. This is exactly the case where stepv's M2 is strong. The stepv changelog reports a 2×2,499-hole plate meshed in 0.11 s / 45 MB, against OCCT's 7.7 s / 4.2 GB.

The geometry is produced in memory from a board model. Today a consumer would have to author STEP-21 text just to reach `mesh::plane::mesh`.

## Acceptance
- Loops in, `FaceMesh` out, with the same CDT and constraint invariants as M2 (edges first; constraints are never split).
- Deterministic output for identical input.
- A test that meshes a face with holes built purely in code, with no STEP file.

Context: ee spike `docs/spike/ee22-stepv-mesher.md` on nerdmachines/ee branch `spike/22-stepv-mesher`.

