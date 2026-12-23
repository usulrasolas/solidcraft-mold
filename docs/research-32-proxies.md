# Issue #32 — research pass 1: simplified smooth or geometric bodies for the silicone mold tool

Base: MoldCraft 0.8.1. Baseline runs: `dist/solidcraft-mold` built from `pr3-complex-parts` (`0809985`,
0.8.1 + PR3 SM-18). Prototype runs: built from `origin/main` (`f48209d`) plus the single-loft change below.
Main matrix on CLI 0.69.1; key rows re-run on CLI 0.68.0 (`cli068-*`): same host calls, fuel within 0.1%,
same silicone ml.

Matrix config unless stated: `silicone-mold`, `top: open`, `silicone_wall: 4`, `keys: false`.
`wall` is the whole CLI invocation (startup floor ~1.5–2 s); `guest` is `usage.running_ms`; `fuel` = `usage.fuel_consumed`.
Guest limits (plugin.json): 256 host calls, 30 s guest, 20e9 fuel, 64 MiB. Across all 74 successful runs:
max guest 873 ms, max fuel 5.76e9, peak memory 3.5 MiB — guest budgets never bound; host calls and native kernel time do.

## Fixtures

| fixture | source | faces | bbox mm | volume mm³ | notes |
|---|---|---|---|---|---|
| block | tests/block.sc | 6 | 30×20×10 | 6,000 | |
| stepped-block | tests/stepped-block.sc | 11 | 60×40×16 | 24,600 | 60×40×10 + 10×10×6 boss |
| wedge | tests/wedge.sc | 5 | 30×20×10 | 3,000 | triangle prism |
| cup | tests/cup.sc | 5 | 40×40×30 | 11,369 | hollow open cup |
| tube | tests/tube.sc | 3 | 43.1×16×28.7 | 8,043 | tilted 16 mm cylinder |
| pawn | tests/pawn.sc | 10 | 28×28×41 | 9,423 | turned pawn |
| chess-pawn | tests/chess-pawn.sc | 12 | 30×30×45 | 10,471 | revolved arcs |
| prism-200 | research-32/designs/prism-200.sc | 202 | 60×60×10 | 28,270 | 200-gon prism |
| waffle-8 | research-32/designs/waffle-8.sc | 326 | 40×40×9 | 11,566 | plate + 8×8 pads, 1.6 mm gaps |
| waffle-16 | research-32/designs/waffle-16.sc | 1,286 | 80×80×9 | 46,264 | plate + 16×16 pads, 1.6 mm gaps |
| mesh-prism-200 | STL of prism-200 | mesh 6,108 tris | 60×60×10 | 28,270 | |
| mesh-waffle-16 | STL of waffle-16 | mesh 4,370 tris | 80×80×9 | 46,264 | |
| mesh-cup-fine | fine STL of cup | mesh 61,358 tris | 40×40×30 | 11,369 | over the 16,384-triangle read limit |

## 1. Baseline matrix — current plugin

Each cell: host calls / wall / silicone ml (guest ms). Full JSON: `out/all-results.json`.

| fixture | offset | auto | outline std | outline high | std + smooth | high + smooth |
|---|---|---|---|---|---|---|
| block | 32 / 1.9s / 12.084 (0) | 33 / 1.9s / 12.084 | 133 / 3.9s / 13.419 (57) | 193 / 5.3s / 13.346 (91) | 142 / 7.2s / 13.346 (59) | 202 / 9.0s / 13.278 (92) |
| stepped-block | 32 / 2.6s / 34.055 (1) | 33 / 2.8s / 34.055 | 133 / 4.3s / 40.261 (146) | 193 / 4.9s / 38.796 (249) | 142 / 8.0s / 39.322 (147) | 202 / 10.6s / 37.948 (254) |
| wedge | 32 / 2.0s / 10.003 (1) | 33 / 2.1s / 10.003 | 133 / 7.6s / 11.774 (115) | 193 / 10.5s / 11.586 (189) | 133 / 7.3s / 11.774 (fallback) | 193 / 10.5s / 11.586 (fallback) |
| cup | 32 / 1.6s / 40.700 (2) | 33 / 1.6s / 40.700 | 133 / 14.6s / 59.645 (262) | 193 / 19.9s / 59.519 (436) | 142 / 8.8s / 59.446 (275) | 202 / 12.2s / 59.323 (497) |
| tube | 56 / 2.1s / 13.193 (6) | 57 / 2.0s / 13.193 | 157 / 22.6s / 17.955 (184) | 217 / 34.6s / 17.163 (293) | 157 / 21.8s / 17.955 (fallback) | 217 / 33.7s / 17.163 (fallback) |
| pawn | 32 / 4.2s / 17.215 (7) | 33 / 4.3s / 17.215 | 133 / 20.4s / 21.483 (199) | 193 / 30.2s / 20.853 (312) | 142 / 20.4s / 21.239 (197) | 202 / 34.2s / 20.606 (314) |
| chess-pawn | **ERROR** kernel boolean | **ERROR** kernel boolean | 151 / 27.6s / 23.418 (275) | 211 / 47.3s / 22.531 (429) | 160 / 29.6s / 23.076 (281) | 220 / 47.2s / 22.233 (446) |
| prism-200 | **timeout >90 s** | **timeout >90 s** | 133 / 27.1s / 38.444 (140) | 193 / 36.6s / 38.380 (229) | 142 / 11.9s / 38.324 (145) | 202 / 17.2s / 38.252 (231) |
| waffle-8 | **timeout >90 s** | **timeout >90 s** | 133 / 5.4s / 26.805 (105) | 193 / 10.5s / 26.823 (166) | 133 / 5.5s / 26.805 (fallback) | 193 / 10.8s / 26.823 (fallback) |
| waffle-16 | **timeout >409 s** (killed; 436 s CPU, 733 MB) | **timeout** (killed at 16 s, same hang) | 133 / 5.7s / 85.137 (70) | 193 / 6.5s / 84.652 (105) | 142 / 9.1s / 84.725 (70) | 202 / 11.2s / 84.248 (111) |
| mesh-prism-200 | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body |
| mesh-waffle-16 | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body | **ERROR** mesh body |

Findings:
- **Exact offset** (`solid.combine` cut, `offset: silicone`, `offset_edges: "round"`): 32 calls (1.6–4.2 s)
  on block, stepped-block, wedge, cup, pawn, tube. **Refused by the kernel** on chess-pawn
  (`SMLib boolean ... topology::brep::p6: no radial sector of the edge takes the new edge use`).
  **Never finished** on prism-200 (>90 s), waffle-8 (>90 s) and waffle-16 (>409 s, 733 MB).
  Auto takes the offset for all of these (`offset_will_work` only checks mesh faces and tight hollow
  curves), so Auto inherits the failure/hang (chess-pawn error, prism-200/waffle timeout).
- **Stacked outline** always completes inside guest limits but costs 133–220 calls (before any
  supports/pegs/doors beyond defaults) and 4–47 s wall; smooth falls back to steps on wedge, waffle-8
  and tube (157/217 calls for tube: 26 loops over 20 slabs, +24 calls). Outline ml exceeds offset by
  11% (block) to 47% (cup, hollow filled).
- **Mesh bodies fail on every path** (booleans need a solid): outline does the full slab work first
  then errors at the final `solid.combine` (e.g. mesh-prism-200 std-smooth 7.3 s; high 21.6 s).
- A solid with more than 16,384 faces is refused early by `host::part_mesh` (`cup-fine` standard
  conversion, 22,273 faces, refused in 4.1 s with the Reduce Mesh advice).

## 2. Kernel-level offset experiments (round vs sharp)

| test | operation | time | result |
|---|---|---|---|
| block | sharp offset 4 | 31.5 ms | cavity 19,152 mm³ (= 38×28×18), silicone 13.152 ml; min part–mold distance 4.000 |
| block | round offset 4 (plugin's) | 405 ms | cavity 18,084 mm³, silicone 12.084 ml; min distance 4.000 |
| prism-200 | sharp offset 4 | 2,625 ms | cavity 65,361 mm³; min distance 4.000 |
| prism-200 | round offset 4 | >90 s via plugin | timeout |
| waffle-16 | sharp offset 4 | 7.4 s | **kernel error**: `the loops of the offset of face 0 run along one another, so the offset walls would meet there` (1.6 mm gaps < 2×4) |
| waffle-8 | sharp offset 4 | 1.7 s | same kernel error |
| waffle-16 | sharp offset 0.75 | >60 s | timeout |
| cup reconstruct proxy (5 faces) | sharp offset 4 | 322 ms | cavity 53,366 mm³ |
| cup reconstruct proxy (5 faces) | round offset 4 | 0.4 s | **kernel error**: `the offset is refused: the body built is not a manifold solid, as its input was` |

`round` (used by the plugin) is the fragile/slow side: sharp is ~13× faster on block and finishes
prism-200 in 2.6 s, but still cannot offset shapes with gaps narrower than the layer, and it cannot
be predicted from face type alone. `inspect.clearance` verifies min distance 4.000 on all successful
offsets (cost 13 ms block, 261 ms prism-200, 104 ms cup, 1,248 ms waffle-16).

## 3. Conversion candidates

### 3a. `mesh.convert` / `mesh.reduce` on mesh bodies

| mesh | call | ms | result | volume vs true |
|---|---|---|---|---|
| mesh-prism-200 (6,108 tris) | mesh.convert standard | 43.6 | 3 faces (1 cylinder, 2 planes) | 28,274.33 mm³ (+0.016%) |
| mesh-prism-200 | mesh.convert reconstruct | 90 | 3 faces (cylinder + 2 planes) | +0.016% |
| mesh-prism-200 | mesh.reduce → 400 tris; convert standard | 264; 70 | 177 planes | 28,252.62 (−0.06%) |
| mesh-prism-200 | mesh.reduce → 400 tris; convert reconstruct | 264; 25 | 3 faces | +0.016% |
| mesh-waffle-16 (4,370 tris) | mesh.convert standard | 1,228 | 1,286 planes | exact |
| mesh-waffle-16 | mesh.convert reconstruct | 1,415 | 1,286 planes | exact |
| mesh-waffle-16 | mesh.reduce → 400 tris | 24 | stops at 4,108 tris (`geometry or topology constraints prevented further reduction`) | — |
| mesh-cup-fine (61,358 tris) | mesh.convert standard | 10,740 | 22,273 planes | exact |
| mesh-cup-fine | mesh.convert reconstruct | 888 | 5 faces (2 cylinders, 3 planes) | 11,369.42 (+0.002%) |
| mesh-cup-fine | mesh.reduce → 8,000 tris | 3,341 | reached 8,000 | — |

Reconstruct produces a compact smooth body only when the mesh is made of simple analytic shapes
(extrusions, cylinders); planar complex meshes (waffle) rebuild to the same 1,286-face B-rep.

### 3b. Converted proxy + exact offset (real plugin runs)

| part | layer | calls | wall | ml | note |
|---|---|---|---|---|---|
| mesh-prism-200 → convert standard (44 ms) → 3-face cylinder proxy | offset | **34** | 1.4 s | 35.667 | compare: outline on the B-rep prism-200 133 / 27.1 s / 38.444; outline on the proxy 135 / 27.8 s / 38.374 |
| same proxy | auto | 35 | 1.4 s | 35.667 | |
| mesh-cup-fine → convert reconstruct (888 ms) → 5-face proxy | offset / auto | — | 0.6 s | — | **refused**: round offset `body built is not a manifold solid`; sharp offset works at kernel level (322 ms); outline on proxy 135 / 16.7 s / 59.661 |
| mesh-cup-fine → convert standard (10.7 s) → 22,273-face proxy | any | — | 4.1 s | — | refused early by `host::part_mesh` (>16,384 faces) |
| mesh-waffle-16 → convert standard/reconstruct → 1,286-face proxy | — | — | — | — | identical geometry to B-rep waffle-16 (offset hangs) |

### 3c. Geometric envelope proxies (kernel-level, clearance verified)

Envelope cavity = part bbox + 4 mm on each side (box) or the part's circular shadow + 4 mm (cylinder
for round parts), mold wall 10 mm. Cut times: block box 7.6 ms, prism cylinder 19.5 ms, waffle-16 box
6.8 ms, cup cylinder 19.1 ms; `inspect.clearance` min distance **4.000** on all four, no overlaps.
"shadow" = vertical silhouette grown by 4, extruded over z ± 4; estimated from bbox for the round parts
(kernel-verified for prism-200 and cup).

| fixture | offset ml | outline std ml | box envelope ml | shadow-prism ml | box vs outline |
|---|---|---|---|---|---|
| block | 12.084 | 13.419 | 13.152 | 13.152 | −2.0% |
| stepped-block | 34.055 | 40.261 | 53.736 | 53.736 | +33.5% |
| wedge | 10.003 | 11.774 | 16.152 | 16.152 | +37.2% |
| cup | 40.700 | 59.645 | 76.183 | 57.394 | +27.7% (shadow −3.8%) |
| tube | 13.193 | 17.955 | 36.951 | — | +105.8% |
| pawn | 17.215 | 21.483 | 54.081 | 40.454 | +151.7% |
| chess-pawn | ERROR | 23.418 | 66.061 | 49.634 | +182.1% |
| prism-200 | timeout | 38.444 | 54.962 | 37.096 | +43.0% (shadow −3.5%) |
| waffle-8 | timeout | 26.805 | 27.602 | 27.602 | +3.0% |
| waffle-16 | timeout | 85.137 | 85.384 | 85.384 | +0.3% |

Geometric envelopes are the cheapest path (1 box/cylinder + 1 cut = a few host calls vs 102–170 for
outline, 7–20 ms kernel) and provably keep ≥ r (measured 4.000). Cost: silicone volume from +0.3%
(waffle-16, where the outline is already an envelope) to +214% (pawn); it only makes sense as an
explicit, reported fallback, never a default.

### 3d. Stacked-outline bodies → single smooth loft (plugin prototype, branch `research-32-proxies`)

Change in `grown_by_outline`: build one `solid.loft` through all smooth sections (22 std / 34 high)
instead of 21 / 33 two-section lofts joined by `solid.combine`; cost `4·N + 2`. Everything else
unchanged. Kernel root-cause on 22×96-gon test sections (`loft-*-22x96.json`):

| approach | commands | kernel ms | loft ms | join ms | volume mm³ |
|---|---|---|---|---|---|
| 21 two-section lofts + join (current smooth) | 89 | 12,765 | 3,650 | 8,666 | 27,152.44 |
| one loft through 22 sections | 68 | 576 | 470 | 0 | 27,164.18 (+0.04%) |

Real fixtures, baseline (bands) → prototype (single loft), std+smooth / high+smooth:

| fixture | std + smooth | high + smooth |
|---|---|---|
| block | 142 / 7.2s / 13.346 → **121 / 3.4s / 13.354** | 202 / 9.0s / 13.278 → **169 / 4.3s / 13.280** |
| cup | 142 / 8.8s / 59.446 → **121 / 5.8s / 59.452** | 202 / 12.2s / 59.323 → **169 / 7.5s / 59.329** |
| pawn | 142 / 20.4s / 21.239 → **121 / 10.5s / 21.266** | 202 / 34.2s → **REFUSED by SMLib loft check** |
| chess-pawn | 160 / 29.6s / 23.076 → **139 / 13.3s / 23.13** | 220 / 47.2s → **REFUSED** |
| prism-200 | 142 / 11.9s / 38.324 → **121 / 5.6s / 38.327** | 202 / 17.2s / 38.252 → **169 / 7.2s / 38.255** |
| waffle-16 | 142 / 9.1s / 84.725 → **121 / 5.8s / 84.686** | 202 / 11.2s / 84.248 → **169 / 6.4s / 84.25** |
| stepped-block | 142 → **REFUSED** | 202 → **REFUSED** |
| wedge, tube, waffle-8 | fallback to steps unchanged (133/157/133, 193/217/193) | unchanged |

Refusal text: `SMLib loft: SMLib's check refuses the result: ... Bad Gap ... SmBSplineSurface: Control
Net doubles back on itself ...` (the original code comment predicted exactly this for abrupt changes).
Savings when it works: 21 calls (std) / 33 calls (high), wall −22% to −56%, ml within ±0.2%. Verified
identical calls on 0.68.0 (block 121/169, prism-200 121, waffle-16 121/169). Because 0.68 is
fail-fast, single-loft needs a reliable up-front "safe to loft" test or a hybrid fallback.

### 3e. Distance checks on outline layers (`inspect.clearance`, nominal r = 4.0)

| design | min part–Mold top / bottom (mm) | overlaps |
|---|---|---|
| block offset | 4.0000 / 4.0000 | none |
| block outline std smooth (bands) | 3.9601 / 3.9601 | none |
| block outline std smooth (single loft) | 3.9584 / 3.9584 | none |
| waffle-16 outline std smooth (bands) | 3.9246 / 3.9676 | none |
| waffle-16 outline std smooth (single loft) | 3.9056 / 3.9640 | none |

Silicone vs part/mold pairs: zero overlaps. Outline-derived layers (bands or single loft) sit up to
~0.04–0.09 mm inside the nominal layer, within one grid cell as documented; single loft is the same
order as bands.

## 4. Verdicts and next steps

1. **Mesh → reconstruct proxy → exact offset**: huge win for analytic extrusion/cylinder meshes
   (prism: 35 calls vs 133, 1.4 s vs 27 s; 35.667 ml); fails on a reconstructed cup where round offset
   refuses the body while sharp works; no gain on planar complex meshes (reconstruct returns the same
   1,286-face B-rep). Viable only as an opt-in for simple meshes, with a check that the rebuilt solid
   offsets.
2. **Geometric envelope proxy** (box / cylinder / shadow prism): cheapest and distance-safe (4.000
   measured), but silicone overhead ranges +0.3% to +214%; only as a reported fallback for parts
   where outline is impossible/too slow, never the default.
3. **Stacked outline → single loft**: when the kernel accepts it, 21/33 fewer calls and 22–56% less
   wall, same ml and distance; refused on stepped-block, pawn-high, chess-pawn-high (control net
   doubles back). Next: an up-front safety predicate or grouping sections in small batches.
4. **Auto/offset guard**: today Auto sends 202–1,286-face analytic B-reps to the exact offset, which
   hangs (prism-200, waffle-8/16) or fails (chess-pawn). Even before any proxy work, Auto needs a
   face-count/geometry gate to outline (or a refusal), separate from the proxy question.
5. **Sharp offset**: `offset_edges: sharp` is much cheaper on planar prisms (2.6 s vs >90 s) but still
   fails when gaps < r; not a general fix.

Next pass candidates: plugin prototype of the shadow-prism layer (union of slab footprints → one
extrude, ~5 layer calls instead of 102–170) with real distance checks on all fixtures; guard for Auto;
safe single-loft predicate.

## Artifacts (S:\SolidCraft\research-32)

- `bench.ps1`, `krun.ps1`: plugin batch runner (host calls, usage, wall) and kernel script runner.
- `jobs-*.json`, `params/`: all experiment definitions.
- `scripts/`: fixture generators and kernel scripts (`k2-*`, `p-*`, `loft-*`, `conv-*`).
- `designs/`: generated fixtures and converted proxies (`prism-200.sc`, `waffle-8.sc`,
  `waffle-16.sc`, `mesh-*.sc`, `proxy-*.sc`, `reduced-*.sc`).
- `out/`: `all-results.json`, per-batch `results.json`, `kernel/*.json`, `conv/*.json`, `clear-*.json`.
- `repo/`: git worktree with branch `research-32-proxies` (single-loft prototype).

## Pass 2: guarded multi-section lofts (pass 7 prototype)

Pass 1 (one loft through all sections) was fast but SMLib's loft check refused it on stepped-block
(std + high), pawn high and chess-pawn high. Pass 2 splits the smooth sections into runs:
- a run spans at most **3 section gaps** (4 sections = 3 loft intervals), so 22 sections -> 7 runs
  and 34 sections -> 11 runs when nothing else splits them;
- a ring jump above **6 grid cells** between consecutive sections isolates that one gap as its own
  two-section run (stepped-block's 27.42 mm jump over the boss);
- each run is one `solid.loft`, then the runs are joined (`touching: one_body`).
Cost: `4*N + runs + (runs > 1) + 1` host calls (section sketches dominate).

Ring jumps between consecutive sections (max movement of a matching sample point, mm; `out/diag-jumps`):
block std `[0, 1.41, 0.76, 0.71, 0, ..., 0.71, 0.76, 1.41, 0]`; stepped-block one 27.42 mm jump;
pawn / chess-pawn: many 1-3.8 mm jumps; prism-200 / waffle-16: at most 2.26 mm.

Variants tried before the final rule (each failed on pawn high and/or chess-pawn high only):
| variant | result |
|---|---|
| limit 0.75 cell (split at every jump above it) | all pass; but pawn/chess-pawn get 16-29 runs (chess-pawn high 216 calls, no saving) |
| span 8 + isolate jumps > 4 cells | pawn high refused by SMLib loft check |
| span 4 + isolate jumps > 4 cells | pawn high passes, chess-pawn high refused |
| at most 8 (or 4) consecutive active jumps, > half cell | pawn high passes; chess-pawn high refused (`Bad Gap 0.00048 mm`, non-monotonic control net) |
| **span 3 + isolate jumps > 6 cells (final)** | **all 20 runs pass: 10 fixtures x std/high, 0.68.0 re-check on 6 rows identical** |

Real fixtures, bands (0.8.1) -> guarded pass 7, with pass-1 single loft in brackets where it passed
(calls / wall / silicone ml; CLI 0.69.1, `top: open`, `silicone_wall: 4`, `keys: false`):

| fixture | std + smooth | high + smooth |
|---|---|---|
| block | 142 / 7.7 s / 13.346 -> **128 / 4.2 s / 13.369** (121 / 3.4 s / 13.354) | 202 / 9.8 s / 13.278 -> **180 / 5.0 s / 13.283** (169 / 4.4 s / 13.280) |
| cup | 142 / 9.0 s / 59.446 -> **128 / 8.8 s / 59.480** (121 / 5.9 s / 59.452) | 202 / 12.7 s / 59.323 -> **180 / 9.3 s / 59.343** (169 / 7.5 s / 59.329) |
| stepped-block | 142 / 7.4 s / 39.322 -> **130 / 5.9 s / 39.369** (refused) | 202 / 9.2 s / 37.948 -> **182 / 6.9 s / 37.959** (refused) |
| pawn | 142 / 21.0 s / 21.239 -> **128 / 17.4 s / 21.330** (121 / 10.5 s / 21.266) | 202 / 36.1 s / 20.606 -> **180 / 23.7 s / 20.655** (refused) |
| chess-pawn | 160 / 29.2 s / 23.076 -> **148 / 20.3 s / 23.184** (139 / 13.3 s / 23.13) | 220 / 45.8 s / 22.233 -> **199 / 34.0 s / 22.282** (refused) |
| prism-200 | 142 / 12.7 s / 38.324 -> **128 / 10.0 s / 38.336** (121 / 5.6 s / 38.327) | 202 / 17.6 s / 38.252 -> **180 / 12.9 s / 38.270** (169 / 7.2 s / 38.255) |
| waffle-16 | 142 / 9.5 s / 84.725 -> **128 / 6.4 s / 84.888** (121 / 5.8 s / 84.686) | 202 / 11.7 s / 84.248 -> **180 / 7.0 s / 84.157** (169 / 6.4 s / 84.25) |
| wedge, tube, waffle-8 | fallback to steps unchanged (133 / 157 / 133; 193 / 217 / 193) | unchanged |

- Savings: 14 calls (std) / 22 calls (high) - 10% of the run - and 12-34% less wall than bands;
  silicone within +0.5% of bands (pawn std 21.239 -> 21.330, chess-pawn std +0.47%; straight parts +0.01-0.2%).
- Distance (`inspect.clearance`, r = 4): block std 3.9601 / 3.9601 (same as bands), waffle-16 std
  3.9246 / 3.9612 and high 3.8449 / 3.8494, pawn high 3.9551 / 4.0000; no overlaps anywhere
  (`out/clear-*-v7.json`).
- Straight/constant-shape parts (block, cup, prism-200, waffle-16) get essentially the pass-1 gain
  (121/169 vs 128/180 calls; 3.4-7.0 s vs 4.2-9.3 s wall); curved profiles (pawn, chess-pawn) keep
  short runs and save less (128 -> 121 calls on pawn std; high 180 vs 199-220).
- Caveat: SMLib's loft check is fail-fast on 0.68.0; "4 sections per run + isolate > 6-cell jumps"
  passed all 20 fixture runs here, but chess-pawn high showed that even 4-gap runs can be refused,
  so 3 gaps is the tested ceiling, not a proof for unseen shapes.

## Pass 3: smooth layers for concave / toothed single-loop parts (Dust Corner)

Test part: `Dust+Corner.3mf` from the user (two mesh bodies: Dust Corner large, 184 triangles,
60 x 60 x 35 mm, 10,443 mm3; Dust Corner small, 132 triangles, 45 x 45 x 35 mm, 5,940 mm3).
After `mesh.convert`: standard -> 86 planes (Dust Corner large; 41 ms); reconstruct -> 12 faces
(1 cone + 11 planes, volume -0.046%; 51 ms).

What the plugin did on Dust Corner large (outline, high, smooth on, r = 4):
- Auto / exact offset: kernel refuses (standard: "the offset is refused: the body built is not a
  manifold solid"; reconstruct: round offset "edge tolerance over 1 mm").
- Outline high + smooth: fell back to steps: `smooth: false`, note "could not be lofted smooth
  (a slab has several loops, or a loop is not star-shaped around the part's middle)", 194 calls,
  39.8 s wall, 28.405 ml. Min part-to-mold distance 3.3688 mm.
- Simplified prism (PR #34): works, 38 calls, 3.1 s, 78.784 ml (+177% silicone over steps).
- Diagnosis (debug note): every slab has exactly 1 loop, 32/32 slabs fail the star test round the
  bounds middle, 20/32 fail round their own area centroid (the tabs/notches).

Fix (prototype, `research-32-proxies`): `outline::smooth_sections` now tries, in order:
1. bounds middle as before (unchanged for every part that already lofted);
2. each slab's loop round its own **area centroid** (concave corners whose middle is outside);
3. each loop at **equal arc length** from its lowest-x (then lowest-y) vertex, counter-clockwise
   (tabs, notches, C-shapes).
The guarded multi-section loft from pass 2 stays on top. Two unit tests changed/added (C-shaped
loop now yields sections; concave loop off the middle samples round its centroid).

Dust Corner large results (outline + smooth, top open, r = 4, keys off):
| setting | before (steps fallback) | now (lofted) |
|---|---|---|
| high, standard-converted | 194 calls, 39.8 s, 28.405 ml, smooth false | **182 calls, 23.0 s, 27.997 ml, smooth true** |
| high, reconstruct-converted | 194 calls, 47.4 s, 28.469 ml, smooth false | **183 calls, 25.2 s, 28.05 ml, smooth true** |
| standard density, standard-converted | 134 calls, 23.6 s, 29.355 ml, false | 137 calls, 19.1 s, 28.926 ml, true |

Dust Corner small: high + smooth now `smooth: true`, 182 calls, 20.546 ml (standard-converted).
Distance (`inspect.clearance`): smooth Dust Corner large min 3.4068 mm vs steps 3.3688 mm (nominal
4 mm; grid cell 0.6 mm - within one cell, slightly better than the steps); no overlaps.
Snapshots: `shots/dust-smooth-tool-silicone.png`, `shots/dust-smooth-top-tool-silicone.png`.

Limits: slabs with several loops still fall back to steps (multi-loop lofting is not implemented);
Automatic still picks the exact offset for the converted Dust Corner and the kernel refuses it, so
pick Stacked outlines (+ Smooth, high) or Simplified prism for such parts.
A local test build with PR #34 + guarded multi-loft + this fallback was in
`S:\SolidCraft\dist-issue32-loft\` (now the full 0.8.2 PR #34 build; see pass 4 below).

## Pass 4: multi-agent review fixes folded into PR #34 (final 0.8.2, head 52d4e86)

After the pass-3 build, four parallel review agents (code correctness, tests/verification,
geometry adversary, docs/PR) and maintainer mkinney's review on PR #34 were checked against
the build. Reproduced defects and what changed:

- mkinney #1 (thin 21 x 0.2 x 6 fin, 4 mm layer): old centre-column shadow missed the fin,
  and prism/outline cut 9.36 mm3 into each mold half. `material_runs` now marks the cells
  every mesh edge passes through (vertical walls keep their whole w span; slanted/horizontal
  edges keep their per-cell w range), so thin walls/fins are in the material grid. `fin-prism`
  is 37 calls / 16.03 ml, no overlaps (`out/fix3-clear-fin-prism.json`, `...fin-outline.json`).
  `outline_smooth` high on the fin now detects the long tongue that appears in one slab and
  falls back to steps with the note (193 calls / 15.004 ml); `shell_method: loft` refuses
  before editing with the tolerance message.
- mkinney #2 (side pour +X with Top open left a 0.7 mm mold roof): `fill_w` now starts the
  opening at the nominal fill line `part max + silicone`; the block walls still stand 2 mm
  above the outline extent (`part max + extent(dir.axis) + 2`). On block.sc (30x20x10, r=4,
  pour_from +X, top open) mold top/bottom classify outside and silicone inside at the old
  probe point; model total 104113.504 mm3 (no trapped cap).
- mkinney #4 / grid clearance blocker: near offsets now use distance between cell squares
  (not centres), REACH_CELLS=1.8 (simplify 0.75 cells + chord 1.0 cell + margin), so whole
  grid cells contain the full r dilation and simplification+chord cannot cut inside it.
  Cell size is r/8 (min 0.3 mm), capped at r/3 for large parts and coarsened only if the
  160k-cell grid limit forces it; a part needing cells > r/2 is refused before edits.
  Measured `inspect.clearance` part-to-mold minima (r=4 unless noted): block smooth
  4.0 / 5.096, block steps 4.0 / 5.057, block prism 4.0 / 5.057, wedge smooth 4.0 / 4.0,
  fin prism 4.0 / 5.035, fin outline 4.0 / 4.993, sweep-corner 4.0 / 5.100, cone (r=5)
  5.0 / 5.0; no overlaps.
  Trade-off: conservative whole-cell padding makes the layer thicker than requested (block
  faces ~5.1 mm at r=4; cone sides ~6.5 mm at r=5), raising volumes vs pass 3 (block smooth
  std 15.571 ml / high 15.492, wedge 16.981, cone 27.327, sweep-corner 7.895, prism-200
  prism 45.126, cup prism 66.934). This is documented in README/plugin.json and pinned tests.
- Geometry adversary (slender box, tab twist, SMLib fail-fast): chord validation now
  measures penetration into the raw slab loop (CHORD_CELLS=1.0 cell) and rejects rings whose
  aligned paired jump exceeds 12 cells; `align_rings` rotates each ring to the cyclic shift
  that best pairs it with the ring below; perimeter fallback tries 96, 192, 384 points with
  the same validation. A 300x6x10 bar keeps >= r clearance in smooth and prism (unit test);
  a C-shaped loop with a left tab either aligns within the jump bound or falls back.
  Vertex-direction sampling was tried and reverted: staircase vertices produced SMLib
  "nonmonotonic control net" refusals on block/cone/wedge, so only 96 equal-angle / arc-length
  rings are lofted (SMLib accepted all fixtures again).
- Code/docs/tests review: loft/prism/budget refusals name the right knob/field (standard
  density for loft, Simplified prism available, prism takes no picked support/insert faces);
  grown_by_outline refuses instead of silently stepping when Method::Loft sees a shifted
  support copy that cannot loft; plugin.json/solidcraft-workshop version back to 0.8.2;
  README/plugin claim fixed from "about a third of the host calls" to the measured 128 vs
  133 (std) / 180 vs 193 (high) and prism 37 vs 133 (~a quarter); stale prototype/pass-7
  comments removed; hull 3% concavity and fallback notes documented.
  New tests: 10 plugin cases (block-loft defaults/dense/support-thick/over-budget, thin-fin
  prism/outline fallback/loft refused, block side-pour open, cone prism, prism insert
  refused) + fixture thin-fin.sc/tools/parts/thin-fin.json; unit tests for clearance (box,
  slender bar, 305 mm square, thin fin, hull 3% boundary, C-shape centroid failure, tab
  alignment, coarse-grid refusal). Final: cargo test 66 passed; dialog_check 0 problems;
  plugin check clean; plugin test --require-cases 187 passed, 0 failed; 10 new/selected
  cases and plugin check pass under CLI 0.68.0. Zip 300828 bytes, sha256 070BDC91...CDF.

Deferred/limits (tracked in issue #39 and PR notes): #3 separate solids in one body still
pour/vent only over the first; Auto guard remains heuristic (100 faces / mesh "other" /
cylinder-sphere radius probes; spline/cone/torus hollow curves and some <=100-face heavy
B-reps can still hang or refuse); SMLib loft check is fail-fast so guarded runs/validation
reduce but cannot prove acceptance for unseen shapes; padding makes layers conservative
(thicker, never thinner).
