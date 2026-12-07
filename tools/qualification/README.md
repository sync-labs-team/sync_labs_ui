# Local native qualification probe

This tool is an evidence collector, not a catalog promotion gate. A catalog entry remains a **candidate** until its required states, interaction, accessibility, checker outcomes and human approval are independently reviewed. Native backend observation is narrower than visual correctness, hardware acceleration or cross-platform support.

## Run

Build the existing showcase using its locked dependencies and the Rune tooling feature (use the machine's build queue):

```sh
cargo build --release --locked --offline -j 1 -p sync_labs_ui_rune --example vitrine --features rune/tooling
python -B tools/qualification/test_qualify.py
python -B tools/qualification/qualify.py --ledger /path/to/new/ledger.tsv
python -B tools/qualification/qualify.py --exe target/release/examples/vitrine --out /path/to/new/evidence --id 01 --mode cpu --mode gpu --mode auto --mode hybrid --theme dark --native
```

`qualify.py` exits 0 only when every selected scene/mode ends with a native verdict other than `failed`, `unproven` or `unexpected-path`; it exits 1 if any does, or if the run stops early (memory pressure) and leaves coordinates missing. Output is unchanged; a non-zero exit never means evidence was discarded. On Windows use the `.exe` suffix. The selected executable must match the reviewed source and lockfile. The path may point to an audited alternate Cargo target directory. Use a **new task-owned** evidence directory. The runner verifies all declared primary scenes (Theme plus the contiguous IDs from crates/xtask/catalog-last-id.txt) and the statically mapped registered state scenes against `--list-scenes`, then runs each selected ID/mode in a separate native process. It samples actual renderer kind exposed by `Cx`, first-presentation and CPU/GPU work marks, records adapter notes (hardware versus software must be separately confirmed), waits a bounded interval after readiness (default 2s CPU/GPU/hybrid, 5s Auto, 12s with capture; `--seconds 1..15`) and closes only the launched app. A timeout is a failure, not evidence of successful startup. Do not use native flags or headless defaults as renderer proof. Native `--trace --frames` is not used here: it is not symmetric through the Win32 CPU drawing path on the pinned Rune revision.

Each selected scene gets one independent deterministic headless PNG/tree using the selected theme and size, and one separate hybrid composition capture if requested; these are **not** screenshots of the native window, nor native OS accessibility inspection. For a state variant add `--state EXACT_SCENE` and use one ID per invocation. Use `--all --all-states` for the catalog union; primary scenes are not counted twice. `--capture-owned` optionally reads only the exact launched Windows HWND by PID/executable and captures client pixels using PrintWindow; uniform/failed image is unreliable evidence. It reads OS UIA separately and never captures the desktop or sends global input. Repeat both themes and appropriate sizes. The application itself validates any unsupported scene through the separate runtime scene inventory.

## Verdicts

- `cpu-observed`: CPU view and CPU first frame plus first presentation, with no observed handover/GPU completion in this finite window. Not a universal CPU promise.
- `gpu-observed`: GPU view, device, GPU work done and first presentation. Adapter notes/counters must establish whether the device represents actual hardware.
- `transition-observed`: Auto observed CPU and GPU views/marks and explicit successful handover. This is not continuous hybrid rendering or pixel parity.
- `cpu-observed-no-handover`: Auto observed a CPU presentation during the window; GPU device acquisition alone is not transition. If `gpu.window.failed` appears, retain the why note. No assumption of permanent fallback.
- `unexpected-path`, `failed`, `unproven`: contradictory backend evidence, failed/timeout process, missing decisive observations. Never count as a passed gate.

Hybrid adds a separate explicit 64x24 CPU surface to the existing scene. The CPU writes two independent RGBA artifacts (initial and updated) in the native run; stable image key and updated label are observable. `coexistence-evidence-no-native-tile` means CPU bytes and native wgpu/present plus separate headless image semantics, but no native tile proof. `composition-observed` additionally requires exact client pixel samples and updated OS UIA image label. This is not Auto switching nor CPU rendering of every component. Native pixels, checker, replay and whole-entry qualification are intentionally initially `unproven`. Offscreen screenshot/AX is separate. Real platform proof must be collected on that platform; do not infer Web/mobile/Linux/macOS support from the Windows probe.

The existing checker keeps its original semantics. Run its scene matrix and save the reports separately, then join by exact revision, ID/state, theme/size. Validate native screenshots and OS accessibility only using the launched test-owned window and approved desktop method; do not identify or automate unrelated apps.

## Historical checker evidence index

Use `matrix.py` to reconcile an existing checker report and retained artifacts with the exact reviewed source checkout. It requires the full revision, clean tracked source, and report hash equality with the capture directory. Example (paths illustrative):

```sh
python -B tools/qualification/matrix.py --source /path/to/sealed/checkout --revision FULL_40_HEX --report /path/to/report.json --captures /path/to/retained/ui-check --out /path/to/new/index.json --provenance-note "exact test and seal provenance"
```

The schema separates one row per unique registered scene from the original catalog component ID. A primary scene is included in the state union; do not count it twice. Indexed checker artifacts carry hashes, viewport, scale and AX role counts. A retained normal pair must be structurally valid and within the report's time window. Tab/reduced-transparency artifacts are indexed where present, not manufactured. Checker findings, warnings, low coverage and global summary remain explicit. A scene absent from a findings list is not by itself proof of coverage. `historical-artifacts-and-report` means the two normal captures and the report agree in scope, not universal qualification or successful native replay. Exact literal Harness/unit-test references are only source pointers, not automatically passed tests.

The original checker report can identify its own revision differently from the tested app source if the candidate was tested before the commit. Preserve that discrepancy and the independent sealing evidence in the provenance note; do not rewrite the report or claim final unified qualification from a prior base. Native observation, OS AX, native pixels, replay and human approval remain independent fields.

## Aggregate native observations

After running the exact sealed source and executable, retain each run directory. The aggregator rechecks revision, executable SHA, source fingerprints, native marker verdicts and retained headless/CPU-surface artifacts. It refuses to mix different revisions and keeps duplicate attempts for review instead of replacing earlier failures.

```sh
python -B tools/qualification/summarize.py --revision FULL_40_HEX --exe-sha256 FULL_SHA256 --theme dark --size 1280x800 --run /path/to/run --out /path/to/new/native-index.json
```

`--run` can repeat for independently retained partial runs with identical revision, executable and source fingerprints. A missing coordinate remains `unproven`. On Windows the runner refuses a new child below 1200 MiB available physical RAM and stops only its own child below 1024 MiB. Do not start a full matrix alongside competing heavy jobs; preserve partial evidence if memory prevents continuation.

Supply `--test-log` to `matrix.py` for retained matching unit/Harness logs. Candidate component test references are based on implementation module or exact symbols in test source. An exact unique passed test-name match in the provided log is historical evidence of that test, not proof of every interaction in the scene. Static Divider has no component pointer replay; geometry/semantics remain required. Other missing actions or replays are explicit, not automatically marked N/A.

For an explicit modal isolation review, pass the previously revalidated strict native index and its retained run roots (in the same order). This does not alter original verdicts:

```sh
python -B tools/qualification/modal_evidence.py --index /path/to/native-index.json --run /path/to/run --out /path/to/new/modal-index.json
python -B tools/qualification/test_modal_evidence.py
```

The derivation requires exact result and semantic artifact hashes, CPU byte checks already revalidated by the native index, an inert underlying image omitted from AX, and an actually active non-inert modal. It never infers native tile pixels or global qualification.