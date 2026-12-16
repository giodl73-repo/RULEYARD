# HUNT membership and acceptance

This host-owned record points to the [project entry point](../hunt/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| Native seeded task | From `projects/hunt/tools/hunt-sim`, run `cargo run --locked --quiet -- --seed wavelength-smoke --runs 12`. | The WAVELENGTH batch runs the named seed across the three team profiles. | Passed. The CLI reported 36 runs, a 215-minute p95, and P6 as the most frequent bottleneck. |
| One useful task | Open the [public planner](https://giodl73-repo.github.io/RULEYARD/hunt/) through NETWORK and standalone at mobile width. Run the bundled example by keyboard. | The Rust worker reports the `synthetic-reader` seed and 12 candidate runs. | Passed. The downloaded report parsed to the same result as the displayed native JSON. |
| One failure and recovery | Set `runs` to zero, rerun the forecast, then restore the original assumptions and rerun. | The planner refuses the count, preserves the draft, and clears stale downloads. The corrected run reproduces the original forecast. | Passed. The recovered exact request matched the original assumptions and the recovered report matched the first download byte for byte. |

Tested revision: RULEYARD `3fe94899ea477a20df002c88998d873dc6c385f4`.
The [public build receipt](https://giodl73-repo.github.io/RULEYARD/hunt/provenance.json)
reports HUNT commit `50e4ff9017f197e3204ddf2a7b8eebabdfa15b3f`, whose tree
`57f296dc77be0c624bd93e9aaea0dd531a13b91c` matches `projects/hunt` at the
tested revision.

Reviewer and review date: Automated portfolio check, 2026-12-13.
Environment and tool versions: Live Chromium through Playwright 1.63.0
at 390 by 844 CSS pixels. The build receipt identifies wasm-bindgen
0.2.127. Reproduce with TRACKER's
`node scripts/check-workbench-ux.cjs <path-to-playwright>`.

Decision and open evidence: The native CLI returned a single run with
exit 0 for `--runs 0` and `--runs invalid`. Input refusal is verified through
the browser planner's own bounds. The forecasts describe synthetic
simulations within the recorded assumptions.

The [published receipt](https://giodl73-repo.github.io/RULEYARD/hunt/provenance.json)
binds the staged HUNT tree to its pinned RULEYARD revision. The notices
page links that project tree. The source ZIP retains the portable planner
and expressly scoped build inputs.
