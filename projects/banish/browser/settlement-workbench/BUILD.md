# BANISH private design desk

This document specifies the build/delivery contract. Core and browser checkpoints
are in the private-WASM wave. Complete source/notices, outside-Git replay and exact
candidate/main artifact receipts are required before delivery qualification.

Requirements: Rust 1.95.0 with wasm32-unknown-unknown, Git, Python 3.12+, Node 22,
PowerShell and wasm-bindgen CLI exactly 0.2.127. Build from this repo or its
complete source archive, never from a TRACKER-relative Cargo patch. The original
native lock stays unchanged. Public Git dependencies are immutable for the new
portable crate and original oracle. Optional CARGO_TARGET_DIR can point to an
existing shared cache; do not clean another session's target.

From the repository root:

```powershell
python browser/settlement-workbench/build-core.py --bindgen <absolute-wasm-bindgen-path>
python browser/settlement-workbench/build-preview.py
python -m http.server 49306 --directory target/settlement-preview --bind 127.0.0.1
```

Open http://127.0.0.1:49306/BANISH/. A file:// page does not support WASM workers.
The preview is explicitly labelled and lacks a qualified full-source package.
Complete packaging/private download instructions follow in the delivery pulse.

Original baseline: eight native tests, nine launcher readiness policy commands,
ten-game validator, MUDDLE CLI save, formatting, 448 twice-frozen independent
typed values. Native JSON fields are independently translated from original
Debug values and checked exactly, including floating-point bits. Licensed host
compatibility also runs the six original host tests against the portable MUDDLE
revision. Actual compiled WASM matches 491 complete native responses. None of
these counts alone qualifies browser/source delivery or promotes game claims.

Request transport v1 rejects unknown/duplicate fields and is private to BANISH.
Limits: 256 KiB UTF-8 request JSON, 128-byte seeds, 20 years, 64 runs; comparisons
require 24..64 runs explicitly, rather than silently clamping to the CLI minimum.
Single uses the direct native seed; batches append native run indices. Native
RALLY identities also include variant/profile and affect the random stream.
No client-side reimplementation of simulation, comparison or host rules occurs.

Save/command bounds and licensing/source limitations are in SOURCE-SCOPE.md.
The worker has a 10-second startup and 8-second compute deadline, save reads
have a 5-second deadline, and WASM memory is capped at 64 MiB. Changes, cancellation
or failure invalidate stale exports. Original file downloads remain independent
from engine success. Full native saves and original source bytes are distinct.


The canonical TRACKER submodule may have a generated, ignored `.cargo/config.toml`
with local sibling patches. The qualification runner refuses such patches rather
than changing that owner configuration. Use the isolated child checkout or full
source ZIP for reproducible qualification. Source archives exclude ignored local
configuration. Original native development can continue using its own overrides.


## Complete source, notices and replay

From a clean committed isolated checkout after core and preview builds:

```powershell
cd browser/settlement-workbench
npm ci
npx playwright test
cd ../..
python browser/settlement-workbench/package-private.py
python browser/settlement-workbench/verify-package.py --git-root .
python browser/settlement-workbench/verify-source.py --bindgen <absolute-wasm-bindgen-path>
```

The complete source archive contains every Git blob/mode and a source-record
manifest with fixed ZIP timestamps. It is a mixed-scope provenance archive,
including original reference data, licenses and exact native/oracle manifests
and locks. The separate dependency index covers the actual portable target
runtime/build closure and original notices at immutable revisions. Native/oracle-
only historical dependency references are inventoried separately; their binaries
and third-party sources are not distributed by the browser package.

Source replay extracts outside Git, verifies every source byte/mode, touches
first-party Rust and uses a distinct banish-replay profile to avoid stale shared-
cache manifest paths. It reruns eight original native tests, six licensed-core
host tests, 448 original full typed values, independent complete field/float-bit
projections, 491 native/WASM responses, three raw stdin refusals and 22 browser
cases. Binary identity across platforms/source locations is not claimed.

Set BANISH_SITE_DIR=../../target/settlement-release from the workbench folder
for final-package browser checks. `verify-package.py --site <BANISH-folder>
--base-url http://127.0.0.1:49306/BANISH/ --git-root <checkout>` verifies every
served file and complete source archive against the selected commit.

## Private download on another computer

The [private workflow](https://github.com/giodl73-repo/BANISH/actions/workflows/settlement-workbench.yml)
checks event and live privacy before build/upload. It does not deploy public
Pages. Sign into an authorized GitHub account and select a successful main run
for the desired commit:

```powershell
gh run list --repo giodl73-repo/BANISH --workflow settlement-workbench.yml --branch main --status success
gh run view <run-id> --repo giodl73-repo/BANISH --json headSha,conclusion,url
gh run download <run-id> --repo giodl73-repo/BANISH --name settlement-workbench-private-demo --dir banish-demo
python -m http.server 49306 --directory banish-demo --bind 127.0.0.1
```

Open http://127.0.0.1:49306/BANISH/. Check build.json commit against the selected
run head SHA. Source ZIP, WASM and original notices share the same private access
boundary. Artifacts expire after 90 days; rebuild and requalify replacements.
The settlement-workbench-qualification artifact contains raw machine evidence
and browser/source-replay receipts. A green workflow is not production launcher,
adopted gamepack, player-balance or historical-license certification.

The detailed WD-01..WD-08 contract is docs/vtrace/WASM-DESIGN-DESK.md in the full
source archive. Original source files, root Cargo lock and all native contracts
remain retained. Source/visibility/dependency/save/renderer/delivery changes need
fresh scoped review and compatibility evidence.
