# PARLOR membership and acceptance

This host-owned record points to the [project entry point](../parlor/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/parlor`, run `cargo test --locked -p parlor-chess --test proof_surface`. | The retained initial FEN reports 20 legal moves. | The proof passed the initial-position count. |
| One failure and recovery | Inspect the rejected FEN in the proof, then restore the default sample after malformed FEN in the public workbench. | The native checker returns a structured field error. The browser hides stale results and restores its report. | The proof returned `FenError::Fields` for the rejected fixture. The browser recovered the exact original 400-leaf report. |

Tested revision: RULEYARD `5357b81148663a853ddc53d32f1cb601f7586d38` for the native replay. The [public build receipt](https://giodl73-repo.github.io/RULEYARD/parlor/provenance.json) identifies the hosted source.
Reviewer and review date: Native and Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The documented acceptance fixtures passed. The live browser workflow passed at mobile and desktop widths. The replay covers the retained chess inputs and the published default report.
