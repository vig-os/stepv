# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- **The Rust mesher, M3b: sphere and torus faces** ([#212](https://github.com/vig-os/stepv/issues/212), ADR-0001 §2.6):
  - `stepv::mesh::analytic::mesh` also meshes `SPHERICAL_SURFACE` and `TOROIDAL_SURFACE` faces:
    closed-form inversion, the sphere's poles as pole lines, a torus periodic in u and v (seam edges and
    the virtual seam in either direction, holes moved into the domain's branch in both), a Steiner grid
    at the circle step of each curved direction, centred in the domain, then centroid refinement
  - Interior triangles are held to d and triangles on a boundary chord to the chord bound
    `R − √(R² − (4/3)·(2Rd − d²))` ≈ 4/3·d (the worst case, proven exactly on a sphere and to second
    order on a torus), each checked against a proven upper bound on its deviation (exact on the
    sphere); folds route `rs-fail:degenerate triangle`
  - Spindle and `DEGENERATE_TOROIDAL_SURFACE` tori route `surface:degenerate torus`; a torus loop
    around the tube alone, loops wrapping both ways and `VERTEX_LOOP`s that are no pole route, as do a
    loop through a sphere's pole between two of its points (`loop:through pole`), a deflection no
    larger than the uncertainty, and a face whose mesh certainly needs more points than the cap,
    counted from its area before anything is triangulated
    ([#224](https://github.com/vig-os/stepv/issues/224))
  - The golden (`tests/mesh_faces.rs`) compares sphere and torus faces with OCCT's areas too, and
    every face it counts can fail: its whole slack is under half its area, else it is compared at a
    finer d, else listed by name with its reason. Its mesh at the file's d is always checked, a finer
    d only adds to it, and its reference area is always OCCT's, never the mesh's own
- **The Rust mesher, M3a: cylinder and cone faces** ([#145](https://github.com/vig-os/stepv/issues/145), ADR-0001 §2.6):
  - `stepv::mesh::analytic::mesh` meshes an `ADVANCED_FACE` on a `CYLINDRICAL_SURFACE` or
    `CONICAL_SURFACE`: closed-form (u, v) inversion after the on-surface check, u unwrapped along each
    loop, seam edges as the two sides of the cut, the cone's apex as a pole line, exact per-vertex
    normals; every triangle checked against d and a, refined at its centroid where it isn't (no grid
    rows along the straight rulings, which would fold at the apex)
  - Bands with no seam edge (two circles, or a circle and a `VERTEX_LOOP` apex: the corpus norm) are
    cut by a virtual seam that adds no point on any edge, so neighbouring faces stay watertight; a seam
    across a hole routes `loop:seam-crosses`
  - `stepv::mesh::face` holds what planar and curved faces share: `Context`, `FaceMesh` (now with
    per-vertex normals), `Route`, the boundary walk, the CDT, the flood and the orientation check
  - The golden is now `tests/mesh_faces.rs`: cylinder and cone faces match OCCT's areas within the
    deflection's bound, planar faces as before; spheres and tori are M3b
    ([#212](https://github.com/vig-os/stepv/issues/212))

- **The Rust mesher, M2: planar faces with holes** ([#144](https://github.com/vig-os/stepv/issues/144), ADR-0001 §2.6):
  - `stepv::mesh::plane::mesh` meshes an `ADVANCED_FACE` on a `PLANE`, its outer loop and any number of
    holes, with `spade`'s constrained Delaunay triangulation (2.15.1, MIT OR Apache-2.0): the vertices
    are exactly the shared edge polylines' points, so neighbouring faces meet watertight
  - A flood from the outside, toggled by the constraints, keeps the face (no outer loop needed); every
    loop is checked against the face's topological normal; normals are exact
  - Crossing or touching constraints, open, degenerate or self-touching loops, points off the plane and
    routed edges route the face with a reason; nothing is split, moved or added
  - Each planar face's area equals OCCT's within 1e-6 relative (plus the exact chord-to-curve areas)
    on `tests/data`, nist-pmi and occt-import-js, checked in CI; ABC `00000046`'s plate (two faces
    with 2,499 holes each) meshes in 0.11 s and 45 MB (OCCT: 7.7 s, 4.2 GB)
- **The Rust mesher, M1b: B-spline edge polylines** ([#143](https://github.com/vig-os/stepv/issues/143), ADR-0001 §2.6):
  - `stepv::mesh::Polylines` also flattens `B_SPLINE_CURVE_WITH_KNOTS` edges (rational or not, simple
    or complex, directly or through a `SURFACE_CURVE`/`SEAM_CURVE`): de Boor blossoms and de Casteljau
    halving until every span's control points lie within d of its chord and its legs turn by at most
    a/2, so consecutive chords turn by at most a (§2.6, amended)
  - C0 knots and a closed curve's seam are exact polyline points where the turn bound is exempt;
    malformed curves, vertices off the curve and vanishing tangents are routed with a reason
  - The OCCT golden compares B-spline edges too and fails on a file it can't compare; Ultimaker's
    edges are now 99.9% meshed in Rust (96,476 of 96,561) in about 580 ms on one thread
- **The Rust mesher, M1a: edge polylines** ([#142](https://github.com/vig-os/stepv/issues/142), ADR-0001 §2.6):
  - `stepv::mesh::Polylines` turns every `LINE`, `CIRCLE` and `ELLIPSE` edge (directly or through a
    `SURFACE_CURVE`/`SEAM_CURVE`) into one polyline from its start vertex to its end vertex, shared
    by every face that uses it; a face walks it in its oriented edge's direction
  - Every chord within d and every turn within a, with §2.6's clamped circle count and the ellipse
    bound `√(8d/A)`; other curves are routed with a reason
  - Within d of OCCT's edge polylines, and OCCT's within 2·d of them, on `tests/data`, nist-pmi and occt-import-js,
    checked in CI; Ultimaker's 80,500 analytic edges take about 270 ms on one thread
- **The graph core, G5: `stepv graph`** ([#137](https://github.com/vig-os/stepv/issues/137), ADR-0001 §2.4):
  - `stepv graph summary|census|tree|query <input>` prints the file's own graph as one JSON value,
    without the kernel: the header, units, census and model box; the census by type and part; a
    page of the occurrence tree (`--depth`, `--offset`, `--limit`, `"next"`); and jq filters
    (`jaq`) over a lazy view (`summary`, `census`, `products`, `tree`, `entity($id)`, `refs($id)`,
    `referrers($id)`)
  - Text from the file is `{"untrusted": "…"}`: always in `summary`, `census` and `tree`, and in
    `query`'s output unless the filter unwraps it on purpose
  - `--timings` reports each phase on stderr. A filter that doesn't parse exits 2 with the
    position on stderr; `env` and `halt` are refused
  - Nothing bounds a filter's work yet (#187): deep recursion aborts the process (SIGABRT), and
    collecting a walk over a file's reference cycle never ends
- **The graph core, G7: colours from the graph** ([#141](https://github.com/vig-os/stepv/issues/141), ADR-0001 §2.2):
  - The graph reads the STEP style chain itself: each product's colour and each face's, with face
    overrides, overriding styles, `COLOUR_RGB` and pre-defined colours, every surface side, and
    styles held in a presentation representation or not
  - Equal to OCCT's XCAF colours on every leaf of the corpus, and checked in CI on nist-pmi and
    occt-import-js; a colour XCAF gives that the graph doesn't is a test failure
- **The graph core, G6c: primitive fits** ([#140](https://github.com/vig-os/stepv/issues/140), ADR-0001 §2.8):
  - A leaf whose faces are all on one axis (coaxial cylinders, cones and tori, and perpendicular
    planes) or one centre (spheres and planes) is drawn as a fitted cylinder or sphere instead of
    its box, when that drawn shape is smaller than the box. Like the box, the fit contains the
    leaf's exact geometry: it is inflated by the context's uncertainty and the axes' disagreement,
    and refused when they disagree by more than 10× the uncertainty
  - Fits are drawn circumscribed (a prism, a polyhedron), translucent with a wireframe, through the
    placeholder pipelines. The status line counts boxes and fits together ("graph: 3 parts, 3
    shown as placeholders")
- **The graph core, G6b: meshes replace placeholders** ([#139](https://github.com/vig-os/stepv/issues/139), ADR-0001 §3):
  - No placeholder outlives the scene. Each leaf's mesh replaces its box; a leaf the kernel has no
    geometry for loses its box too, and the status line counts it ("graph: 3 parts, 1 without
    geometry")
  - When the kernel's tree has another leaf count than the graph's (a multi-file assembly whose
    part files the graph doesn't read), the kernel's tree wins: no box maps, every one is dropped,
    and the status line says so ("…; the kernel's tree has 5 parts: 3 placeholders dropped")
  - The outline artifact's `boxes` is filled, one per leaf from the graph, by a complete run of a
    STEP file when every leaf has a box and the trees have the same leaf count; otherwise it stays
    absent (#66)
- **The graph core, G6a: the viewer opens on the graph** ([#138](https://github.com/vig-os/stepv/issues/138), ADR-0001 §2.7, §2.8):
  - `stepv view` reads a STEP file's graph in-process, beside the kernel's run, and shows its
    tree and a box placeholder per leaf before the mesh arrives. On Ultimaker 3 the first frame of
    placeholders comes 0.85–0.89 s after opening, against §2.7's 1.5 s
  - Placeholders are translucent wireframe boxes with pipelines of their own, never the shaded
    pipeline's. A leaf without a box gets no placeholder and is counted in the status line
    ("graph: 1,234 parts, 12 without a box")
  - When the scene arrives, each leaf's mesh replaces its box, joined by leaf number through the
    kernel's topology tree (`topology::parts_per_leaf`)
  - A file the graph refuses opens as before, with `graph refused: <reason>` in the status line
- **The graph core, G4: conservative boxes** ([#136](https://github.com/vig-os/stepv/issues/136), ADR-0001 §2.3):
  - `graph::bounds` gives a box in mm for every face, shell, solid, product, leaf and the model,
    without OCCT. Boxes follow §2.3's per-type table, the 8-corner rule for every change of frame,
    and one post-order pass over the product DAG. A box contains the exact geometry, or it is
    `Unknown` with a reason: an unsupported type, a non-positive B-spline weight, or a non-finite
    coordinate, radius, unit or placement. A node above an `Unknown` child is `Unknown` too. A
    `GEOMETRIC_SET`'s surfaces count, since OCCT makes them faces; its curves and points, like
    other wireframe, don't
  - Checked against the exact geometry as the kernel triangulates it: on the local corpus (390
    files with Ultimaker 3), every mesh node, face edge polyline point and B-rep vertex of 2,787
    products (9.66 M points) lies inside its product's box. CI runs the check on nist-pmi and
    occt-import-js. OCCT's own box is reported, not gated: its `BndLib` boxes conic arcs at
    `r / cos(π/8)`, about 8.2% past the exact shape
  - Structure + boxes take 0.76 s on Ultimaker, against §2.7's 0.5 s (#177); the stress assembly
    takes 0.25 s
- **The graph core, G3b: placements in mm** ([#135](https://github.com/vig-os/stepv/issues/135), ADR-0001 §2.2):
  - Each instance's `placement` follows OCCT's change of coordinates,
    `S_mm(item_child)⁻¹ · S_mm(item_parent)`, with each item scaled to mm by its own
    representation's unit, swapped items corrected, and the inverse when the relationship reverses
    the NAUO; `occurrences` compose them into model placements. `mapped_placement` does the same
    for a `MAPPED_ITEM`. Anything else is `Unplaced` with a reason, never the identity
  - Every leaf's placement equals `--topology`'s `PlacedPart::transform` within 1e-9 on the corpus
    files with instances and on Ultimaker 3, and on fixtures of an inch sub-assembly in a mm
    assembly, a reversed relationship and a non-commuting pair
- **The graph core, G3a: the product structure as a DAG** ([#135](https://github.com/vig-os/stepv/issues/135), ADR-0001 §2.2, §2.4):
  - `graph::structure` resolves products and their instances (NAUOs) into a DAG in
    O(products + instances), without OCCT: OCCT's roots, children and order, which products are
    shown, both naming rules, and leaf counts. A cycle refuses it. `leaf_path` and `leaf_of` map
    leaf numbers to paths without expanding; `occurrences` and `tree` expand lazily under the
    outline's caps (depth 60, a million nodes) and fail with its errors
  - `TextRef` is an owned pointer to a string argument, resolved by `Graph::text`, so a
    `Structure` holds no borrow of the graph
  - On the local corpus (390 files with Ultimaker 3) the tree, its names and its leaf numbers equal
    `occt::outline`'s. `structure()` takes 0.04 s on Ultimaker and on the 221 MB stress assembly.
    Placements in mm come with G3b
- **The graph core, G2: references, lazy arguments, complex parts and the census** ([#134](https://github.com/vig-os/stepv/issues/134), ADR-0001 §2.1, §2.4):
  - The scan builds the forward CSR: `Graph::refs` lists a node's references across all its parts
    in record order, each resolved per reference as OCCT's reader does when an `#id` is duplicated
    ([#149](https://github.com/vig-os/stepv/issues/149)). Dangling references are listed by
    `Graph::dangling` and don't refuse the file
  - `Graph::args` and `Graph::args_of(n, part)` parse one entity's (or one complex part's)
    parameters on demand into borrowed `Value`s, with file text as `Untrusted` and nesting capped
    at 64; `is_a`, `parts` and `of_type` match complex parts; `referrers` builds the reverse CSR on
    first use; `census` counts by type and by part
  - `examples/graph_census.rs` measures the Rust fast path's reach on the corpus, written to
    `docs/adr/0001-census.md`: 87.0% of faces analytic, 100.0% of edges MVP curves, 70.9% of shape
    representations in scope, and 39 B of heap per entity with `referrers`
- **The graph core, G1: a Part 21 scanner and entity table** ([#133](https://github.com/vig-os/stepv/issues/133), ADR-0001 §2.1):
  - `stepv::graph::Graph` maps a STEP file and scans it once, without OCCT, into one row per
    entity instance: its `#id`, its interned type (a complex instance as its sorted part types)
    and its parameters' byte span, with a dense or sorted `#id` lookup. References and parsed
    arguments come with G2
  - A file it can't read (a truncation, an unterminated string or record, a missing `ENDSEC`,
    not Part 21, or edition 3's `REFERENCE`, `@n` and `<…>`) is refused with the byte offset.
    Edition 3's `ANCHOR` and `SIGNATURE` sections are skipped and `DATA` parameters recorded
  - A duplicated `#id` keeps every record, and `Graph::resolve` names the definition OCCT's
    reader does: the nearest before the referring record, else the nearest after it
  - Ultimaker 3 scans in 0.19 s and the 221 MB stress assembly in 0.32 s (warm), at 22 B of
    heap per entity. `examples/graph_scan.rs` measures it
- **Header strings drop line breaks** ([#133](https://github.com/vig-os/stepv/issues/133)): a
  CR or LF inside a Part 21 string isn't part of its value, so `--info` no longer shows one
- **`stepv-cap`: the kernel memory cap for launches outside the CLI** ([#83](https://github.com/vig-os/stepv/issues/83), 83a part i):
  - `stepv-cap --memory-mb N [--label NAME] [--report-json PATH] -- CMD...` runs `CMD` in its
    own process group, held to the CLI's cap: the footprint of `CMD` and its descendants by
    parent chain, summed, sampled every 5 ms. A process that is reparented or leaves the
    group escapes the cap ([#128](https://github.com/vig-os/stepv/issues/128))
  - Past the cap, it kills the group and exits 86, with one line on stderr naming the label,
    the cap and the peak. Otherwise it exits as `CMD` did, by code or by signal. 125–127 are
    its own failures. Only `--report-json`'s `over_cap` tells the cap's 86 from a `CMD` that
    exits 86. `--report-json` writes the peak footprint and the wall time
  - The CLI's sampler moved into `stepv::cap`, and the CLI uses it there unchanged
- **macOS: the Quick Look extensions run the kernel out of process** ([#64](https://github.com/vig-os/stepv/issues/64), part 2):
  - Both extensions hand the file to their supervisor service and link no kernel and no OCCT
  - The preview shows the header at once, then the assembly tree and the progress, then the
    scene. Quick Look is told it is ready as soon as the tree is up (or on the mesh or a
    failure, when there is no tree), and at the latest after 20 s
  - Deadlines: 15 s for a thumbnail (Quick Look's ~20 s watchdog), 120 s for a preview's run.
    A file past them keeps its icon or says why
  - A cancelled or stuck preview no longer leaves its memory in the extension: the kernel is
    killed and its memory is freed
- **macOS: the supervisor service bounds how many kernels run at once** ([#64](https://github.com/vig-os/stepv/issues/64), PR 2a):
  - At most clamp(RAM / (4 × 4096 MB), 1, cores) kernels per service, so about a quarter of
    the memory each. Further requests wait in order. Their deadline counts from when they were
    asked, and one that expires while waiting never starts a kernel
- **macOS: an XPC supervisor service runs the kernel in each Quick Look extension** ([#64](https://github.com/vig-os/stepv/issues/64), part 1):
  - Each extension embeds `StepvSupervisor.xpc` with its own sandboxed `stepv-occt` and OCCT
    `Frameworks`. The service runs the kernel as its child on the file's descriptor, forwards
    the outline and progress, and returns the summary and mesh
  - It kills the kernel on cancel, at a deadline, or past a memory cap (resident size: the
    sandbox hides the footprint). Both bounds are required, and malformed requests are refused
    unrun. The next run starts at once, and concurrent runs are independent
  - `stepv-occt --lifeline N`: the kernel exits as soon as its caller's end of pipe N closes, so
    a killed service takes its kernel with it. Meshes a killed service left behind are swept
    when the next one starts
  - The Swift reader of the kernel's event frames has the same bounds as the Rust one
  - `just ql-e2e` (`scripts/ql-e2e/`) runs both extensions through Quick Look itself, and probes
    the service. `scripts/test-macos.sh` probes the service and checks its signing
  - The app grows from 57 to 174 MB
    ([#101](https://github.com/vig-os/stepv/issues/101))
- **The kernel reads a file its caller opened** ([#91](https://github.com/vig-os/stepv/issues/91),
  for Quick Look's sandboxed service, [#64](https://github.com/vig-os/stepv/issues/64)):
  - `stepv-occt /dev/fd/N --format step|iges|brep` reads inherited descriptor N from its start.
    The path is not resolved, and the sandbox grants that descriptor alone, nothing by path
  - `--format` is required with a descriptor and overrides the extension for a path. A missing
    or unknown format, or a descriptor that cannot seek, fails with cause `environment`
  - Rust: `occt::Input` and `occt::Format`; `occt::run`, `run_streaming` and `outline` take an
    `Input::Fd` as well as a path
  - C ABI: `stepv_occt_run_stream`, `stepv_occt_outline` and `stepv_occt_serve` take a `format`
    argument (NULL: by extension)
  - A multi-file assembly's part files cannot be reached from a descriptor: they are reported
    missing ([#92](https://github.com/vig-os/stepv/issues/92))
- **A failed viewer run keeps the tree, and says why** ([#89](https://github.com/vig-os/stepv/issues/89), closing [#63](https://github.com/vig-os/stepv/issues/63)):
  when `stepv view`'s run times out, passes the memory cap, crashes, fails, or ends without a
  summary, the window stays open on the assembly tree with the reason, in the CLI's own words
  ("timeout: wall-clock cap exceeded", "failed: … (cause: input)"), instead of closing. The
  software viewer (#90) still opens no window then
- **The viewer opens on the outline** ([#85](https://github.com/vig-os/stepv/issues/85)):
  `stepv view` opens its window at once, on the assembly tree (from a cached outline artifact
  before the kernel starts, then from the run) and the run's progress, and swaps in the model
  when the run is done. Closing the window before then stops the kernel: status `cancelled`,
  exit 0, with a `message` field saying so (not an `error`). The software viewer (`--software`, or no usable GPU) still waits for the run (#90)
- **Progress on a terminal, and the viewer leaves the outline too** ([#63](https://github.com/vig-os/stepv/issues/63), part 1):
  - When stderr is a terminal, `stepv` shows one line of progress there, redrawn in place:
    the part count once the outline arrives (at once from a cached outline artifact), then
    `transferring` and `meshing` percentages. The line is erased when the run ends (an
    interrupted stepv leaves its last state there). Nothing
    changes when stderr is not a terminal, and stdout's JSON line is the same either way
  - `stepv view` writes the outline artifact as cached CLI runs do, so a viewer whose kernel is
    killed after the outline leaves the tree for the next preview. `--no-cache` writes none
  - `stepv view` without a window session (over ssh, in a build sandbox) fails at once, before
    the kernel, with `"no window session: …"` and the reason, instead of after the whole run, or
    with no report at all where macOS aborts a sessionless window
- **Atomic, versioned cache entries** ([#62](https://github.com/vig-os/stepv/issues/62)):
  an entry is either whole and current or ignored
  - Entries carry a format version and a checksum; a truncated, corrupt or old-version entry is
    a miss and is regenerated. Existing caches are regenerated once
  - Every write is a `.part` file, `fsync`ed and renamed, then the directory `fsync`ed;
    concurrent writers of one key never tear an entry, and stale `.part` files are swept
  - Failures cached before this (raw `.fail` files) are ignored and regenerated
- **Only complete results, and only failures of the file, are cached** ([#62](https://github.com/vig-os/stepv/issues/62)):
  the kernel's summary says why a run failed in `cause` (`input` or `environment`), and only a
  failure of the input itself is remembered. Timeouts, memory caps, crashes, unreadable inputs,
  unwritable outputs and missing part files no longer are. Neither is a kernel exit without a summary, or a
  multi-file assembly drawn without some of its parts
- **An outline artifact, left as soon as the outline arrives** ([#62](https://github.com/vig-os/stepv/issues/62)):
  cached runs are streamed and write `cache::OutlineArtifact` (`<key>.outline.json`: the file's
  header and assembly tree, and the model's box once a run completes), so a run killed after
  the outline still leaves something a preview can show at once. Read it with
  `cache::load_outline`. A run keys the artifact and its output on the file as it was before the
  run read it, so a file saved mid-run gets nothing from that run. Per-part boxes follow in #66
- **A time budget for healing each face** ([#51](https://github.com/vig-os/stepv/issues/51)):
  a file written without p-curves (SolidWorks writes none) has the reader rebuild every edge's
  2D curve on each face by projection, and on a few faces that is very slow. The kernel now heals
  faces one at a time with a clock on each, `STEPV_OCCT_FACE_BUDGET_MS` (default 2000). A face
  past it is left unhealed and drawn as its outline (Missing), and the summary counts it in
  `faces_over_budget`. On the Ultimaker 3 assembly four ribbon faces go over: the run takes
  42 s instead of 101 s (transfer 34 s instead of 92 s), with all 523 parts still
  named and coloured
  - stepv registers its own `FixShape` operator ahead of OCCT's, set up from the same reader
    parameters; outside the budget it heals as before
  - The recovery ladder's ShapeFix rung has the same budget
  - The run lists the faces it gave up on (`unhealed_faces`), and the viewer's measurement
    server replays exactly that list (`STEPV_OCCT_UNHEALED`), so both number faces alike
- **Streamed runs: the outline, then progress, then the summary** ([#54](https://github.com/vig-os/stepv/issues/54)):
  `stepv-occt --stream` writes a run's events to stdout as frames in place of its one JSON line.
  A STEP file's outline arrives once the file is parsed, from the same parse the run uses; then
  progress through the transfer and the meshing; then the summary. On the Ultimaker 3 assembly
  the tree arrives at 4.3 s of 101 s
  - In Rust as `occt::run_streaming`, which hands each `occt::Event` to the caller as it arrives.
    A run killed partway keeps what arrived and has no summary; a stream that breaks the frame
    contract has no summary either, and an exit 0 or 3 without one is reported as an error
    ("the kernel exited without a summary"), not a crash
  - In the C API as `stepv_occt_run_stream`, with a callback, for in-process front-ends
  - Transfer progress is OCCT's own, so it stalls inside one slow solid: Ultimaker 3 sits at
    15.6% for 80 s ([#51](https://github.com/vig-os/stepv/issues/51))
- **The assembly outline before the geometry** ([#54](https://github.com/vig-os/stepv/issues/54)):
  `stepv-occt --outline` reads a STEP file's product tree and names straight from its parsed
  entities, with no shape transfer. On the 143 MB Ultimaker 3 assembly that takes 4.6 s against
  98.6 s for the full run ([#51](https://github.com/vig-os/stepv/issues/51)), so a front-end can
  show the tree while the geometry loads
  - It is the product level of the tree `--topology` writes: the same products, names and order.
    A product the transfer splits into unnamed bodies is one leaf (`topology::products`)
  - In the C API as `stepv_occt_outline`, and in Rust as `occt::outline`
  - `harness --outline` checks it against each STEP file's full run; CI's `--strict` gate fails
    on a mismatch
- **Corpus: seven CAD writers and a real large assembly** ([#12](https://github.com/vig-os/stepv/issues/12)):
  `just fixtures` now fetches one file each from SolidWorks, NX, CATIA, Fusion 360, FreeCAD,
  Inventor and Creo, the whole Ultimaker 3 printer (143 MB, 523 parts) and MBx-IF's public AP242
  model, each pinned by sha256. The harness draws 99.2% of 400 files faithfully or as
  wireframe; the real assembly loads correctly but needs 101 s
  ([#51](https://github.com/vig-os/stepv/issues/51))
  - The fetcher and the harness skip macOS `__MACOSX` resource forks, and `just test` now runs
    the fetcher's tests and the harness's own unit tests
  - `stress-gen` writes the same bytes on every run, so `corpus.sha256` really is exact
- **Exact section caps** ([#43](https://github.com/vig-os/stepv/issues/43)): a cut model is capped
  per part, in each part's colour, from the kernel's exact section (`stepv-occt --serve`'s new
  `section` op). Parts that interfere are both capped in their own colours, not as one grey
  patch, and where they overlap, the later part's cap shows
  - While the slider moves, or if the kernel refuses, the GPU's stencil cap stands in, and the
    Section panel says which one is shown
- **Section caps and fat edges** ([#34](https://github.com/vig-os/stepv/issues/34)): a cut model
  shows its solid cross-section hatched, as a drawing's section, with holes left open; "Cap the
  cut" turns it off
  - Edges and sketches are drawn as anti-aliased quads 1.5 px wide at the display's scale, not
    1-px lines
  - The kernel takes edge points from the mesh's own triangulation, so edges sit exactly on the
    faces they bound
- **Measurements** ([#33](https://github.com/vig-os/stepv/issues/33)): in `stepv view`, M (or
  Measure) and two clicks on faces or edges give the distance between them, the distance between
  their axes (cylinders, cones, lines, circles), and their angle, with the witness points drawn
  - Measured on the exact B-rep by a long-lived kernel, `stepv-occt --serve`
  - The server is sandboxed as a run is, and held to the run's time and memory limits per query.
    A hang, a balloon or a crash is killed, restarted and reported, never taking the viewer down
- **Viewer CI and packaging** ([#32](https://github.com/vig-os/stepv/issues/32))
  - `stepv view --frames N`: orbit for N frames, exit, and report the frame intervals in the JSON
    line
  - A Linux CI job on Mesa's lavapipe and Xvfb runs the viewer for real: whole windows,
    `--frames` on every fixture, and the software fallback with the GPU drivers removed
  - A stripped binary-size budget: 16 MB on macOS (11.7 today), 24 MB on Linux (15.3)
  - The nix product's viewer finds its window and GPU libraries on Linux, and the tarball's
    launcher documents why the host's come after its own
- **B-rep edges and edge picking** ([#31](https://github.com/vig-os/stepv/issues/31)): `stepv view`
  draws the model's exact edges (E toggles them), and clicking one shows its curve (a circle's
  radius, ⌀, centre and normal) and its length
  - The kernel writes them with `--edges` as STEPVMSH v4, numbered as `--topology` numbers them.
    Quick Look stays on v3, and its reader also accepts v4
  - The viewer flags faces by the thumbnails' own rule (`render::overlay`), tested to stripe the
    same faces
- **Model tree** ([#30](https://github.com/vig-os/stepv/issues/30)): the assembly tree beside the
  view in `stepv view`
  - Show/hide per node, which carries down to every part below; Isolate and Show all; search by name
  - Selection both ways: a row selects its part in the view, and a face clicked in the view
    reveals its row
  - Virtualised: only the rows on screen are laid out, so 40,000 nodes cost a frame what 40 do
- **Picking and the inspector** ([#29](https://github.com/vig-os/stepv/issues/29)): click a face in
  `stepv view` to see what it exactly is, from `--topology`
  - The surface type and parameters (a plane's normal, a cylinder's radius, ⌀ and axis, …) in
    model coordinates, the face's area, and the part's volume and size
  - The face is highlighted; Esc clears it
  - A section plane (X, Y or Z, flippable) cuts the model, and picks and highlights honour it
- **GPU viewer** ([#28](https://github.com/vig-os/stepv/issues/28), for
  [#21](https://github.com/vig-os/stepv/issues/21)): `stepv view` draws on the GPU through egui +
  wgpu (Metal, Vulkan or GL)
  - Per-face colours come from a storage buffer, and parts can be hidden, without touching the
    geometry. The framing is the thumbnails' own, and approximated faces keep their amber stripes
  - A toolbar, a properties panel and a status bar
  - Light and dark themes from shadcn-style design tokens, following the OS or `--theme`
  - The pre-#28 software window is kept as `--software`, and taken automatically, with a note, when
    there is no usable GPU adapter. The JSON line reports `"backend"`
  - CI checks that the Quick Look library never links the window or GPU stack
- **Exact topology export** ([#21](https://github.com/vig-os/stepv/issues/21)): `--topology <path>`
  writes the assembly tree, and per prototype its faces' surface types and parameters (plane,
  cylinder radius, …), edges' curves and lengths, vertices, area and volume, as JSON whose indices
  line up with the mesh's. It is the kernel side of a viewer with a model tree and measurements
- **Native OCCT kernel** ([#1](https://github.com/vig-os/stepv/issues/1))
  - `kernel/stepv-occt`: STEP/IGES/BREP through XCAF (names, colours, instances), meshed at a
    bbox-relative deflection, run as a subprocess so crashes are contained and the deadline is a kill
  - Per-face recovery ladder (re-mesh, heal, face-relative refine, degenerate check, coarse,
    approximate, outline) with a `FaceStatus` per face for a broken-face overlay
  - Sketch-only files drawn as curves; construction curves beside solids kept but hidden by default
- **Kernel harness and corpus** ([#1](https://github.com/vig-os/stepv/issues/1))
  - `just fixtures` fetches a sha256-pinned corpus (NIST PMI, ABC, occt-import-js) and generates
    stress and malformed files; `just harness` prints the acceptance table
- **The `stepv` CLI** ([#5](https://github.com/vig-os/stepv/issues/5))
  - `--info` from the file header alone (STEP Part 21, IGES, BREP); cannot fail
  - `--png` via a CPU rasteriser with per-face colour and the broken-face overlay; `--glb` (glTF 2.0)
  - One JSON line on stdout for every run; exit 3 keeps the metadata; results and failures cached
  - Timeout (exit 4) and a memory cap by child footprint ([#4](https://github.com/vig-os/stepv/issues/4))
  - `--mesh` writes the raw STEPVMSH buffers for front-ends
- **`stepv view`**: an interactive orbit viewer over the same rasteriser ([#7](https://github.com/vig-os/stepv/issues/7))
- **Linux front-ends** ([#7](https://github.com/vig-os/stepv/issues/7))
  - freedesktop `.thumbnailer` (GNOME, XFCE), MIME types (with a new `model/x-brep`), desktop entry
  - KF6 `ThumbnailCreator` for Dolphin; `packaging/linux/install.sh`
- **macOS Quick Look** preview and thumbnail extensions ([#9](https://github.com/vig-os/stepv/issues/9))
  - The kernel runs in-process (the extension sandbox forbids exec) via `libstepvocct` and the
    `stepv-capi` C ABI; the interactive SceneKit preview uses per-face colour and the overlay
  - Built without Xcode; one shared copy of OCCT (57 MB app)
- **Release train** ([#10](https://github.com/vig-os/stepv/issues/10)): relocatable Linux tarball, Developer-ID
  signed and notarised DMG, build-provenance attestations, crates.io publish (Trusted Publishing
  after the first release)
- **`NOTICE`** with OCCT's LGPL-2.1 and exception, shipped with every package ([#8](https://github.com/vig-os/stepv/issues/8))
- **CI that runs the kernel** ([#11](https://github.com/vig-os/stepv/issues/11)) and `cargo deny`
  ([#13](https://github.com/vig-os/stepv/issues/13))

### Changed

- **The length uncertainty is floored at 1e-7 mm** ([#210](https://github.com/vig-os/stepv/issues/210),
  owner decision): the meshers use `max(declared, 1e-7 mm)`, OCCT's confusion tolerance, applied once
  in `mesh::Context::of`; every face meshed under a raised context is recorded as `uncertainty:floored`
- A `CONICAL_SURFACE`'s semi-angle is read in the file's plane angle unit (degrees in 69 corpus files)

- **Breaking: `occt::run_streaming` takes a `cancel` flag** ([#85](https://github.com/vig-os/stepv/issues/85)):
  a new parameter, `cancel: Option<&AtomicBool>`, before `on_event`; setting the flag kills the
  kernel, and the run is the new `Outcome::Cancelled` (a new variant: exhaustive matches on
  `Outcome` must handle it). Pass `None` for the old behaviour
- **Faster healing of long wires** ([#74](https://github.com/vig-os/stepv/issues/74)): stepv's
  OCCT 7.9.3 is built with one patch (`nix/patches/`, described in NOTICE). OCCT checked a
  wire's edges for self-intersection in time cubic in their number, and now does it in
  quadratic time. Results are unchanged. On the Ultimaker 3 assembly the transfer takes 29 s
  instead of 35 to 36 s.

### Deprecated

### Removed

### Fixed

- **Tests no longer fail to run their own fake kernels on Linux** ([#117](https://github.com/vig-os/stepv/issues/117)):
  - A child `sh` writes each test script (`tests/common`), so the test process never holds a
    script's write descriptor. Before, a child forked by a parallel test could hold it, and
    exec'ing the script failed with ETXTBSY (`Text file busy`)
- **The Linux viewer job's Xvfb no longer drops a window test's connection**
  ([#104](https://github.com/vig-os/stepv/issues/104)):
  - Each Xvfb runs with `-noreset`. An X server resets when its last client disconnects and drops
    a connection that arrives during the reset. The window tests run in parallel, so one could
    connect just then and fail with `Failed to open connection to X server`
- **The kernel reads an input descriptor directly** ([#102](https://github.com/vig-os/stepv/issues/102)):
  - `stepv-occt /dev/fd/N` never re-opens `/dev/fd/N` by name. macOS 15's sandbox, inherited
    from Quick Look's service, denies that re-open
  - STEP and BREP are read through a stream over the descriptor. IGES, which OCCT reads only by
    path, goes through a private temporary copy that is removed even if the kernel is killed
  - The descriptor's offset is left as it was, and the sandbox grants nothing by path for it
- **A failed topology no longer fails the run** ([#38](https://github.com/vig-os/stepv/issues/38)):
  the kernel reports `topology_error` and keeps the mesh, so `--png --topology` still writes the
  PNG; `--topology` alone still fails
  - `stepv view` opens such a file without the inspector after one kernel run, not two
- Quick Look preview ([#20](https://github.com/vig-os/stepv/issues/20)): flat parts and sketches
  open face-on, not edge-on (also in thumbnails, `stepv --png` and `stepv view`); the scroll wheel
  zooms; the info text sits on a light panel and reads in dark mode
- `harness --strict` passed a pass-rate collapse in which every file failed cleanly. `--min-pass`
  now sets a floor, and CI uses it ([#22](https://github.com/vig-os/stepv/issues/22))
- A multi-file STEP assembly whose part files cannot be read no longer fails as an unexplained "no
  geometry": the kernel counts the referenced part files (`external_files`, `external_missing`),
  the error names the cause, and the Quick Look preview explains that it can open only the one
  file ([#19](https://github.com/vig-os/stepv/issues/19))

### Security

- **`serde_json` 1.0.151 -> 1.0.158** ([#218](https://github.com/vig-os/stepv/issues/218)): clears RUSTSEC-2026-0649
  (`RawValue` from a `Map` skips validation), RUSTSEC-2026-0650 (stack overflow parsing untrusted
  input into `Value`) and RUSTSEC-2026-0659 (undefined behaviour with `bool` map keys); lockfile
  only, no `deny.toml` ignore. `cargo deny check advisories` passes again
- **The kernel CLI sandboxes itself** ([#18](https://github.com/vig-os/stepv/issues/18)): before
  opening the input it can read only the input's directory and write only its mesh, with no
  network and no exec. On Linux this is Landlock + seccomp, on macOS a Seatbelt profile. The
  summary reports it (`"sandbox"`), and the CLI warns when the OS provides only part of it.
