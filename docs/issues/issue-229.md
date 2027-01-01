---
type: issue
state: open
created: 2026-12-31T12:03:29Z
updated: 2026-12-31T12:03:30Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/229
comments: 0
labels: bug
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2027-01-01T09:32:04.685Z
---

# [Issue 229]: [OCCT reads a sphere face with edges on the seam as its complement (HEAD_BACK shows a ball, not a bowl)](https://github.com/vig-os/stepv/issues/229)

**What happens:** stepv shows `tests/fixtures/occt-import-js/cax-if/s1-c5-214/HEAD_BACK.stp`, an open bowl with a 1 mm wall, as a closed ball. OCCT 7.9.3 reads face #314 (a quarter of a 60 mm sphere, between both poles) as the rest of its sphere. The run reports `status: ok`, so nothing warns the user.

**Evidence** (`stepv --topology`, main at d52517b). Only the reference direction of #314's `SPHERICAL_SURFACE` (`DIRECTION` #246) was changed, which leaves the shape identical:

| Reference direction | #314 area | Part volume |
|---|---|---|
| 180 deg (as in the file) | 34,438.8 mm2 | 880,933 mm3 |
| 179, 181, 0, 90, 135, 225 deg | 10,789.4 mm2 | 23,604 mm3 |

The exact area derived from the file is 10,788.8 mm2, and the Rust mesher (#222) gives 10,788.7. OCCT's reading also overlaps face #243.

**When it happens:** the sphere's seam (u = 0) runs along two of the face's own edges, and the face starts at u = 0. Putting the seam on #243's edges, where the face ends at u = 2*pi, does not trigger it. Likely cause: OCCT assigns the seam-side edges to u = 2*pi instead of 0. That is inferred from behaviour, not confirmed.

**Scope:** faces the Rust mesher handles are no longer affected once it is wired in (#146). Faces still routed to OCCT are. Options: turn the reference direction of affected spheres before import, detect faces that overlap on one sphere and report them, or a fix in OCCT itself (by an upstream report; never by reading its source, ADR section 4).

**Done when:** no corpus file shows this silently: it is either correct or reported.

