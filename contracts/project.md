# Project contract v1

Every admitted project has a stable lowercase ID and a root README. Register it in the workspace index with its purpose and migration status.

| Required intake record | Evidence |
| --- | --- |
| Project identity and owner | Name, rules or experience promise, and reviewer responsible for it |
| Source | Original repo and exact commit, with retained history or an explicit history-preservation record |
| Entry point | One command or instruction to try the game, run a scenario, or validate a puzzle |
| Independent verification | Project build or validation command, one representative fixture, and expected result |
| Asset custody | Required assets, how to retrieve and verify them, rights and release scope |
| Cutover | Fresh-checkout result, redirect destination, and the owner’s retirement decision for the old repo |

Keep each game’s rules, scenarios, expected results, and private evidence under its ownership. A puzzle validator can satisfy the entry point without a playable frontend. For pilot imports, preserve the existing run path before adapting it to the shared evidence contract.
