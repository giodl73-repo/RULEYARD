# CERES membership and acceptance

This host-owned record points to the [project entry point](../ceres/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run the README's locked smithing comparison for entries 001 and 002 with `--scale town --lens market --json --packet`, using a scratch output file. | Emit the named two-entry comparison and packet. | The CLI emitted JSON and packet ID `ceres-comparison-forge-001-forge-002-town-market`. |
| One failure and recovery | Replace entry 001 with a missing path, then restore it and rerun. | Reject the missing entry, preserve the existing packet, and reproduce the comparison after correction. | The CLI exited nonzero without changing the packet. The corrected command reproduced the original JSON and packet bytes. |

Tested revision: RULEYARD `5357b81148663a853ddc53d32f1cb601f7586d38` for the native replay. The [public build receipt](https://giodl73-repo.github.io/RULEYARD/ceres/BUILD-MANIFEST.json) identifies the hosted source.
Reviewer and review date: Native and Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The documented acceptance fixtures passed. The live browser workflow passed at mobile and desktop widths. The browser replay adjusted participation and followed the shared link to the exact evaluation download.
