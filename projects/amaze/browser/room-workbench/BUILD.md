# Room workbench

The private workbench contains the portable harness and editable worker-based UI.
Use a dated qualified artifact, or run the package/replay checks below before
adopting a new build. No public deployment is authorized. The GitHub Actions
workflow uploads only from a private repository.

Requirements: Rust 1.95.0 with `wasm32-unknown-unknown`, Python 3.12 or later,
Node 22, and the exact wasm-bindgen CLI 0.2.127. Use an isolated checkout without
local Cargo patches. The canonical checkout may contain owner-generated patches;
leave those unchanged. Every Rust dependency is a Cargo registry dependency or
an immutable Git revision, with no TRACKER-relative build dependency.

```powershell
$env:CARGO_TARGET_DIR = 'C:/src/.tracker-cargo-target'
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
python browser/room-workbench/build-core.py --bindgen <absolute-wasm-bindgen-0.2.127-path>
```

The shared Cargo target is a cache, not a source artifact. Do not clean it as part
of this recipe. Without an explicit override, the recipe uses this repo's
`target/cargo` folder. It compiles an independently reconstructed original native
CLI, twice exercises frozen controls, compiles the packet adapter for native and
WASM execution, and checks complete responses. Generated bindings and receipts
stay in `.cache/`. The actual WASM memory maximum is checked at 128 MiB.

Run the native packet adapter without a browser:

```powershell
$amazeCli = Join-Path $env:CARGO_TARGET_DIR 'release/amaze-workbench-cli.exe'
python browser/room-workbench/run-packet.py --exe $amazeCli --input browser/room-workbench/synthetic-packet.json
```

The input is a JSON object with `args` (the original CLI arguments) and `files`
(unique logical packet paths mapped to UTF-8 text). The response retains complete
native stdout, stderr, exit status and proposed files. Protocol/admission refusals
have no partial report. Native policy failures remain reports with their native
exit status. The CLI wrapper exits 2 for a refusal and 0 when it returns a native
report; inspect `exit_code` inside that report for the original command result.

Packet limits are 2 MiB request UTF-8, 128 files/1 MiB total text, 128 KiB per
file, 2,048 lines and 128 table lines per file, 4,096 bytes per line, 64 beats,
timing/build/count values up to 1,000, and beat references up to P1000. Commands
allow 96 arguments of 512 UTF-8 bytes, at most 128 simulation runs and numeric
timing/count arguments up to 1,000; seeds remain native u64 strings. Logical
paths use bounded ASCII components and cannot contain parent/absolute paths or
file/directory collisions. These are browser execution bounds, not new native
policy validity rules. Unsupported/missing packet paths have explicit packet IO
errors and never fall back to the laptop filesystem. A record proposal never
updates the real repository. See [source/access scope](SOURCE-SCOPE.md).

Packet JSON is strict: a leading BOM, invalid UTF-8 or opaque input can be refused.
The UI retains the exact original file bytes separately, even after a refusal,
read/runtime failure or oversize rejection. Current packet/request exports are
separate from those original bytes; no silent BOM removal or file rewrite occurs.

The original 94 tests remain under `tools/amaze-harness`. The portable library
does not rerun native filesystem unit tests through the in-memory adapter;
independent subprocess/original-source controls exercise the actual portable
execution path instead. Existing native style warnings are recorded in the role
review without suppression. Raw Windows controls stay retained; only known
synthetic-room pathname display cells/prefixes use POSIX separators in the WASM
comparison. Exact original policy/output/proposed-file bytes otherwise match.

## Browser preview and package

From the repository root, after the core build:

```powershell
python browser/room-workbench/build-preview.py
npm ci --ignore-scripts --prefix browser/room-workbench
```

From `browser/room-workbench`, install Chromium once with `npx playwright install
chromium`, then run `npm test`. The suite checks all 93 real-worker controls plus
own inputs, all sixteen questions, full exports, record proposals, exact original
file bytes, native/protocol failures, stale reads/workers, read/start/compute
deadlines, cancellation/retry, inert text, finding links, keyboard and 390px
readable tables. Root-relative project-site assumptions are avoided.

Commit source before packaging; the builder requires a clean Git checkout.
Ensure `rustup component add rust-docs --toolchain 1.95.0` has supplied the original
Rust runtime notices. Save the JSON browser receipt to
`browser/room-workbench/.cache/browser-qualification.json`, then from the repo root:

```powershell
python browser/room-workbench/package-private.py
python browser/room-workbench/verify-package.py --git-root .
python browser/room-workbench/verify-source.py --bindgen <absolute-wasm-bindgen-0.2.127-path>
python -m http.server 8787 --directory target/room-release --bind 127.0.0.1
```

Open `http://127.0.0.1:8787/AMAZE/`. The verified private demo artifact contains
the `AMAZE` folder at its root and can be served in the same way without Rust.
Download it with `gh run download <qualified-run-id> --repo giodl73-repo/AMAZE
-n room-workbench-private-demo -D amaze-private-demo`, then serve that directory.
The exact qualified run and 90-day expiry belong in TRACKER's adoption receipt;
an expired/replaced artifact requires a rebuild and requalification.

The source ZIP preserves every tracked Git blob and file mode, complete original
manifests/locks and grants, plus a source record. A fresh source replay extracts
outside Git, verifies every body/mode, touches first-party Rust, reconstructs the
original native reference, reruns actual WASM controls, runs 94 native tests in a
distinct profile, and executes all 21 browser cases. Source-path/platform binary
identity is not claimed. Native/oracle-only references are separate from actual
portable runtime/build notices; native GUI binaries/upstream source are not
redistributed in this package.
