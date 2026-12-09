# Play evidence contract v1

A reviewer should be able to identify the starting case, see each attempted action and its outcome in order, and check the final observation. Use the existing [RALLY compatibility contract](https://github.com/giodl73-repo/RALLY/blob/main/docs/consumer-compatibility.md) when integrating a real game. The retained fixture envelope is a review example, with field mapping to upstream types deferred until the pilot.

| Record | Required meaning |
| --- | --- |
| Run identity | Contract version, project, scenario and scenario revision. Retain the game and rules revision, fixture or asset pins, and execution method in production evidence. |
| Starting observation | The initial condition that the fixture actually checks. Use a seed when randomness is needed to reproduce the case. |
| Attempt | Ordered sequence number and an action identifier interpreted by the game. Keep private payloads in the project’s approved evidence scope. |
| Outcome | Accepted or rejected, with a stable reason for rejection and an observation of the resulting state. A rejected action can still produce an event. Any retry cost or other state effect belongs to the game’s rules and must be recorded. |
| Final check | The expected final observation and the result of comparing it with the recorded trace. A deterministic pilot should also reproduce the trace when run again with pinned inputs. |

A player view exposes only the current authorized observations and actions. Keep puzzle answers, hidden information, and sensitive playtest material in their appropriate evidence scope. Distinguish an automated fixture from a human playtest in the review record.

The synthetic [AMAZE](fixtures/amaze.json) and [TIGRIS](fixtures/tigris.json) examples each show one rejected action and one accepted action. The foundation check verifies their recorded shape and expectations. Real game replays remain part of pilot adoption.

## Run the game-owned replay checks

From the workspace root:

    cargo test --locked --manifest-path projects/amaze/tools/amaze-harness/Cargo.toml --lib product_owned_prism_vault
    cargo test --locked --manifest-path projects/tigris/tools/tigris-sim/Cargo.toml --lib ai_opponent

AMAZE checks a premature exit, the legal Prism Vault path, and checkpoints
through each stage. TIGRIS checks recoverable table commands and compares a
continued run with a checkpoint-restored run. The response and full public
host state must match after the same AI challenge. These are automated native
checks for the two retained scenarios.
