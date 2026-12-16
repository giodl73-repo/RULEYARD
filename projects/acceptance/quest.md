# QUEST membership and acceptance

This host-owned record points to the [project entry point](../quest/README.md).
The project review panel owns verification and readiness decisions.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/quest`, run `cargo run --locked --no-default-features --bin quest -- start --adventure 0007-the-silver-ingot-confession --session S07 --party compact-wardens`. Run `cargo run --quiet --locked --no-default-features --bin quest -- status`. | Load the authored scene and show the new session state. | The engine loaded seven scenes, five key DCs, and five party members. Status reported S07 at scene index 0 with no pending checkpoint. |
| One failure and recovery | Run `cargo run --quiet --locked --no-default-features --bin quest -- tracker-unsupported`, then rerun the status command. | Reject the unknown command and preserve the session state. | The unsupported command returned nonzero and a usage message. Every status line matched the initial output. |

Tested revision: RULEYARD `5fbe71ffabbdfd4efcd07ef2c0cf2c321278ec2b`,
QUEST tree `77b0c16edec58fea3b356d30e40f7e029deef703`.

Reviewer and review date: Automated portfolio replay, 2026-12-15, on Windows in a
disposable worktree. This exercise covers the native session entry and error
recovery. Browser qualification and a full playtest remain separate gates.

Decision and open evidence: The retained QUEST tree matches the tested tree. The native session entry and error recovery passed. Browser qualification and a full playtest remain open.
