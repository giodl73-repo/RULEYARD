# RULEYARD

RULEYARD is a workspace for games, rules, and playable experiments. Each game owns its rules, content, and release decisions. Shared crates help projects record play and verify outcomes.

| Project | Planned scope | Status |
| --- | --- | --- |
| [AMAZE](projects/amaze/README.md) | Escape rooms, clues, and locks | Imported, native pilot verified |
| [TIGRIS](projects/tigris/README.md) | Board games, scenarios, and turns | Imported, native pilot verified |
| BANISH | Settlement and adventure simulations | Planned |
| QUEST | Tabletop campaigns and encounters | Planned |
| HUNT | Puzzle hunts and solver validation | Planned |

Start with the [product plan](PRODUCT_PLAN.md), [project contract](contracts/project.md), [play evidence contract](contracts/play-evidence.md), and [review panel](.roles/ROLE.md). Run `python tools/validate_foundation.py` from the repo root. Run `python tools/check_pilot_replays.py` with Rust 1.95.0 to build and replay both imported native games. The [pilot record](context/waves/2026-12-08-foundation/pilot-imports.md) gives the exact source revisions, validation results, and release boundaries.
