---
type: issue
state: open
created: 2026-12-30T23:06:50Z
updated: 2026-12-30T23:06:50Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/217
comments: 0
labels: chore
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:35.760Z
---

# [Issue 217]: [chore(mesh): tighten the curved-face golden (#214 review)](https://github.com/vig-os/stepv/issues/217)

From the fresh review of PR #214 (M3a, #145), deferred under the MVP rule:

- The area slack for curved faces is 1 − cos 20° ≈ 6% plus d·L (worst seen 3.7%). A filled hole smaller than about 6% of the face would pass. Compare the exact (u, v) area instead of the facet area.
- The by-value fallback has the same slack and sorts by `bound` alone.
- The golden's premise, that facet normals stay within a, is never checked: `within` tests vertex normals only.
- Curved normals are not compared with OCCT's.
- The golden checks area only. Add a watertightness check on the corpus faces.

Refs: #145
