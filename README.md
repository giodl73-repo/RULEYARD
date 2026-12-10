# RULEYARD

What makes a game rule interesting once someone tries to use it? RULEYARD is
where I test that question through board games, escape rooms, puzzle hunts,
tabletop campaigns, and simulations. You can play a turn, inspect the rules that
produced an outcome, and in some workbenches download the record to revisit it.

<a href="https://giodl73-repo.github.io/RULEYARD/tigris/"><img src="docs/images/tigris-parliament.png" alt="TIGRIS Parliament table showing round one, resources, and commands for choosing a persona or inspecting the table" width="620"></a>

*In TIGRIS Parliament, choose a persona, make a move against the deterministic
opponent, and keep the save and transcript. Select the image to play.*

## Pick something to try

Play [TIGRIS Parliament](https://giodl73-repo.github.io/RULEYARD/tigris/), inspect
legal moves in [PARLOR](https://giodl73-repo.github.io/RULEYARD/parlor/), or use
[HUNT](https://giodl73-repo.github.io/RULEYARD/hunt/) to compare synthetic puzzle
timing and hint pressure. The [project catalog](projects/README.md) includes
CERES and the source entry points for all seven projects.

Each game owns its rules, content, and release decisions. Shared crates help
projects record play and verify outcomes.

## Projects and shared rules

[Project integration](PROJECT_INTEGRATION.md) · [Review roles](.roles/ROLE.md) · [License and source rights](LICENSE.md)

| Project | Planned scope | Status |
| --- | --- | --- |
| [AMAZE](projects/amaze/README.md) | Escape rooms, clues, and locks | Imported, native pilot verified |
| [TIGRIS](projects/tigris/README.md) | Board games, scenarios, and turns | Imported, native pilot verified |
| [BANISH](projects/banish/README.md) | Settlement and adventure simulations | Imported and verified |
| [QUEST](projects/quest/README.md) | Tabletop campaigns and encounters | Imported and verified |
| [HUNT](projects/hunt/README.md) | Puzzle hunts and solver validation | Imported and verified |
| [PARLOR](projects/parlor/README.md) | Verified classic-game kernels | Imported and verified |

Shared components in the workspace are [RALLY](crates/rally/README.md), [COURT](crates/court/README.md), [MUDDLE](crates/muddle/README.md), and [RACKET](crates/racket/README.md).

Start with the [product plan](PRODUCT_PLAN.md), [project contract](contracts/project.md), [play evidence contract](contracts/play-evidence.md), and [review panel](.roles/ROLE.md). The [migration record](context/waves/2026-12-08-foundation/migration.md) describes source verification, test commands, and standalone release staging. The [pilot record](context/waves/2026-12-08-foundation/pilot-imports.md) covers actual AMAZE and TIGRIS play.

[Consolidated project catalog](projects/README.md)

## Licensing

Destination-owned software is MIT. Original destination content uses CC BY-NC 4.0. Imported projects and data retain their own terms. See the [scoped license notice](LICENSE.md).
