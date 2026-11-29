---
type: issue
state: open
created: 2026-11-28T13:26:40Z
updated: 2026-11-28T13:26:40Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/216
comments: 0
labels: none
assignees: none
milestone: none
projects: none
parent: none
children: none
synced: 2026-11-29T10:04:29.206Z
---

# [Issue 216]: [mesh::plane: exact integer-coordinate CDT option (i64 input, exact predicates)](https://github.com/vig-os/stepv/issues/216)

## Ask
An **exact integer-coordinate mode** for planar CDT: coordinates as `i64` (for example nanometres) with exact predicates. Orientation fits in `i128`. In-circle and squared-distance tests need wider integers or a certified filter with an exact fallback.

## Why
- **ee (PCB)** stores geometry as `i64` nm (|x| ≤ 2³¹ nm) and requires exact predicates (nerdmachines/ee#27). A spike found that `i128` is not enough for squared-distance numerators: an interior point–segment case reaches cross² = 2¹²⁸.
- **stepv itself:** #210 shows the ABC `00000046` case routing about 20 % of planar faces because the declared uncertainty is below f64 rounding. An exact or integer path removes that ambiguity for faces that are planar by construction.
- Note: integer nm values up to 2³¹ are exactly representable in f64, and `spade`'s robust predicates are exact for exact f64 inputs. An integer front end over the existing CDT may therefore be enough for orientation and in-circle. That needs a proof plus a test, not an assumption.

## Acceptance
- Integer input loops mesh with every predicate decision exact. Each predicate's bound is documented, and tested at max-magnitude coordinates.
- Out-of-range input is refused, never clamped.
- Deterministic output.

Context: nerdmachines/ee#27 and ee spike `docs/spike/ee22-stepv-mesher.md` (branch `spike/22-stepv-mesher`).

