---
type: issue
state: open
created: 2026-12-31T05:47:33Z
updated: 2026-12-31T05:47:33Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/223
comments: 0
labels: chore
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:34.052Z
---

# [Issue 223]: [chore(mesh): a tighter torus deviation bound on the inner, saddle half (#222)](https://github.com/vig-os/stepv/issues/223)

M3b (#222) checks every torus triangle against the window-and-meridian bound of ADR-0001 §2.6 ("The deviation bounds the mesher checks"). It is exact to second order on the outer half, where both curvatures have one sign. On the inner, saddle half it is loose by up to the difference of the two parts, so a triangle that meets B may be refined, or route `rs-fail:deflection`, rather than pass a tighter bound.

Acceptance: an upper bound on the inner half that is exact to second order (or a measured share of inner-half torus faces refined or routed for this reason, showing it doesn't matter), with a test that it still bounds the exact deviation.

Refs: #212
