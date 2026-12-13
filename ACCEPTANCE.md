# RULEYARD acceptance record

RULEYARD provides shared entry points for games, puzzle tools, and
simulations. The [project index](projects/README.md) identifies each owning
project. The representative acceptance workflow uses HUNT's synthetic
planner fixture and its independent native simulator.

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Open the [HUNT planner](https://giodl73-repo.github.io/RULEYARD/hunt/) from NETWORK and standalone at mobile width. Run the bundled example by keyboard. | The Rust worker reports the synthetic-reader seed and 12 runs. The download matches the displayed result. | Passed in Chromium. See [HUNT acceptance](projects/acceptance/hunt.md). |
| One failure and recovery | Set runs to zero and submit, then restore the original assumptions and rerun. | The planner keeps the draft, rejects the count, and disables stale downloads. Recovery restores the exact request and report. | Passed. The recovered request matched the original assumptions and the report matched the initial download byte for byte. |
| Native delivery | Run `cargo run --locked --quiet --manifest-path projects/hunt/tools/hunt-sim/Cargo.toml -- --seed wavelength-smoke --runs 12`. | The WAVELENGTH batch evaluates 36 runs across three profiles. | Exit 0. The p95 was 215 minutes and P6 was the most frequent bottleneck. |

Tested revision: RULEYARD `841eb4f628e30323ffc347dc61e47ddc52861307`. Its HUNT tree matches the source identified by the [public build receipt](https://giodl73-repo.github.io/RULEYARD/hunt/provenance.json).

Environment and tool versions: Mobile Chromium with Playwright 1.63.0 at 390 by 844 CSS pixels. The public receipt identifies wasm-bindgen 0.2.127.

Reviewer and review date: Automated portfolio verification, 2026-12-13.

Decision and open evidence: The browser planner and locked native batch passed. Zero-count rejection applies to the browser planner. The native CLI accepts zero and runs once. The observations apply to the stated synthetic simulation assumptions.
