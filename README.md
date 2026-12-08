# RULEYARD

RULEYARD is a workspace for games, rules, and playable experiments. Each game owns its rules, content, and release decisions. Shared crates help projects record play and verify outcomes.

| Project | Planned scope | Status |
| --- | --- | --- |
| AMAZE | Escape rooms, clues, and locks | First migration pilot |
| TIGRIS | Board games, scenarios, and turns | Second migration pilot |
| BANISH | Settlement and adventure simulations | Planned |
| QUEST | Tabletop campaigns and encounters | Planned |
| HUNT | Puzzle hunts and solver validation | Planned |

Start with the [product plan](PRODUCT_PLAN.md), [project contract](contracts/project.md), [play evidence contract](contracts/play-evidence.md), and [review panel](.roles/ROLE.md). Run `python tools/validate_foundation.py` from the repo root. The retained examples are synthetic contract fixtures. The games and existing shared crates enter the workspace through separate imports.
