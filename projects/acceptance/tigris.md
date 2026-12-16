# TIGRIS membership and acceptance

This host-owned record points to the [project entry point](../tigris/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/tigris/tools/tigris-sim`, run `cargo run --quiet --locked --bin tigris-sim -- --seed parliament-smoke`. | The simulator reports the seeded Parliament fixture. | The baseline returned status `review`, two collisions, and eight axes. All five locked `--lib ai_opponent` tests passed. |
| One failure and recovery | In the public workbench play `choose persona` and `go board`, then try importing a malformed save. Start a new table and resume the saved game. | The malformed import preserves the accepted table, and resuming the valid save restores it. | The workbench retained the accepted save and reproduced it byte for byte after a fresh table and resume. |

Tested revision: RULEYARD `5357b81148663a853ddc53d32f1cb601f7586d38` for the native replay. The [public build receipt](https://giodl73-repo.github.io/RULEYARD/tigris/build.json) identifies the hosted source.
Reviewer and review date: Native and Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The documented acceptance fixtures passed. The live browser workflow passed at mobile and desktop widths. The seed replay was deterministic. The earlier malformed-player-count finding was resolved in native tree `802adc84b42d837057a7ff14008c8c6cab43637e`.

## Player-count validation replay

The locked `player_count` integration test checked Parliament and UPSTAGE
with a missing, malformed, and out-of-range count. All six calls exited 2
with the expected game-specific range on stderr and empty stdout. Eight
valid default, explicit, and batch invocations reproduced their prior
stdout byte for byte. The archived browser workbench has its own release
and replay evidence.
