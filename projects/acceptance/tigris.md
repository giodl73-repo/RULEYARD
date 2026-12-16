# TIGRIS membership and acceptance

This host-owned record points to the [project entry point](../tigris/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/tigris/tools/tigris-sim`, run `cargo run --quiet --locked --bin tigris-sim -- --seed parliament-smoke`. | The simulator reports the seeded Parliament fixture. | The baseline returned status `review`, two collisions, and eight axes. All five locked `--lib ai_opponent` tests passed. |
| One failure and recovery | In the public workbench play `choose persona` and `go board`, then try importing a malformed save. Start a new table and resume the saved game. | The malformed import preserves the accepted table, and resuming the valid save restores it. | The workbench retained the accepted save and reproduced it byte for byte after a fresh table and resume. |

Tested revision: RULEYARD `5357b81148663a853ddc53d32f1cb601f7586d38` for the native replay. The [public build receipt](https://giodl73-repo.github.io/RULEYARD/tigris/build.json) identifies the hosted source.
Reviewer and review date: Native and Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The documented acceptance fixtures passed. The live browser workflow passed at mobile and desktop widths. The seed replay was deterministic. The CLI lacks malformed-player-count rejection: `--players invalid` exited zero and ran a fallback result. Argument validation remains open.
