# AMAZE membership and acceptance

This host-owned record points to the [project entry point](../amaze/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From the harness directory, launch the locked `amaze-muddle` binary and enter `go route`. | The room exposes its first clue and route controls. | Silverstream mounted and showed the route rail, postcard clue, and locked hatch. |
| One failure and recovery | At the route rail enter `set breakers`, then `sort postcards`. | Reject the premature action and expose the next step after solving the clue. | The out-of-sequence command failed and the route stayed unordered. Sorting the postcards ordered the route and revealed the breaker sequence. |

Tested revision: RULEYARD `58a6cc474c7e0eef795d00d2f962be64ca6c5a72`, project tree `aee00de86c225572a6ad904c3c76369283278aa5`.
Reviewer and review date: Automated portfolio replay, 2026-12-15 on Windows.

The replay covers the CLI room entry and recovery through the first clue. Browser and full room play remain separate checks.

Decision and open evidence: The retained project tree matches the replay. The CLI route and clue recovery passed. Browser qualification and a full room playtest remain open.
