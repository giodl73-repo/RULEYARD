# BANISH First Vertical Slice

The first playable BANISH vertical slice is **Pilgrim Loss**. It should prove one
focused loop before adding the rest of the prototype palette.

## Product promise

A moving settlement survives by deciding what to pack, what to anchor, what to
salvage, and what to abandon. Loss is not hidden failure; it becomes visible
campaign memory.

## Core loop

| Phase | Player verb | Required decision | Simulator source | Success signal |
|---|---|---|---|---|
| Prepare | Pack | Choose mobile structures, supplies, and memories before departure. | Pilgrim Engine | Cargo and identity rise without unsustainable strain. |
| Migrate | Move | Accept route strain and decide what cannot come. | Pilgrim Engine + Storm Cycle | Abandonment pressure stays strategic, not punitive. |
| Settle | Anchor | Choose what becomes permanent in the new place. | Pilgrim Engine | Permanence creates identity rather than locking the run. |
| Lose visibly | Read loss | See what was packed, shared, wasted, revealed, or remembered. | Legible Loss | Loss legibility remains high enough to inform next choices. |
| Carry forward | Continue | Convert prior settlement outcomes into reputation, carryover, and memory. | Storm Cycle | Campaign continuity rises across repeated settlements. |

## Required systems

| System | Minimum playable form | Not needed yet |
|---|---|---|
| Mobile inventory | A small set of packable structures/resources with identity and cargo values. | Full item economy or equipment trees. |
| Anchor sites | A few permanent-place choices that affect future settlements. | Large maps, zoning, or construction simulation. |
| Abandonment ledger | A clear list of what was left, salvaged, or remembered. | Full narrative generation. |
| Campaign carryover | Reputation/carryover/impatience values between settlement attempts. | Long campaign metaprogression. |
| Loss report | End-of-cycle summary using packed/shared/revealed/wasted/remembered language. | Full UI polish or analytics dashboards. |

## Explicit non-goals

- Do not include every prototype stream in the first playable slice.
- Do not add civic market/granary politics unless they directly support packing
  or carryover.
- Do not build an open-ended town builder before the migration loop works.
- Do not turn abandonment into a pure fail state.
- Do not require original art, maps, or real-time simulation yet.

## Acceptance gates

| Gate | Target |
|---|---|
| Spine score | `--stream pilgrim-loss --compare-policies` keeps `pilgrim-loss` above `90.0`. |
| Movement identity | Combined spine keeps movement identity above `85.0`. |
| Campaign continuity | Combined spine keeps campaign continuity above `85.0`. |
| Abandonment pressure | Combined spine keeps abandonment pressure below `25.0`. |
| Legible loss | Loss legibility stays above `90.0`. |
| Scope control | The playable slice uses three core streams or fewer. |

## Current measured signal

| Policy | Movement | Continuity | Legibility | Abandonment pressure | Spine score |
|---|---:|---:|---:|---:|---:|
| `baseline` | 74.3 | 13.7 | 98.4 | 59.4 | 56.7 |
| `migration-only` | 93.3 | 13.7 | 98.4 | 52.4 | 67.2 |
| `campaign-only` | 74.3 | 96.9 | 98.4 | 18.7 | 88.8 |
| `pilgrim-loss` | 93.3 | 96.9 | 98.4 | 11.7 | 94.4 |

## First playable state model

The contract now has a smallest runnable state model:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke
cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest
cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley
cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley --anchor memory-stone
```

The model runs one complete loop:

| Phase | Output |
|---|---|
| Prepare | Packs mobile structures and cargo while preserving identity. |
| Migrate | Applies route strain and leaves at least one visible loss. |
| Settle | Anchors structures at the new site and raises carryover. |
| Lose visibly | Reports packed, shared, wasted, and remembered values. |
| Carry forward | Banks memory and reputation for the next settlement. |

Current smoke result:

| Metric | Value |
|---|---:|
| Packed structures | 38 |
| Anchored structures | 33 |
| Salvaged structures | 3 |
| Abandoned structures | 1 |
| Carryover | 98 |
| Reputation | 82 |
| Memory | 141 |
| Visible loss severity | 9.9 |
| Playable readiness | 95.5 |

### Selectable prepare choices

The prepare phase is now the first interaction surface. Use `--pack` to choose
what kind of caravan leaves the old settlement:

| Pack choice | Intent | Tradeoff |
|---|---|---|
| `balanced` | Default caravan. | Keeps the original smoke profile. |
| `light-carts` | Move lighter. | Lower strain and smaller cargo/carryover. |
| `hearth-kit` | Preserve settlement identity. | More anchored structures and memory with moderate strain. |
| `memory-chest` | Preserve community memory. | Highest memory/readiness, less cargo than balanced. |
| `heavy-wagons` | Carry more material. | Highest cargo/carryover, more route strain. |

Current choice smoke results:

| Pack choice | Packed | Anchored | Abandoned | Carryover | Reputation | Memory | Readiness |
|---|---:|---:|---:|---:|---:|---:|---:|
| `light-carts` | 30 | 30 | 1 | 92 | 83 | 133 | 94.5 |
| `balanced` | 38 | 33 | 1 | 98 | 82 | 141 | 95.5 |
| `memory-chest` | 36 | 33 | 1 | 96 | 89 | 160 | 97.5 |
| `heavy-wagons` | 50 | 35 | 1 | 113 | 81 | 146 | 92.5 |

### Selectable route choices

The migrate phase is now the second interaction surface. Use `--route` after
packing:

| Route choice | Intent | Tradeoff |
|---|---|---|
| `old-road` | Default path. | Keeps the original playable smoke profile. |
| `river-road` | Safer travel with better carryover. | Lower strain and loss severity, fewer anchors and less memory. |
| `ridge-pass` | Hard road that becomes memorable. | More strain and visible loss severity, more anchors/reputation/memory. |
| `marsh-cut` | Risky shortcut through difficult ground. | Highest carryover, worst severity and reputation. |
| `sheltered-valley` | Safer settling corridor. | Best anchoring and readiness with moderate carryover. |

Current route smoke results with `--pack balanced`:

| Route choice | Strain | Anchored | Abandoned | Carryover | Reputation | Memory | Loss severity | Readiness |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `river-road` | 12 | 31 | 1 | 103 | 83 | 136 | 3.9 | 96.5 |
| `old-road` | 20 | 33 | 1 | 98 | 82 | 141 | 9.9 | 95.5 |
| `ridge-pass` | 30 | 36 | 1 | 95 | 87 | 151 | 17.9 | 94.5 |
| `marsh-cut` | 34 | 29 | 1 | 108 | 77 | 144 | 23.9 | 91.5 |
| `sheltered-valley` | 17 | 39 | 1 | 100 | 85 | 151 | 7.9 | 97.5 |

### Selectable anchor choices

The settle phase is now the third interaction surface. Use `--anchor` after
packing and route choice:

| Anchor choice | Intent | Tradeoff |
|---|---|---|
| `hearth-circle` | Default settlement center. | Keeps the original anchor profile. |
| `storehouse-yard` | Preserve material continuity. | Highest salvage/carryover, lowest visible loss severity. |
| `memory-stone` | Preserve meaning. | Highest memory/readiness, less salvage and carryover. |
| `workshop-row` | Preserve productive permanence. | Highest anchored structures with strong carryover. |
| `open-common` | Preserve public legitimacy. | Highest reputation, more abandonment and loss severity. |

Current anchor smoke results with `--pack balanced --route old-road`:

| Anchor choice | Anchored | Salvaged | Abandoned | Carryover | Reputation | Memory | Loss severity | Readiness |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `storehouse-yard` | 36 | 7 | 1 | 118 | 83 | 144 | 0.0 | 96.5 |
| `hearth-circle` | 33 | 3 | 1 | 98 | 82 | 141 | 9.9 | 95.5 |
| `memory-stone` | 34 | 2 | 1 | 94 | 88 | 159 | 13.4 | 97.5 |
| `workshop-row` | 38 | 5 | 1 | 109 | 86 | 151 | 6.9 | 96.5 |
| `open-common` | 31 | 5 | 2 | 102 | 91 | 151 | 20.9 | 94.5 |

### End-of-loop loss ledger

The lose-visibly phase now emits an explicit ledger. It explains how the
player-facing choices became carry-forward memory:

```text
ledger:packed label=Mobile structures value=42.0 explanation=Hearth kit preserved 69 cargo and 66 identity
ledger:anchored label=Permanent settlement value=45.0 explanation=Memory stone made the new site permanent
ledger:salvaged label=Recovered material value=2.0 explanation=Memory stone recovered material from 1 abandoned structure(s)
ledger:abandoned label=Visible loss value=1.0 explanation=Sheltered valley left visible loss at severity 11.4
ledger:wasted label=Unrecoverable waste value=6.4 explanation=resources that could not become cargo, salvage, or memory
ledger:remembered label=Campaign memory value=180.0 explanation=carry-forward memory now explains reputation 97
```

Ledger categories:

| Category | Meaning |
|---|---|
| `packed` | What left the old settlement as mobile structure/cargo identity. |
| `anchored` | What became permanent in the new settlement. |
| `salvaged` | What was recovered from potential abandonment. |
| `abandoned` | What stayed behind as visible loss. |
| `wasted` | What could not become cargo, salvage, or memory. |
| `remembered` | What remains as campaign memory and reputation context. |

## Plan comparison

Complete strategies can now be compared directly:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans --baseline-plan safe-caravan --candidate-plan material-salvage
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal safety
```

Named plans:

| Plan | Pack | Route | Anchor | Intent |
|---|---|---|---|---|
| `balanced` | `balanced` | `old-road` | `hearth-circle` | Control plan. |
| `memory-pilgrimage` | `hearth-kit` | `sheltered-valley` | `memory-stone` | Maximize memory/readiness. |
| `material-salvage` | `heavy-wagons` | `marsh-cut` | `storehouse-yard` | Maximize carryover/salvage. |
| `safe-caravan` | `light-carts` | `river-road` | `storehouse-yard` | Minimize loss severity. |
| `public-legacy` | `memory-chest` | `ridge-pass` | `open-common` | Raise public reputation through harder loss. |

Default comparison:

| Plan | Readiness | Memory | Carryover | Reputation | Loss severity | Abandoned | Salvaged | Anchored |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `balanced` | 95.5 | 141 | 98 | 82 | 9.9 | 1 | 3 | 33 |
| `memory-pilgrimage` | 101.5 | 180 | 101 | 97 | 11.4 | 1 | 2 | 45 |

Default deltas: readiness `+6.0`, memory `+39`, carryover `+3`, loss severity
`+1.5`, abandoned structures `0`.

### Goal recommendations

Use `--recommend-plan --goal <goal>` to pick a named plan for a player goal:

| Goal | Recommended plan | Why |
|---|---|---|
| `memory` | `memory-pilgrimage` | Memory `180`, readiness `101.5`. |
| `salvage` | `material-salvage` | Carryover `145`, salvaged `9`. |
| `safety` | `safe-caravan` | Loss severity `0.0`, abandoned `1`. |
| `reputation` | `public-legacy` | Reputation `103`, memory `180`. |
| `readiness` | `memory-pilgrimage` | Highest readiness at `101.5`. |

Recommendation output now includes a prompt and command:

```text
prompt:Try Memory pilgrimage for memory: use --pack hearth-kit --route sheltered-valley --anchor memory-stone to reach readiness 101.5, memory 180, carryover 101, reputation 97, and loss severity 11.4.
try_command:cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley --anchor memory-stone
```

### Campaign handoff

Use `--campaign-handoff --goal <goal>` to run the recommended plan and carry its
memory, carryover, and reputation into a second settlement seed:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-handoff --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-summary --goal memory
```

Current memory-goal handoff:

| Stage | Memory | Carryover | Reputation | Readiness/continuity |
|---|---:|---:|---:|---:|
| First run | 180 | 101 | 97 | 101.5 |
| Inherited | 45 | 20 | 16 | - |
| Next run base | 180 | 116 | 81 | - |
| Next run inherited | 220 | 136 | 97 | 154.1 |

The generated next command is:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke-next --pack hearth-kit --route sheltered-valley --anchor memory-stone
```

### Campaign summary

Use `--campaign-summary --goal <goal>` when the handoff needs to read like a
campaign arc instead of just a ledger:

```text
summary inherited_total=81 next_base_total=377 next_inherited_total=453 total_gain=76
arc:first_settlement=Memory pilgrimage leaves memory 180, carryover 101, reputation 97, readiness 101.5, and visible loss 11.4.
arc:inheritance=45 memory, 20 carryover, and 16 reputation move forward from the loss ledger.
arc:second_settlement=slice-smoke-next base values become memory 220, carryover 136, reputation 97 after inheritance.
arc:campaign_meaning=the next settlement gains 76 total continuity and reaches score 154.1.
summary_prompt:Carry Memory pilgrimage forward as the remembered opening state for slice-smoke-next.
```

### Campaign log

Use `--campaign-log` to chain several summaries into one compact run history.
The default goals are `memory,salvage,safety`; pass `--goals` for a specific
sequence:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-log --goals memory,safety,reputation
```

Current three-entry log:

```text
log entries=3 goals=memory,safety,reputation total_gain=221 average_continuity_score=148.0 final_seed=slice-smoke-next-next-next
log_entry:1 seed=slice-smoke goal=memory plan=memory-pilgrimage inherited_total=81 total_gain=76 continuity_score=154.1 next_seed=slice-smoke-next
log_entry:2 seed=slice-smoke-next goal=safety plan=safe-caravan inherited_total=69 total_gain=69 continuity_score=135.6 next_seed=slice-smoke-next-next
log_entry:3 seed=slice-smoke-next-next goal=reputation plan=public-legacy inherited_total=81 total_gain=76 continuity_score=154.2 next_seed=slice-smoke-next-next-next
log_best goal=reputation plan=public-legacy label="Public legacy"
log_prompt:Continue from slice-smoke-next-next-next with 221 remembered continuity gained across 3 handoffs.
```

### Campaign replay contract

Use `--campaign-replay` when the log needs stable text inputs and outputs for
future UI or save-file work:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --goals memory,safety,reputation
```

Current replay contract:

```text
contract_version:pilgrim-loss-replay-v1
input:seed=slice-smoke
input:policy=pilgrim-loss
input:goals=memory,safety,reputation
output:entries=3 final_seed=slice-smoke-next-next-next total_gain=221 average_continuity_score=148.0
entry:1 goal=memory plan=memory-pilgrimage next_memory=220 next_carryover=136 next_reputation=97 total_gain=76 continuity_score=154.1
entry:2 goal=safety plan=safe-caravan next_memory=162 next_carryover=143 next_reputation=96 total_gain=69 continuity_score=135.6
entry:3 goal=reputation plan=public-legacy next_memory=220 next_carryover=134 next_reputation=104 total_gain=76 continuity_score=154.2
output:best_goal=reputation best_plan=public-legacy
replay_command:cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --goals memory,safety,reputation
```

### Campaign presets

Use `--campaign-preset <name>` with `--campaign-log` or `--campaign-replay` to
select a named arc instead of typing a comma-separated goal sequence:

| Preset | Goals | Intent |
|---|---|---|
| `memory-road` | `memory,salvage,safety` | Default remembered-continuity path. |
| `safe-legacy` | `safety,memory,reputation` | Start safely, then build memory and public trust. |
| `public-chronicle` | `reputation,memory,readiness` | Lead with public legacy and end on readiness. |
| `hard-salvage` | `salvage,safety,readiness` | Preserve materials, stabilize risk, then prepare. |

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --campaign-preset safe-legacy
```

Preset replay output includes `input:preset` and preserves the preset in the
exact replay command:

```text
input:preset=safe-legacy
input:goals=safety,memory,reputation
replay_command:cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset safe-legacy
```

### Campaign preset comparison

Use `--compare-campaign-presets` to rank every named arc before replaying one:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --compare-campaign-presets
```

Current preset ranking:

```text
best_preset name=public-chronicle label="Public chronicle" total_gain=228 average_continuity_score=153.6
preset_rank:1 name=public-chronicle label="Public chronicle" goals=reputation,memory,readiness total_gain=228 average_continuity_score=153.6 best_goal=readiness best_plan=memory-pilgrimage final_seed=slice-smoke-next-next-next
preset_rank:2 name=memory-road label="Memory road" goals=memory,salvage,safety total_gain=225 average_continuity_score=149.2 best_goal=salvage best_plan=material-salvage final_seed=slice-smoke-next-next-next
preset_rank:3 name=hard-salvage label="Hard salvage" goals=salvage,safety,readiness total_gain=224 average_continuity_score=149.1 best_goal=salvage best_plan=material-salvage final_seed=slice-smoke-next-next-next
preset_rank:4 name=safe-legacy label="Safe legacy" goals=safety,memory,reputation total_gain=221 average_continuity_score=148.0 best_goal=reputation best_plan=public-legacy final_seed=slice-smoke-next-next-next
```

### Campaign preset recommendation

Use `--recommend-campaign-preset --priority <priority>` to select one named arc
for `continuity`, `score`, `memory`, `salvage`, `safety`, or `reputation`:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-campaign-preset --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-campaign-preset --priority safety
```

Current continuity recommendation:

```text
recommendation priority=continuity preset=public-chronicle label="Public chronicle" score=228.0 goals=reputation,memory,readiness total_gain=228 average_continuity_score=153.6 reason=highest total continuity gain at 228
prompt:Replay Public chronicle for continuity: highest total continuity gain at 228.
replay_command:cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
```

### Campaign replay preview

Use `--preview-campaign-replay --priority <priority>` to combine the
recommendation, replay contract summary, and first playable command:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --preview-campaign-replay --priority continuity
```

Current continuity preview:

```text
recommendation priority=continuity preset=public-chronicle label="Public chronicle" score=228.0 goals=reputation,memory,readiness total_gain=228 average_continuity_score=153.6 reason=highest total continuity gain at 228
contract_version:pilgrim-loss-replay-v1
contract_input seed=slice-smoke policy=pilgrim-loss preset=public-chronicle goals=reputation,memory,readiness
contract_output entries=3 final_seed=slice-smoke-next-next-next total_gain=228 average_continuity_score=153.6
first_playable goal=reputation plan=public-legacy label="Public legacy" command=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
```

### Campaign preview checklist

Use `--preview-checklist --priority <priority>` to turn the replay preview into
prototype handoff steps:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist --priority continuity
```

Current continuity checklist:

```text
checklist priority=continuity preset=public-chronicle label="Public chronicle" first_goal=reputation first_plan=public-legacy final_seed=slice-smoke-next-next-next
checklist_step:1 choose_priority=continuity
checklist_step:2 use_preset=public-chronicle goals=reputation,memory,readiness
checklist_step:3 run_first_playable=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
checklist_step:4 save_replay_contract=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
checklist_step:5 inspect_after_run=memory,carryover,reputation,loss_ledger,continuity_score; first_goal=reputation first_plan=public-legacy
checklist_step:6 continue_from=slice-smoke-next-next-next total_gain=228 average_continuity_score=153.6
```

### Campaign checklist export

Use `--preview-checklist-export --priority <priority>` to emit stable checklist
fields for a future UI, save file, or launcher:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist-export --priority continuity
```

Current continuity export:

```text
export:version=pilgrim-loss-checklist-export-v1
export:priority=continuity
export:preset=public-chronicle
export:preset_label="Public chronicle"
export:goals=reputation,memory,readiness
export:first_goal=reputation
export:first_plan=public-legacy
export:first_playable_command=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
export:replay_command=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
export:inspect_targets=memory,carryover,reputation,loss_ledger,continuity_score
export:final_seed=slice-smoke-next-next-next
export:total_gain=228
export:average_continuity_score=153.6
```

### Campaign launcher action

Use `--launcher-action --priority <priority>` to emit the first action a future
prototype launcher should run:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-action --priority continuity
```

Current continuity launcher action:

```text
launcher_action preset=public-chronicle priority=continuity first_goal=reputation first_plan=public-legacy
run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
after=inspect memory,carryover,reputation,loss_ledger,continuity_score
next=slice-smoke-next-next-next total_gain=228 average_continuity_score=153.6
```

### Campaign launcher confirmation

Use `--launcher-confirm --priority <priority>` to echo the selected run command
and replay contract before starting:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-confirm --priority continuity
```

Current continuity confirmation:

```text
launcher_confirm preset=public-chronicle priority=continuity confirmed=true
selected_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
selected_replay=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
contract version=pilgrim-loss-checklist-export-v1 final_seed=slice-smoke-next-next-next total_gain=228 average_continuity_score=153.6
after=inspect memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher session

Use `--launcher-session --priority <priority>` to record that confirmed action as
the start of a playable session:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-session --priority continuity
```

Current continuity session:

```text
launcher_session id=pilgrim-loss-public-chronicle-continuity-slice-smoke status=started confirmed=true
started preset=public-chronicle priority=continuity seed=slice-smoke first_goal=reputation first_plan=public-legacy
started_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
replay_contract=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
current_seed=slice-smoke-next-next-next total_gain=228 average_continuity_score=153.6
tracking=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher resume

Use `--launcher-resume --priority <priority>` to emit the resume command for the
recorded current seed and tracked inspection fields:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-resume --priority continuity
```

Current continuity resume:

```text
launcher_resume id=pilgrim-loss-public-chronicle-continuity-slice-smoke status=ready from_status=started
resume preset=public-chronicle priority=continuity seed=slice-smoke-next-next-next first_goal=reputation first_plan=public-legacy
resume_run=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
source_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
replay_contract=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
continuity total_gain=228 average_continuity_score=153.6
inspect=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher report

Use `--launcher-report --priority <priority>` to compare the original start
command with the resumed command after the current seed advances:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-report --priority continuity
```

Current continuity report:

```text
launcher_report id=pilgrim-loss-public-chronicle-continuity-slice-smoke status=compared resume_status=ready
compare preset=public-chronicle priority=continuity seed_advanced=true start_seed=slice-smoke resume_seed=slice-smoke-next-next-next
start_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
resume_run=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
unchanged_plan=pack=memory-chest route=ridge-pass anchor=open-common
changed_seed=slice-smoke=>slice-smoke-next-next-next
continuity total_gain=228 average_continuity_score=153.6
inspect=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher telemetry

Use `--launcher-telemetry --priority <priority>` to emit stable fields that
future UI/save surfaces can consume without parsing prose:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-telemetry --priority continuity
```

Current continuity telemetry:

```text
telemetry:version=pilgrim-loss-launcher-telemetry-v1
telemetry:session_id=pilgrim-loss-public-chronicle-continuity-slice-smoke
telemetry:session_status=started
telemetry:resume_status=ready
telemetry:report_status=compared
telemetry:preset=public-chronicle
telemetry:priority=continuity
telemetry:first_goal=reputation
telemetry:first_plan=public-legacy
telemetry:pack=memory-chest
telemetry:route=ridge-pass
telemetry:anchor=open-common
telemetry:start_seed=slice-smoke
telemetry:resume_seed=slice-smoke-next-next-next
telemetry:seed_advanced=true
telemetry:start_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
telemetry:resume_run=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
telemetry:replay_contract=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
telemetry:total_gain=228
telemetry:average_continuity_score=153.6
telemetry:inspect_targets=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher manifest

Use `--launcher-manifest --priority <priority>` to group launcher telemetry into
a text-first save boundary:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-manifest --priority continuity
```

Current continuity manifest:

```text
manifest:version=pilgrim-loss-launcher-manifest-v1
manifest:id=save-pilgrim-loss-public-chronicle-continuity-slice-smoke
manifest:save_status=ready
manifest:readiness_scope=prototype-evidence-not-release-ready
manifest:telemetry_version=pilgrim-loss-launcher-telemetry-v1
manifest:session_id=pilgrim-loss-public-chronicle-continuity-slice-smoke
manifest:statuses=session:started resume:ready report:compared
manifest:preset=public-chronicle priority=continuity first_goal=reputation first_plan=public-legacy
manifest:plan=pack:memory-chest route:ridge-pass anchor:open-common
manifest:seeds=start:slice-smoke resume:slice-smoke-next-next-next advanced:true
manifest:start_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
manifest:resume_run=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
manifest:replay_contract=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
manifest:continuity=total_gain:228 average_score:153.6
manifest:inspect_targets=memory,carryover,reputation,loss_ledger,continuity_score
manifest:boundary=save-ready
```

### Campaign launcher restore

Use `--launcher-restore --priority <priority>` to verify the manifest before
resuming from it:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-restore --priority continuity
```

Current continuity restore checklist:

```text
restore_checklist version=pilgrim-loss-launcher-restore-v1 manifest=save-pilgrim-loss-public-chronicle-continuity-slice-smoke ready=true
restore_status save=ready resume=ready report=compared
restore_check:1=manifest_version=pilgrim-loss-launcher-manifest-v1
restore_check:2=manifest_id=save-pilgrim-loss-public-chronicle-continuity-slice-smoke
restore_check:3=save_status=ready
restore_check:4=session_id=pilgrim-loss-public-chronicle-continuity-slice-smoke
restore_check:5=resume_seed=slice-smoke-next-next-next
restore_check:6=resume_command=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
restore_check:7=continuity=total_gain:228 average_score:153.6
restore_check:8=inspect_targets=memory,carryover,reputation,loss_ledger,continuity_score
restore_resume=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
restore_inspect=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher receipt

Use `--launcher-receipt --priority <priority>` to mark a verified manifest as
resumed:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-receipt --priority continuity
```

Current continuity receipt:

```text
restore_receipt version=pilgrim-loss-launcher-receipt-v1 id=resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke resumed=true
receipt_manifest id=save-pilgrim-loss-public-chronicle-continuity-slice-smoke ready=true save_status=ready
receipt_resume seed=slice-smoke-next-next-next command=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
receipt_status session=started resume=ready report=compared
receipt_checks count=8 verified=true
receipt_inspect=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher closeout

Use `--launcher-closeout --priority <priority>` to record what the receipt
completed and what remains inspectable:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-closeout --priority continuity
```

Current continuity closeout:

```text
launcher_closeout version=pilgrim-loss-launcher-closeout-v1 id=closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke status=closed
closeout_receipt id=resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke resumed=true seed=slice-smoke-next-next-next
completed=manifest_verified,restore_resumed,receipt_recorded
resumed_run=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
continuity total_gain=228 average_continuity_score=153.6
remaining_inspect=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher handoff

Use `--launcher-handoff --priority <priority>` to bundle closeout, resumed
command, and inspect targets for a future UI:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-handoff --priority continuity
```

Current continuity handoff packet:

```text
launcher_handoff version=pilgrim-loss-launcher-handoff-v1 id=handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke target=future-ui ready=true
handoff_readiness_scope=prototype-evidence-not-release-ready
handoff_closeout id=closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke status=closed receipt=resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
handoff_resume seed=slice-smoke-next-next-next command=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
handoff_completed=manifest_verified,restore_resumed,receipt_recorded
handoff_continuity total_gain=228 average_continuity_score=153.6
handoff_inspect_targets=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher UI summary

Use `--launcher-ui --priority <priority>` to turn the handoff packet into a
player-facing ready card:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui --priority continuity
```

Current continuity UI summary:

```text
launcher_ui version=pilgrim-loss-launcher-ui-v1 card=card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke ready=true target=future-ui
ui_readiness_scope=prototype-evidence-not-release-ready
ui_title=Resume Public chronicle / Public legacy
ui_subtitle=Continue from slice-smoke-next-next-next with 5 inspect targets
ui_meta preset=public-chronicle priority=continuity plan=public-legacy
ui_cta=Resume pilgrimage
ui_resume=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
ui_progress total_gain=228 average_continuity_score=153.6
ui_inspect=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher start card

Use `--launcher-start --priority <priority>` to present the initial confirmed run
as a player-facing start card before the save/restore path:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-start --priority continuity
```

Current continuity start card:

```text
launcher_start_card version=pilgrim-loss-launcher-start-card-v1 card=start-card-public-chronicle-continuity-slice-smoke confirmed=true target=future-ui
start_readiness_scope=prototype-evidence-not-release-ready
start_title=Start Public chronicle / Public legacy
start_subtitle=Begin at slice-smoke; next save seed slice-smoke-next-next-next
start_meta preset=public-chronicle priority=continuity plan=public-legacy
start_cta=Start pilgrimage
start_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
start_replay=cargo run --quiet -- --stream playable --seed slice-smoke --policy pilgrim-loss --campaign-replay --campaign-preset public-chronicle
start_progress next_seed=slice-smoke-next-next-next total_gain=228 average_continuity_score=153.6
start_inspect=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher card comparison

Use `--launcher-card-compare --priority <priority>` to show start and resume
cards side by side:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-compare --priority continuity
```

Current continuity card comparison:

```text
launcher_card_compare version=pilgrim-loss-launcher-card-comparison-v1 id=compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke target=future-ui
card_pair start=start-card-public-chronicle-continuity-slice-smoke resume=card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
start_title=Start Public chronicle / Public legacy
resume_title=Resume Public chronicle / Public legacy
start_cta=Start pilgrimage
resume_cta=Resume pilgrimage
start_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
resume_run=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
seed_change=slice-smoke=>slice-smoke-next-next-next
continuity total_gain=228 average_continuity_score=153.6
inspect_targets=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher card export

Use `--launcher-card-export --priority <priority>` to emit stable fields for the
start and resume cards:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export --priority continuity
```

Current continuity card export:

```text
export:version=pilgrim-loss-launcher-card-export-v1
export:id=export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
export:target=future-ui-save
export:comparison_id=compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
export:start_card_id=start-card-public-chronicle-continuity-slice-smoke
export:resume_card_id=card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
export:start_title=Start Public chronicle / Public legacy
export:resume_title=Resume Public chronicle / Public legacy
export:start_cta=Start pilgrimage
export:resume_cta=Resume pilgrimage
export:start_run=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
export:resume_run=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
export:seed_change=slice-smoke=>slice-smoke-next-next-next
export:total_gain=228
export:average_continuity_score=153.6
export:inspect_targets=memory,carryover,reputation,loss_ledger,continuity_score
```

### Campaign launcher card export receipt

Use `--launcher-card-export-receipt --priority <priority>` to confirm that the
stable card export fields are ready for launcher UI adoption:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export-receipt --priority continuity
```

Current continuity card export receipt:

```text
receipt:version=pilgrim-loss-launcher-card-export-receipt-v1
receipt:id=receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
receipt:accepted=true
receipt:adoption_target=launcher-ui
receipt:readiness_scope=prototype-evidence-not-release-ready
receipt:export_id=export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
receipt:export_target=future-ui-save
receipt:comparison_id=compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
receipt:field_count=12
receipt:required_fields=start_card_id,resume_card_id,start_title,resume_title,start_cta,resume_cta,start_run,resume_run,seed_change,total_gain,average_continuity_score,inspect_targets
receipt:ready_boundary=ui-adoption
```

### Campaign launcher adoption packet

Use `--launcher-adoption-packet --priority <priority>` to bundle the accepted
card export receipt with the first launcher UI handoff target:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-adoption-packet --priority continuity
```

Current continuity adoption packet:

```text
adoption:version=pilgrim-loss-launcher-adoption-packet-v1
adoption:id=adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
adoption:ready=true
adoption:target=launcher-ui
adoption:readiness_scope=prototype-evidence-not-release-ready
adoption:handoff_target=future-ui
adoption:receipt_id=receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
adoption:export_id=export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
adoption:comparison_id=compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
adoption:ui_cards=start-card-public-chronicle-continuity-slice-smoke,card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
adoption:required_fields=start_card_id,resume_card_id,start_title,resume_title,start_cta,resume_cta,start_run,resume_run,seed_change,total_gain,average_continuity_score,inspect_targets
adoption:next_boundary=launcher-ui-render
```

### Campaign launcher UI render packet

Use `--launcher-ui-render-packet --priority <priority>` to turn the accepted
adoption packet into render-ready start and resume card slots:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-render-packet --priority continuity
```

Current continuity UI render packet:

```text
render:version=pilgrim-loss-launcher-ui-render-packet-v1
render:id=render-adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
render:ready=true
render:target=launcher-ui-render
render:readiness_scope=prototype-evidence-not-release-ready
render:layout=start-resume
render:adoption_id=adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
render:handoff_target=future-ui
render_slot:start card=start-card-public-chronicle-continuity-slice-smoke title=Start Public chronicle / Public legacy cta=Start pilgrimage command=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
render_slot:resume card=card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke title=Resume Public chronicle / Public legacy cta=Resume pilgrimage command=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
render:next_boundary=launcher-ui-screen
```

### Campaign launcher UI screen summary

Use `--launcher-ui-screen --priority <priority>` to frame the render packet as a
player-facing launch screen:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-screen --priority continuity
```

Current continuity UI screen summary:

```text
screen:version=pilgrim-loss-launcher-ui-screen-v1
screen:id=screen-render-adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
screen:status=render-ready
screen:readiness_scope=prototype-evidence-not-release-ready
screen:render_id=render-adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
screen:title=Public chronicle launcher
screen:subtitle=Choose start or resume for Public legacy with 228 continuity gain
screen:slots primary=start secondary=resume
screen:progress total_gain=228 average_continuity_score=153.6
screen_slot:start card=start-card-public-chronicle-continuity-slice-smoke cta=Start pilgrimage command=cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest --route ridge-pass --anchor open-common
screen_slot:resume card=card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke cta=Resume pilgrimage command=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
screen:next_boundary=player-choice
```

### Campaign launcher player choice packet

Use `--launcher-player-choice --priority <priority> --choice <start|resume>` to
record whether the player starts fresh or resumes from the saved seed:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-player-choice --priority continuity --choice resume
```

Current continuity resume choice:

```text
choice:version=pilgrim-loss-launcher-player-choice-v1
choice:id=choice-screen-render-adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke-resume
choice:status=choice-recorded
choice:screen_id=screen-render-adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
choice:selected_slot=resume
choice:selected_card=card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
choice:selected_seed=slice-smoke-next-next-next
choice:selected_command=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
choice:available_slots=start,resume
choice:next_boundary=launch-command
```

### Campaign launcher command receipt

Use `--launcher-command-receipt --priority <priority> --choice <start|resume>`
to confirm the selected command is ready to execute:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-command-receipt --priority continuity --choice resume
```

Current continuity resume command receipt:

```text
command_receipt:version=pilgrim-loss-launcher-command-receipt-v1
command_receipt:id=command-receipt-choice-screen-render-adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke-resume
command_receipt:ready=true
command_receipt:kind=resume-command
command_receipt:readiness_scope=prototype-evidence-not-release-ready
command_receipt:choice_id=choice-screen-render-adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke-card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke-resume
command_receipt:selected_slot=resume
command_receipt:selected_card=card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke
command_receipt:selected_seed=slice-smoke-next-next-next
command_receipt:command=cargo run --quiet -- --stream playable --seed slice-smoke-next-next-next --pack memory-chest --route ridge-pass --anchor open-common
command_receipt:checks=slot-selected,seed-bound,command-present
command_receipt:next_boundary=execute-launch-command
```

## Good stopping point

The text-first launcher can now present start/resume options, record a player
choice, and confirm the selected command is ready to execute as prototype
evidence. Run `pwsh -NoProfile -File tests\check-launcher-readiness-scope.ps1`
to verify launcher outputs do not imply release readiness.
