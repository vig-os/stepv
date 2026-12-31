---
type: issue
state: open
created: 2026-12-31T06:35:07Z
updated: 2026-12-31T06:35:07Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/226
comments: 0
labels: feature
assignees: none
milestone: Coverage: Rust meshing
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:32.674Z
---

# [Issue 226]: [feat(mesh): sphere loops through a pole inside an edge mesh in Rust (#222)](https://github.com/vig-os/stepv/issues/226)

M3b round 2 (#222) routes a sphere face whose loop passes a pole between two polyline points (`loop:through pole`): u jumps by π there, and rounding would pick the side. A loop with a polyline point at the pole (within the uncertainty) already meshes through M3a's pole crossing.

Corpus (edges passing a pole not at a vertex; an upper bound on what routes, since some polylines have a point there): ABC 48 of 1,256 sphere faces, Ultimaker 14 of 356, nist-pmi and occt-import-js 1 of 349.

Proposal: M1 flattens an edge that passes a sphere's pole with a point at the pole (on the edge's shared polyline, so both faces stay watertight), for every sphere the edge lies on; the face then crosses it as a pole vertex.

Acceptance: such faces mesh watertight with their area within the bound; the routed count above falls to 0 in the CI corpus.

Refs: #212
