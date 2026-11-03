---
adventure: workshop
author: session-desk
created: 2026-11-03
sources:
  - ../../Cargo.toml
  - ../../src/cli.rs
  - ../../src/lib.rs
  - ../../docs/vtrace/INTERFACES.md
---

# QUEST session desk build and use

The session desk runs QUEST's original Rust session commands, sequential seeded
dice and synthetic AI-DM host over inputs held in your browser tab. It is private:
use authenticated repository artifacts and serve them over loopback. Repository
visibility and the existing software/content/third-party grants still apply.

## Use the desk

The practice packet runs immediately. Start proposes `state/session.json`; review
and **Apply proposed changes to this packet** before using status or set-route.
Binding proposes `adventures/synthetic/module.md` from the supplied room files.
**Open supplied checkpoint example** demonstrates resume with explicit checkpoint,
session and inbound-response files. Resume can propose updates and checkpoint
deletion. A successful command does not establish prep review or session closeout.

Seeded dice processes an editable sequence from your seed. Rust retains native
advantage/disadvantage/bless behavior, complete rolled values, errors and position.
The AI-DM tab runs the original deterministic opponent; each successful turn puts
Rust's returned save into the next request. Open an AI-DM save text file to resume.
This is the synthetic table, separate from campaign session files or LLM narration.

**Original file bytes**, **current request JSON**, **exact sent request** and
**complete answer JSON** are different downloads. Upload bytes remain downloadable
after invalid UTF-8, input refusal, read timeout or unavailable WASM. Current JSON
is re-encoded from the editor; the sent request retains its exact submitted text.
Native stdout/stderr, proposed files and AI-DM save text have separate downloads.
Large previews are shortened with a notice; complete downloads retain all output.

Inputs and results stay in memory. Reset discards the current packet and upload
reference. Closing the tab discards local state: download anything you want to keep.
Editing inputs or cancelling invalidates previous results and terminates the worker.
Retry after a runtime failure sends the same pending request, including an upload.
Read, worker startup and compute deadlines are five, ten and eight seconds.

## Rebuild the Rust core

Use a clean isolated checkout and preserve ignored owner Cargo overrides in the
canonical checkout. Rust 1.95.0 with `wasm32-unknown-unknown`, Python 3.12+, Node 22
and wasm-bindgen CLI **0.2.127** are required. All crates use committed lockfiles.
The original native dependency graph is retained; the portable graph excludes
native graphics and checks its own licensed MUDDLE/RUNE/RALLY pins and notices.

```powershell
$env:CARGO_TARGET_DIR = 'C:/src/.tracker-cargo-target'
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
python browser/session-desk/build-core.py --bindgen C:/tools/wasm-bindgen.exe
python browser/session-desk/build-preview.py
cd browser/session-desk
npm ci --ignore-scripts
npx playwright install chromium
npm test
```

`build-core.py` reconstructs eleven exact original native files outside Git,
compiles their original locked graph, runs thirteen original tests, captures the
original CLI twice and builds an independent typed oracle. It checks the portable
native and actual WASM outcomes, refusals and memory limit. Windows reference
pathname display differences are limited to ten named fixture lines; raw native
reports and every proposed file/deletion remain intact. Linux rebuilds its own
original controls and needs no path normalization.

`build-preview.py` produces `target/session-preview/QUEST/`. Serve its parent:

```powershell
python -m http.server 8787 --directory target/session-preview --bind 127.0.0.1
```

Open `http://127.0.0.1:8787/QUEST/`. A development preview is labelled and does not
claim a complete source ZIP, notice inventory or qualified release package.

## Build the private release package

After committing the source and passing the core and browser checks, build the
preview again so its commit identity matches the clean checkout. Packaging uses
exact Git blobs and modes, preserving original license bytes and generating the
complete `source/QUEST-source.zip`, target dependency notices and Rust notices.

```powershell
rustup component add rust-docs --toolchain 1.95.0
python browser/session-desk/build-preview.py
python browser/session-desk/package-private.py
python browser/session-desk/verify-package.py --git-root .
python browser/session-desk/verify-source.py --bindgen C:/tools/wasm-bindgen.exe
```

The output is `target/session-release/QUEST/`. Serve `target/session-release` over
loopback and open `/QUEST/`. The private workflow uploads
`session-desk-private-demo` and `session-desk-core-qualification` for 90 days;
download an actual successful run with your existing repository access:

```powershell
gh run download <successful-run-id> --repo giodl73-repo/QUEST -n session-desk-private-demo -D quest-private-demo
python -m http.server 8787 --directory quest-private-demo --bind 127.0.0.1
```

The complete source ZIP can rebuild the core and development preview outside Git.
Its source record verifies every delivered file and mode. The source replay runs
the original native controls, actual WASM and browser suite with fresh native
compilation. It proves reproducibility of the checked behavior, without claiming
bit-identical binaries between build hosts. Final delivery additionally requires
qualifying the actual default-branch artifact, its access boundary and served
bytes. An expired artifact requires rebuilding and requalifying its replacement.

## Input and authority boundaries

Rust admits at most 2 MiB of request text, 128 packet files and 1 MiB of file
contents, with 128 KiB per file, 2048 lines and 4096 bytes per line. Logical paths
are bounded ASCII relative paths with no parent traversal or file/directory
collision. Virtual IO uses case-sensitive logical order and explicit errors,
without host fallback or an assertion of full native-filesystem equivalence.
JSON state/checkpoint/event/inbound numbers have magnitude at most one million.
Dice permits 128 rolls per sequence, 128 dice per expression, one million sides
and modifier magnitude one million. Play admits a 64 KiB save and 128 combined
saved/new commands; checkpoint counters have magnitude at most one million.
Native invalid expressions and commands remain native reports. Admission refusals
have no partial report; IO failures retain the native command's report behavior.

Campaign continuity, persona/prep reviews, observed playtests, complete session
closeout and rubric/style ratification remain product process gates. Supplied
saves are not authenticated history. Existing native graphics advisory
GHSA-gg76-hg3v-5q6c remains open and is excluded from the portable closure.
