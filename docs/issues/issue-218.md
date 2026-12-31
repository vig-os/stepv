---
type: issue
state: closed
created: 2026-12-31T02:39:26Z
updated: 2026-12-31T04:11:42Z
author: gerchowl
author_url: https://github.com/gerchowl
url: https://github.com/vig-os/stepv/issues/218
comments: 0
labels: bug
assignees: none
milestone: none
projects: none
parent: none
children: none
synced: 2026-12-31T09:08:35.351Z
---

# [Issue 218]: [bug(deps): serde_json 1.0.151 has three RustSec advisories and fails cargo deny](https://github.com/vig-os/stepv/issues/218)

`cargo deny check advisories` fails on `main` and on every PR since 2026-12-06, which stops the Kernel (ubuntu) job before its corpus gates. `Cargo.lock` pins `serde_json` 1.0.151:

| Advisory | What | Patched |
|---|---|---|
| RUSTSEC-2026-0649 | `RawValue` deserialized from a `Map` skips JSON validation | 1.0.157 |
| RUSTSEC-2026-0650 | parsing untrusted input into `Value` can overflow the stack | 1.0.157 |
| RUSTSEC-2026-0659 | undefined behaviour with `bool` map keys | 1.0.156 |

stepv's own Rust code does not use `RawValue` or maps with `bool` keys (searched `origin/main`). Whether a dependency turns on `raw_value` still has to be checked for 0650.

**Fix:** `cargo update -p serde_json` to 1.0.157 or later, lockfile only. No ignore entry in `deny.toml`.

**Done when**
- [ ] `cargo deny check advisories` exits 0
- [ ] the PR says whether `raw_value` is enabled in our dependency tree
- [ ] CHANGELOG has a Security entry

