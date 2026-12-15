# AMAZE membership and acceptance

This host-owned record points to the [project entry point](../amaze/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Observed outcome |
|---|---|---|
| One useful task | From the harness directory, launch the locked `amaze-muddle` binary and enter `go route`. | Silverstream mounted and showed the route rail, postcard clue, and locked hatch. |
| One failure and recovery | At the route rail enter `set breakers`, then `sort postcards`. | The out-of-sequence command failed and the route stayed unordered. Sorting the postcards ordered the route and revealed the breaker sequence. |

Tested revision: RULEYARD `58a6cc474c7e0eef795d00d2f962be64ca6c5a72`, project tree `aee00de86c225572a6ad904c3c76369283278aa5`.
Reviewer and date: Automated portfolio replay, 2026-12-15 on Windows.

The replay covers the CLI room entry and recovery through the first clue. Browser and full room play remain separate checks.
