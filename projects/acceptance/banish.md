# BANISH membership and acceptance

This host-owned record points to the [project entry point](../banish/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Observed outcome |
|---|---|---|
| One useful task | Run `cargo run --quiet --locked -- --seed first-winter-smoke` from BANISH. | The baseline exile-village report ended in year five at population 11, food 0, and stability 47. |
| One failure and recovery | Add `--runs invalid`, then retry without that argument. | The malformed value exited successfully and silently used the default run count. The corrected command reproduced the original report byte for byte. |

Tested revision: RULEYARD `58a6cc474c7e0eef795d00d2f962be64ca6c5a72`, project tree `501ff801c176a73e1056fb2baf9c2a570eb44e7a`.
Reviewer and date: Automated portfolio replay, 2026-12-15 on Windows.

The native fixture reproduces the expected seeded run. An explicit diagnostic for malformed numeric input remains open.
