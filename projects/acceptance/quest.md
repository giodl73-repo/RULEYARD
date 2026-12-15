# QUEST membership and acceptance

This host-owned record points to the [project entry point](../quest/README.md).
The project review panel owns verification and readiness decisions.

| Requirement | Fixture and exact steps | Observed outcome |
|---|---|---|
| Start and inspect a session | From `projects/quest`, run `cargo run --locked --no-default-features --bin quest -- start --adventure 0007-the-silver-ingot-confession --session S07 --party compact-wardens`. Run `cargo run --quiet --locked --no-default-features --bin quest -- status`. | The engine loaded seven scenes, five key DCs, and five party members. Status reported S07 at scene index 0 with no pending checkpoint. |
| Reject an unsupported command and recover | Run `cargo run --quiet --locked --no-default-features --bin quest -- tracker-unsupported`, then rerun the status command. | The unsupported command returned nonzero and a usage message. Every status line matched the initial output. |

Tested revision: RULEYARD `5fbe71ffabbdfd4efcd07ef2c0cf2c321278ec2b`,
QUEST tree `77b0c16edec58fea3b356d30e40f7e029deef703`.

Reviewer and date: Automated portfolio replay, 2026-12-15, on Windows in a
disposable worktree. This exercise covers the native session entry and error
recovery. Browser qualification and a full playtest remain separate gates.
