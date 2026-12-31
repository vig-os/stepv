---
type: issue
state: open
created: 2026-12-31T03:33:35Z
updated: 2026-12-31T03:33:35Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/221
comments: 0
labels: chore
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:34.481Z
---

# [Issue 221]: [chore(mesh): M3a loop-branch nits (#214 review)](https://github.com/vig-os/stepv/issues/221)

Nits from the final review of #214 (M3a, commit f0540b6). None gives a wrong mesh, a crash or a coverage loss.

- [ ] **Tests:** in `a_hole_sharing_b_meshes_whatever_the_rounding`, whole turns alone already pass, so the snap to the boundary's (u, v) isn't guarded separately.
- [ ] **Tests:** the `touch` routes in `branch`, and a loop whose vertices are all shared with the boundary, have no test.
- [ ] **Docs, "≤ 3 translates"** (`branch` doc, ADR §2.6 cost bullet): false for a partial helical face spanning many turns; the cost there is L·m·(span/2π).
- [ ] **Docs, "as the triangulation would"** (`branch` doc, ADR): a point with the boundary's (u, v) but other 3-D bits routes `rs-fail:cdt-touching`, where the CDT would say `rs-fail:coincident`.
- [ ] **Docs, "crosses a seam copy either way"** (`branch` doc, ADR): not if a hole shares both A and B and surrounds a seam with no interior points; that routes `rs-fail:orientation`.

Refs: #145, #214

