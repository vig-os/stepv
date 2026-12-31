---
type: issue
state: open
created: 2026-12-31T02:50:04Z
updated: 2026-12-31T02:50:04Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/220
comments: 0
labels: chore
assignees: none
milestone: Hardening: graph core
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:34.901Z
---

# [Issue 220]: [chore(test): record the occt-patch wire reference for aarch64-linux](https://github.com/vig-os/stepv/issues/220)

`nix build .#checks.aarch64-linux.nextest` fails on `origin/main` + #219 with 362 passed, 1 failed, 48 cancelled by fail-fast:

`occt_patch::fix_self_intersect_wire_matches_unpatched_occt` needs `tests/occt-patch/wires-aarch64-linux.txt`. Only `aarch64-darwin` and `x86_64-linux` have a recorded reference.

CI has no aarch64-linux job, so nothing there breaks. But agents test on the aarch64-linux Nix builder, and there the suite can never go green, and fail-fast hides the tests after this one.

**Fix:** record the reference for aarch64-linux from **unpatched** nixpkgs OCCT 7.9.3, the way the other two were (provenance in `flake.nix`, check `occt-patch-reference`), and commit it. Don't skip the test on this platform and don't record it from the patched build.

**Done when**
- [ ] `checks.aarch64-linux.occt-patch-reference` and `checks.aarch64-linux.nextest` pass on the builder

