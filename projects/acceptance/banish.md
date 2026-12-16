# BANISH membership and acceptance

This host-owned record points to the [project entry point](../banish/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run `cargo run --quiet --locked -- --seed first-winter-smoke` from BANISH. | The seeded simulation reaches the retained population, food, and stability result. | The baseline exile-village report ended in year five at population 11, food 0, and stability 47. |
| One failure and recovery | Add `--runs invalid`, then retry without that argument. | Reject malformed input before simulation and restore the seeded output on retry. | Malformed and missing values now return exit code 2 with a diagnostic, before producing simulation output. The valid single run and two-run batch matched the pre-change output. |

Tested revision: RULEYARD `58a6cc474c7e0eef795d00d2f962be64ca6c5a72`. The repaired and tested project tree is `dfe77f605cee1c4394cd6c32832b0dc0d1f9ddf3`.
Reviewer and review date: Automated portfolio replay, 2026-12-15 on Windows.

The native fixture reproduces the expected seeded run. All nine locked Rust tests passed, including the CLI regression for malformed and missing run counts.

Decision and open evidence: The repaired project tree matches the tested tree and reproduces the seeded result. The replay covers the native fixture and argument handling.
