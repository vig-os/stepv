---
type: issue
state: open
created: 2026-11-08T23:56:40Z
updated: 2026-11-28T13:26:41Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/145
comments: 1
labels: feature
assignees: none
milestone: MVP: graph core
projects: none
parent: none
children: none
synced: 2026-11-29T10:04:30.916Z
---

# [Issue 145]: [graph-core M3: Cylinder, cone, sphere, torus](https://github.com/vig-os/stepv/issues/145)

Slice **M3** of ADR-0001 (`docs/adr/0001-graph-core.md` §6), milestone "MVP: graph core". The design is decided in the ADR; implement it as written, or report a design question.

## Scope
Closed-form (u, v) inversion after the on-surface check, u unwrapped on periodic surfaces, seams, poles, Steiner grid at the deflection step

## Acceptance
Fixture solids (full and partial cylinders, cones to the apex, spheres with poles, tori, a cylinder–cylinder intersection with B-spline edges) mesh watertight (every interior edge used by exactly two triangles); area within the deflection's bound of the topology's area

## Test
`nix develop -c cargo test mesh::analytic`

## Depends on
M2 (merge order per ADR §6).

## Process
- At most ~400 product lines; over that, split.
- MVP first (owner, 2026-11-08): hardening findings become `chore` issues, not fix rounds.
- Host rules v3 apply: one heavy job at a time; JOBS=2.

Refs: #115
---

# [Comment #1]() by [gerchowl]()

_Posted on November 28, 2026 at 01:26 PM_

Downstream use case from nerdmachines/ee (PCB toolkit): **via barrels** are cylinders spanning the stackup. ee needs cylinder surface meshes for 3D field extraction (nerdmachines/ee#21) and for the CAD/BREP layer (nerdmachines/ee#22). If it helps M3 move faster, ee could contribute the cylinder case. Context: ee spike `docs/spike/ee22-stepv-mesher.md` on branch `spike/22-stepv-mesher`.

