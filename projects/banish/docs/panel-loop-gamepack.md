# BANISH Panel-Loop Gamepack

Status: scenario pack  
Data: [`data\panel-loop-gamepack.json`](..\data\panel-loop-gamepack.json)  
Validation: `cargo run --quiet --bin validate-gamepack -- data\panel-loop-gamepack.json`

## Goal

Define ten BANISH game seeds reviewed through the TRACKER
[`Knowledge Systems Panel Loop`](..\..\..\dependency-systems\knowledge-systems-panel-loop.md).
Unlike the first two packs, this pack requires all current Knowledge Systems:
**LUCIA**, **MAXIM**, **CERES**, **PORTO**, **CANON**, **FAUNA**, **FLORA**, and
**RITE**.

Each seed carries:

- a BANISH scenario thesis,
- per-system contribution text,
- panel-loop metadata for brief, artifact, five reviewer voices, innovation, and
  handoff,
- 0-4 scores for playability, grammar, usefulness, evidence readiness, boundary
  discipline, rubric learning, and cross-system coupling.

## Ten game seeds

| # | Game | Core pressure | Panel-loop innovation |
|---:|---|---|---|
| 1 | Ice Bridge Tithe | Seasonal ice route, shrine tithe, seal migration, and reed-bank damage. | Seasonal access as a route-plus-legitimacy window. |
| 2 | Miller Crows' Appeal | Crow learning, mill grain, field rotation, and public appeal. | Animal learning as more than static pest pressure. |
| 3 | Bone Ash Orchard | Orchard renewal, fox dens, protected ancestor material, and food recovery. | Protected material bridges RITE, LUCIA, CERES, and FLORA. |
| 4 | Salt Road Lambing | Salt trade, lambing week, thaw roads, browse, and first-milk vow. | Animal lifecycle timing as a scoring concern. |
| 5 | Bell Mine Lichen | Mine reopening, goats, lichen warning signs, fuel, and bell oath. | Separate sourced mechanism prompts from asserted facts. |
| 6 | Feast of Empty Nets | Otter raids, clogged weirs, public feast, and ration trust. | Public distribution rites make shortages socially visible. |
| 7 | Widow Hill Firebreak | Firebreak urgency, widow allotments, nesting hares, and grave grass. | Emergency exceptions as a repeated RITE/BANISH category. |
| 8 | Turnip Saint Quarantine | Livestock fever, fodder harvest, market gate, and saint-day travel. | Health-pressure seeds need explicit source custody. |
| 9 | Charcoal Bee Bargain | Coppice wood, bee forage, charcoal, honey, and winter bargain. | Cooperative production rites differ from taboo pressure. |
| 10 | Flooded Ink House | Flooded ledgers, beaver channel shifts, alder roots, and witness naming. | Record custody bridges CANON, LUCIA, RITE, and BANISH. |

## Panel-loop gate

A panel-loop seed should not move from pack to prototype planning until it scores
at least 3/4 on every axis.

| Axis | What must be visible |
|---|---|
| BANISH playability | A repeated lossy player choice. |
| Repo grammar | Every Knowledge System contribution uses that repo's own grammar. |
| Consumer usefulness | Downstream repos can turn the seed into fixtures or validators. |
| Evidence readiness | Source prompts, fixture path, or validation command is named. |
| Boundary discipline | No Knowledge System absorbs sibling-owned work. |
| Rubric learning | The panel identifies a reusable scoring insight or explicitly caps it. |
| Cross-system coupling | The systems form one dilemma, not parallel labels. |

## Validation

```powershell
cargo run --quiet --bin validate-gamepack -- data\panel-loop-gamepack.json
git grep -n "Ice Bridge Tithe" -- docs\panel-loop-gamepack.md data\panel-loop-gamepack.json
```
