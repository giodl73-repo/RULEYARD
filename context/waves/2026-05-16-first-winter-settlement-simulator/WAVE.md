# First Winter - Settlement Simulator

## Status

Active.

## Goal

Start the video-game design series with a RALLY-backed world-building simulator
that can compare settlement-opening policies without cloning any existing game.

## Scope

- Add a Rust CLI simulator for a five-year starter settlement.
- Track population, food, wood/fuel, housing, winter pressure, shortage years,
  and collapse risk.
- Compare first-start variants with RALLY comparison reports.
- Add a cited world-builder rubric and abstract simulator profiles for
  genre-pattern analysis.
- Add the first 50-game corpus matrix and original BANISH design seeds.
- Add a targeted 60-game calibration pass before any broad 100-game expansion.
- Interpret the 50-game rubric into evolved simulator categories and next
  implementation streams.
- Activate Household Stability and Logistics Flow as separate simulator streams.
- Activate Storm Cycle as a repeated-settlement campaign stream.
- Activate Story Colony as a character/event continuity stream.
- Add a prototype selector that ranks original design seeds against stream
  signals.
- Activate Pilgrim Engine as the first concrete prototype stream.
- Activate The Last Market Day as the second concrete prototype stream.
- Activate The Common Granary as the third concrete prototype stream.
- Add Legible Loss as the cross-prototype thesis layer.
- Activate Lantern Census as the observability prototype stream.
- Activate Orchard Law as the civic-memory prototype stream.
- Activate Blacksoil Compact as the industrial-debt prototype stream.
- Activate Salt Year as the storm-fertility and field-debt prototype stream.
- Activate Lowland Bell as the flood-warning and partial-recovery prototype stream.
- Activate Hearthline as the connected-warmth prototype stream.
- Activate Rootwater as the living-terrain prototype stream.
- Add a stream mixing matrix for choosing focused game spines.
- Add Pilgrim Loss as the first runnable playable-spine convergence stream.
- Define the Pilgrim Loss first vertical-slice contract.
- Document BANISH as the world-building/video-game design stream.

## Non-goals

- No commercial-game data, rules recreation, UI, art, or names beyond generic
  genre discussion.
- No engine/runtime work until simulator results justify an interactive layer.
- No product-specific logic in RALLY.

## Pulses

| Pulse | Status | Purpose |
|---|---|---|
| [Pulse 01 - First Winter scaffold](pulses/pulse-01.md) | Active | Create the repo, simulator, docs, and dependency intake. |
| [Pulse 02 - Rubric profiles](pulses/pulse-02.md) | Active | Analyze reference patterns, build the first rubric, and add simulator profiles. |
| [Pulse 03 - Corpus 50](pulses/pulse-03.md) | Active | Review 50 world-building games and derive original BANISH design seeds. |
| [Pulse 04 - Evolved categories](pulses/pulse-04.md) | Active | Interpret the corpus into BANISH simulator streams. |
| [Pulse 05 - Multiple streams](pulses/pulse-05.md) | Active | Add Household Stability and Logistics Flow simulators. |
| [Pulse 06 - Storm Cycle](pulses/pulse-06.md) | Active | Add the repeated-settlement campaign simulator. |
| [Pulse 07 - Story Colony](pulses/pulse-07.md) | Active | Add the character/event continuity simulator. |
| [Pulse 08 - Prototype selector](pulses/pulse-08.md) | Active | Rank original design seeds against simulator signals. |
| [Pulse 09 - Pilgrim Engine prototype](pulses/pulse-09.md) | Active | Add the first moving-settlement prototype stream. |
| [Pulse 10 - Last Market Day prototype](pulses/pulse-10.md) | Active | Add the periodic-distribution prototype stream. |
| [Pulse 11 - Common Granary prototype](pulses/pulse-11.md) | Active | Add the shared-storage legitimacy prototype stream. |
| [Pulse 12 - Legible Loss thesis](pulses/pulse-12.md) | Active | Synthesize prototypes into a cross-prototype thesis. |
| [Pulse 13 - Lantern Census prototype](pulses/pulse-13.md) | Active | Add the household-visibility prototype stream. |
| [Pulse 14 - Orchard Law prototype](pulses/pulse-14.md) | Active | Add the civic-memory and living-law prototype stream. |
| [Pulse 15 - Blacksoil Compact prototype](pulses/pulse-15.md) | Active | Add the industrial-debt and remediation prototype stream. |
| [Pulse 16 - Salt Year prototype](pulses/pulse-16.md) | Active | Add the storm-fertility and field-debt prototype stream. |
| [Pulse 17 - Lowland Bell prototype](pulses/pulse-17.md) | Active | Add the flood-warning and partial-recovery prototype stream. |
| [Pulse 18 - Hearthline prototype](pulses/pulse-18.md) | Active | Add the connected-warmth and cold-break prototype stream. |
| [Pulse 19 - Rootwater prototype](pulses/pulse-19.md) | Active | Add the living-terrain and root-infrastructure prototype stream. |
| [Pulse 20 - Stream mixing matrix](pulses/pulse-20.md) | Active | Define reusable stream mixes for focused game spines. |
| [Pulse 21 - Pilgrim Loss spine](pulses/pulse-21.md) | Active | Add the first focused playable-spine convergence stream. |
| [Pulse 22 - First vertical slice](pulses/pulse-22.md) | Active | Define the Pilgrim Loss playable slice contract and acceptance gates. |
| [Pulse 23 - Playable state model](pulses/pulse-23.md) | Active | Add the first runnable prepare-to-carry-forward state model. |
| [Pulse 24 - Selectable pack choices](pulses/pulse-24.md) | Active | Make the prepare phase selectable and outcome-changing. |
| [Pulse 25 - Selectable route choices](pulses/pulse-25.md) | Active | Make the migrate phase selectable and outcome-changing. |
| [Pulse 26 - Selectable anchor choices](pulses/pulse-26.md) | Active | Make the settle phase selectable and outcome-changing. |
| [Pulse 27 - Loss ledger](pulses/pulse-27.md) | Active | Explain packed, anchored, salvaged, abandoned, wasted, and remembered outcomes. |
| [Pulse 28 - Plan comparison](pulses/pulse-28.md) | Active | Compare complete pack-route-anchor playable strategies side by side. |
| [Pulse 29 - Plan recommendations](pulses/pulse-29.md) | Active | Recommend complete playable strategies by player goal. |
| [Pulse 30 - Recommendation prompt](pulses/pulse-30.md) | Active | Turn recommended strategies into next-run prompts and commands. |
| [Pulse 31 - Campaign handoff](pulses/pulse-31.md) | Active | Feed recommended-plan memory and carryover into the next settlement. |
| [Pulse 32 - Campaign summary](pulses/pulse-32.md) | Active | Turn a two-settlement handoff into a readable campaign arc. |
| [Pulse 33 - Campaign log](pulses/pulse-33.md) | Active | Chain several campaign summaries into a compact run history. |
| [Pulse 34 - Replay contract](pulses/pulse-34.md) | Active | Emit stable campaign replay inputs and outputs for future UI/save work. |
| [Pulse 35 - Campaign presets](pulses/pulse-35.md) | Active | Select named campaign arcs for log and replay commands. |
| [Pulse 36 - Preset comparison](pulses/pulse-36.md) | Active | Rank named campaign arcs before choosing one for replay. |
| [Pulse 37 - Preset recommendation](pulses/pulse-37.md) | Active | Recommend a named campaign arc for a selected priority. |
| [Pulse 38 - Replay preview](pulses/pulse-38.md) | Active | Show recommendation, replay contract, and first playable command together. |
| [Pulse 39 - Preview checklist](pulses/pulse-39.md) | Active | Turn replay preview into prototype handoff steps. |
| [Pulse 40 - Checklist export](pulses/pulse-40.md) | Active | Emit stable checklist fields for future UI/save surfaces. |
| [Pulse 41 - Launcher action](pulses/pulse-41.md) | Active | Distill checklist export into the first playable launcher action. |
| [Pulse 42 - Launcher confirmation](pulses/pulse-42.md) | Active | Echo selected run and replay commands before starting. |
| [Pulse 43 - Launcher session](pulses/pulse-43.md) | Active | Record confirmed launcher action as a started session. |
| [Pulse 44 - Launcher resume](pulses/pulse-44.md) | Active | Resume from the recorded current seed and tracked fields. |
| [Pulse 45 - Launcher report](pulses/pulse-45.md) | Active | Compare the start command with the resumed command. |
| [Pulse 46 - Launcher telemetry](pulses/pulse-46.md) | Active | Emit stable fields for UI/save consumers. |
| [Pulse 47 - Launcher manifest](pulses/pulse-47.md) | Active | Group launcher telemetry into a save boundary. |
| [Pulse 48 - Launcher restore](pulses/pulse-48.md) | Active | Verify the save manifest before resuming. |
| [Pulse 49 - Launcher receipt](pulses/pulse-49.md) | Active | Mark verified restore manifests as resumed. |
| [Pulse 50 - Launcher closeout](pulses/pulse-50.md) | Active | Record completed receipt work and remaining inspect targets. |
| [Pulse 51 - Launcher handoff](pulses/pulse-51.md) | Active | Bundle closeout, resumed command, and inspect targets for UI. |
| [Pulse 52 - Launcher UI summary](pulses/pulse-52.md) | Active | Turn the handoff packet into a player-facing ready card. |
| [Pulse 53 - Launcher start card](pulses/pulse-53.md) | Active | Present the initial confirmed run as a start card. |
| [Pulse 54 - Launcher card comparison](pulses/pulse-54.md) | Active | Show start and resume cards side by side. |
| [Pulse 55 - Corpus 60 calibration](pulses/pulse-55.md) | Active | Add 10 targeted reviews to test whether the rubric should expand to 100. |
| [Pulse 56 - Launcher card export](pulses/pulse-56.md) | Active | Emit stable fields for start and resume cards. |
| [Pulse 57 - Launcher card export receipt](pulses/pulse-57.md) | Active | Confirm exported card fields are ready for UI adoption. |
| [Pulse 58 - Launcher adoption packet](pulses/pulse-58.md) | Active | Bundle the accepted card export receipt with the UI handoff target. |
| [Pulse 59 - Launcher UI render packet](pulses/pulse-59.md) | Active | Turn the accepted adoption packet into render-ready card slots. |
| [Pulse 60 - Launcher UI screen summary](pulses/pulse-60.md) | Active | Frame render-ready card slots as a player-facing launch screen. |
| [Pulse 61 - Launcher player choice packet](pulses/pulse-61.md) | Active | Record whether the player selected start or resume. |
| [Pulse 62 - Launcher command receipt](pulses/pulse-62.md) | Active | Confirm the selected start or resume command is ready to execute. |

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke
cargo run --quiet -- --seed first-winter-smoke --runs 24 --years 5
cargo run --quiet -- --seed first-winter-smoke --compare-variants --runs 24 --years 5
cargo run --quiet -- --seed first-winter-smoke --compare-profiles --runs 24 --years 5
cargo run --quiet -- --stream household --seed household-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream logistics --seed logistics-smoke --compare-policies --runs 24 --days 30
cargo run --quiet -- --stream storm --seed storm-smoke --compare-policies --runs 24 --cycles 5
cargo run --quiet -- --stream story --seed story-smoke --compare-policies --runs 24 --chapters 8
cargo run --quiet -- --stream prototype --seed prototype-smoke --runs 24
cargo run --quiet -- --stream pilgrim --seed pilgrim-smoke --compare-policies --runs 24 --migrations 6
cargo run --quiet -- --stream market --seed market-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream granary --seed granary-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream lantern --seed lantern-smoke --compare-policies --runs 24 --nights 12
cargo run --quiet -- --stream orchard --seed orchard-smoke --compare-policies --runs 24 --years 10
cargo run --quiet -- --stream blacksoil --seed blacksoil-smoke --compare-policies --runs 24 --years 12
cargo run --quiet -- --stream salt --seed salt-smoke --compare-policies --runs 24 --years 9
cargo run --quiet -- --stream lowland --seed lowland-smoke --compare-policies --runs 24 --years 8
cargo run --quiet -- --stream hearthline --seed hearthline-smoke --compare-policies --runs 24 --winters 7
cargo run --quiet -- --stream rootwater --seed rootwater-smoke --compare-policies --runs 24 --seasons 10
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
cargo run --quiet -- --stream pilgrim-loss --seed spine-smoke --compare-policies --runs 12
cargo run --quiet -- --stream playable --seed slice-smoke
cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest
cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley
cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley --anchor memory-stone
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-handoff --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-summary --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-log --goals memory,safety,reputation
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --goals memory,safety,reputation
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --campaign-preset safe-legacy
cargo run --quiet -- --stream playable --seed slice-smoke --compare-campaign-presets
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-campaign-preset --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-campaign-replay --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist-export --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-action --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-confirm --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-session --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-resume --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-report --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-telemetry --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-manifest --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-restore --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-receipt --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-closeout --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-handoff --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-start --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-compare --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export-receipt --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-adoption-packet --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-render-packet --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-screen --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-player-choice --priority continuity --choice resume
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-command-receipt --priority continuity --choice resume
```
