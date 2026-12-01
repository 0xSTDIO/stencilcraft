# ADR 0002: UI module structure of the desktop app

- **Status:** Accepted
- **Date:** 2026-11-30
- **Phase:** 2.2 (UI Module Decomposition)
- **Deciders:** StencilCraft maintainers

## Context

`apps/stencilcraft/src/main.rs` held the whole shell of the desktop app: preferences, the
dock workspace, the `StencilApp` state, one very large `impl StencilApp`, the unit tests and
the egui kittest harness. Phase 2.2 moved the code that this branch added (the Geometry,
Operations and Profiles UI) into its own files and split its longest functions. The rest of
`main.rs` is upstream code and was not touched. This record states what is left, in what
order to untangle it, and when a library crate would be worth it.

Every figure below is labelled `measured` (a command run on this branch at the end of the
phase, with the command named) or `estimated` (from the pre-phase research, not re-run).

### State of `main.rs`

Measured with `wc -l`, `grep` and line-range arithmetic on `apps/stencilcraft/src/main.rs`
at the end of Phase 2.2. The "before the phase" column is `estimated (research, pre-phase)`
except where noted.

| Area | After the phase (measured) | Before the phase (estimated (research, pre-phase)) | What it holds |
|------|----------------------------|-----------------------------------------------------|---------------|
| Whole file | 11,627 lines | 14,929 lines (the pre-phase file measured with `wc -l` is also 14,929) | |
| Imports, `mod` list | about 116 lines | about 110 | `use` lines and 51 `mod` declarations |
| Preferences | about 213 lines | about 212 | `UserPrefs`, `OpPopupModifier`, `PanelMode`, `Settings` impl |
| Input and geometry free functions | about 369 lines | about 370 | arrow step, replicate shortcut, `DragMods`, snap helpers, guide edit, `drag_box` |
| Tool and menu enums | about 367 lines | about 365 | `ActiveTool`, `build_tool_slots`, `TopMenuAction`, `apply_edit` |
| Small shared helpers | about 107 lines | about 105 | `live_number`, `committed_number`, mat and model labels, `machine_paths` |
| `main()` | 170 lines | 171 | window, runtime and control channel setup |
| Dock workspace | about 178 lines | about 177 | `WorkspacePanel`, `WorkspaceContent`, permissions, labels, `CanvasViewCommand` |
| `StencilApp` state | about 414 lines, 175 fields | about 414 lines, "about 136 fields" | fields, `KerfPreviewCache`, `SendTab`, default and starter workspaces |
| `impl StencilApp` | about 6,035 lines, 91 methods | about 7,967 lines, 127 methods | everything the app does |
| `impl eframe::App` | about 105 lines | not itemised | frame loop |
| `mod tests` | 3,536 lines, 81 tests | 3,537 lines, 81 tests | unit tests on `use super::*` |
| Test module declarations | about 14 lines | about 810 lines (estimated: declarations plus the in-file kittest harness) | `mod specs;`, `mod ui_e2e;` |

Notes on the table:

- Field count: `grep` over the `StencilApp` struct body counts 171 `pub` fields and 4 fields
  without `pub` (175 in total), `measured`. The same count on the pre-phase file gives the
  same 171, so the research figure of "about 136" was an `estimated` undercount, not a
  change made by the phase. The phase removed no field and added none.
- Methods: 91 `fn` in the `impl StencilApp` block remain (`measured`), against 127 before
  (`estimated (research, pre-phase)`; the same count on the pre-phase file also gives 127).
  The 36 methods that left are the ones now in the new modules.
- `UserPrefs` has 53 `pub` fields in its struct body (`measured`); the research text said
  "about 110", which matches its line count (107 lines), not its field count.
- The file shrank by 3,302 lines (`measured`: 14,929 to 11,627). Of those, about 800 are the
  kittest harness (now `ui_e2e.rs`) and the rest is the Geometry, Operations and Profiles
  code.

### Longest functions still in `main.rs`

`verify-move.sh fnlen` (a `awk` function-length scan), `measured`:

| Function | Lines |
|----------|-------|
| `canvas_body` | 1,334 |
| `handle_menu_action` | 532 |
| `send_tab` | 463 |
| `handle_keyboard_shortcuts` | 318 |
| `inspector` | 314 |
| `options_bar` | 311 |
| `top_panel` | 101 |
| `tools_panel` | 89 |
| `status_bar` | 79 |

`canvas_body` has the same length as the pre-phase `estimated (research, pre-phase)` figure
of 1,334 lines: this phase did not touch it.

### Modules next to `main.rs`

51 `.rs` files sit in `apps/stencilcraft/src/` (`measured`, `ls apps/stencilcraft/src/*.rs`),
of which 9 were created by this phase. 35 of them mention `StencilApp` and 33 contain an
`impl StencilApp` block (`measured`, `grep`). Phase 2.2 added these nine files:

| File | Responsibility |
|------|----------------|
| `rows.rs` | row keys, row sources and drag payloads of the Geometry and Operations lists |
| `operation_actions.rs` | operation helpers on `StencilApp`, including `select_exact` |
| `bulk.rs` | bulk operation creation and select-similar |
| `profiles_panel.rs` | the Profiles panel and profile file I/O |
| `profile_popovers.rs` | profile popovers |
| `operation_popovers.rs` | operation popovers and the colour picker body |
| `geometry_panel.rs` | the Geometry panel, split into named steps |
| `operations_panel.rs` | the Operations panel, split into named steps |
| `ui_e2e.rs` | the kittest harness (test only) |

They are `measured` at 3,605 lines in total (`wc -l`).

### Coupling problems

1. `StencilApp` is an all-`pub` god struct: 171 of its 175 fields are `pub` (`measured`),
   and every UI function takes `&mut self`, so a panel cannot be tested without building the
   whole app.
2. One large `impl`: 91 methods and about 6,035 lines remain in the root `impl`
   (`measured`). `canvas_body` mixes painting, hit-testing, pointer state machines and command
   dispatch in one function.
3. Sibling modules reach into `crate::StencilApp` and its `pub` fields directly. 35 files
   mention `StencilApp` (`measured`), so the root struct is the de facto API and moving a
   field breaks many files.
4. `mod tests` (3,536 lines, 81 tests, `measured`) and `ui_e2e` use `use super::*` and
   private root items, so moving a root item can break tests in silent ways.
5. `UserPrefs` (53 `pub` fields, `measured`) shares a file with window and dock state.
6. Selection lives in several places: `selected_shape` and `selected_shapes`,
   `geo_selection`, `op_selection` (three field families, `measured` by `grep` over the
   struct) plus `selected_group()`, which is a method derived from `selected_shapes`, not a
   field. Related state sits in `entered_group`, `selected_image` and `path_selection`.
   Research listed four field families; the method is the fourth item, not a field.

## Decision

### What Phase 2.2 did for our code

- The code that this branch added went into the eight feature files and the harness listed
  above, as flat files next to `panels.rs` (the existing convention), one `impl StencilApp`
  block per feature.
- Moves were one commit each with no behaviour change (AGENTS 8); the long functions were
  then split into named steps in separate refactor commits.
- Items moved across files use `pub(crate)` and nothing wider. In the phase diff
  `git diff <phase base> HEAD -- apps/stencilcraft/src` there are 77 added lines that contain
  `pub(crate)` (`measured`); this counts moved declarations as well as real visibility
  bumps, so it is an upper bound. No line in `main.rs` changed visibility (`measured`: 0
  added `pub(crate)` lines in `main.rs`). The research figure was "about 20 bumps"
  (`estimated (research, pre-phase)`).
- Verification was "identical to the saved baseline": sorted test list, Gherkin summary,
  clippy output set, `cargo fmt`, `cargo xtask layers`, and a move-purity diff.

### Target module map for the rest of `main.rs`

Proposal, in extraction order. The first rows are the cheapest and the last is the hardest.

| Order | Module | Content | Coupling to untangle |
|-------|--------|---------|----------------------|
| 1 | `prefs` | `UserPrefs`, `PanelMode`, `OpPopupModifier`, `Settings` impl | none, these are types; serde field names must not change |
| 2 | `workspace` | `WorkspacePanel`, `WorkspaceContent`, panel specs, permissions, labels, default and starter layouts | `body()` calls the panels |
| 3 | `control_requests` | control-request parsers, `request_screenshot` | pure functions |
| 4 | `status_bar`, `send_tab`, `hardware` | status bar, Make tab and hardware jobs | `SendTab`, `HardwareResult`, the `send` fields |
| 5 | `inspector` | `inspector_panel`, `inspector` | selection fields |
| 6 | `options_bar`, `tools_panel`, `top_panel` | tool options, tool rail glue, top panel | tool state |
| 7 | `imports` | SVG and image import, trace, new document | engine commands |
| 8 | `selection`, `clipboard`, `snap` | selection and clipboard methods, `snap_*` | shared by canvas and shortcuts |
| 9 | `shortcuts`, `menu_actions` | `handle_keyboard_shortcuts`, `handle_menu_action` | call almost everything |
| 10 | `canvas` (`paint`, `interaction`, `drag`) | `canvas_body` split into stages | last: highest coupling |
| 11 | tests | `mod tests` cases moved next to their module | after each module exists |

`canvas` and `selection` are deliberately late: both are read by the shortcuts and menu
code, so extracting them early would force wide visibility changes twice.

### Rules for later phases

- One area per phase; one move per commit.
- Moves stay separate from changes (AGENTS 8). A move changes only paths and visibility.
- Same verification recipe as this phase: sorted test list, Gherkin summary, clippy set,
  `cargo fmt`, `cargo xtask layers`, and the move-purity diff against the previous commit.
- Fields stay on `StencilApp` until the area that owns them is gone; then group them into a
  per-feature state struct.
- No line numbers of `main.rs` in documents; name functions.

## Known baseline failures

These were red before Phase 2.2 and are red for the same reasons after it. The acceptance
method was "identical to the saved baseline", not "green" (AGENTS 33). Baseline values come
from the files saved at the start of the phase.

- Four Gherkin scenarios fail (`gherkin: 51 passed, 4 failed, 0 gaps open, 0 skipped`):
  - `inspector.feature:7` the inspector shows the effective operation of the selected shape
  - `inspector.feature:14` selecting an operation shows it in the inspector
  - `menus_and_panels.feature:7` the Window menu offers the Geometry and Operations panels
  - `menus_and_panels.feature:12` the Window menu offers the Profiles panel

  This is a gap between the specs and the UI on this branch. The phase deliberately did not
  touch it. These scenarios run inside the single unit test `specs::gherkin_specs`, so
  `cargo test -p stencilcraft` reports 223 passed and 1 failed out of 224 (`measured`).
  Since then: the two Panels scenarios pass (the headless harness now draws the menu bar
  inside the window, and the Window menu lists Geometry, Operations and Profiles); the two
  Inspector scenarios are tagged `@gap` in `inspector.feature`, because the Properties
  panel does not show a shape's operations yet, so the baseline run is green.
- Clippy: `cargo clippy --workspace` fails on `chunks_exact(3)` in a test of
  `crates/ui-egui/src/lib.rs` (`clippy::chunks_exact_to_as_chunks`, the `lib test` target of
  `stencilcraft-ui-egui`). That line comes from an upstream commit that is an ancestor of
  the branch base; it is upstream code and was left as it is. New lints in rustc 1.100 are
  the cause of this class of failure.
- `cargo xtask ci` was red before the phase and is red for the same reasons after it.
  `cargo fmt` and `cargo xtask layers` pass in both states.

## Risks

- **Visibility churn.** Our code needed `pub(crate)` on moved items (at most 77 lines,
  `measured`, see above; `estimated (research, pre-phase)` about 20 real bumps). For the
  rest of `main.rs`, expect far more (`estimated`: 150 or more), because 35 files touch the
  root struct.
- **Glob imports in tests.** `use super::*` in `mod tests` and in `ui_e2e` hides which root
  items a test needs; moving an item can fail to compile far from the move.
- **Merge conflicts.** The rest of `main.rs` is upstream code, so each extraction conflicts
  with any in-flight upstream edit of the same area. Coordinate and move one area in one
  session.
- **Toolchain lint drift.** New rustc releases add lints; the baseline already fails on them.
  Do not read a new lint failure as a regression until it is compared with the baseline.
- **`UserPrefs` serde compatibility.** Never move, rename or retype `UserPrefs` fields when
  extracting `prefs`; saved settings files depend on the field names.
- **wasm `cfg` pairs.** Several functions have `cfg` pairs for native and wasm; moving one
  half without the other breaks the wasm build, which `cargo xtask ci` checks.

## Trigger for a library crate

Proposals, not measured requirements. Split the UI into a library crate (for example
`crates/stencilcraft-app-ui`) only when at least one of these holds:

1. The incremental rebuild of the binary stays above about 30 s. Measured on this machine
   after `touch apps/stencilcraft/src/main.rs && cargo build -p stencilcraft`: 39.5 s wall
   (dev profile, `measured`, one run, not a guarantee). The research and context noted about
   9 s (`estimated`), so this threshold is already crossed by the measurement.
2. A second binary (for example a wasm shell or a test tool) needs the panels.
3. Per-panel unit tests have to run without building the whole binary.
4. `StencilApp` fields have been grouped into feature state structs, so a crate boundary has
   a narrow surface.

Do not split before the fourth holds: with 171 `pub` fields (`measured`) on one struct a
crate boundary would expose all of them and move the coupling instead of removing it. This
is why the first threshold, although crossed, does not trigger the split on its own.
Layering stays enforced by `cargo xtask layers`. Generic widgets found during extraction
belong in craft-libs as their own change (AGENTS 9).

## Consequences

- The Geometry, Operations and Profiles UI now lives in named files with named steps; their
  longest functions are 103 lines (`geometry_tree`) and 98 lines (`apply_operation_events`),
  and the `operations_panel` entry is 58 lines (`measured`, function-length scan of the two
  files). The remaining large functions in `main.rs` are listed
  above and are unchanged.
- `main.rs` is 3,302 lines shorter (`measured`) but is still the largest file and still holds
  the god struct.
- What stays hard: the struct is still all-`pub`, `canvas_body` is still 1,334 lines, and the
  tests still depend on root privates. Each later extraction is a separate, conflict-prone
  change.
- Follow-ups, not planned here:
  - `select_exact` is general selection logic and belongs in a future `selection` module. It
    sits in `operation_actions.rs` for now by operator decision.
  - `colour_picker_body`, `OpSource` and `GeoSource`, and the palette are candidates for
    craft-libs as their own PR (AGENTS 9); they were not moved here.
  - The pointer to `main.rs` in ADR 0001 is stale; it is left as it is.
