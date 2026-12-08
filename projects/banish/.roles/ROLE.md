# BANISH Role Index

Roles for reviewing BANISH as a world-building simulation lab and playable
game-design product. Read this file before changing simulation policy, evidence
contracts, shared dependencies, or the Pilgrim Loss playable slice.

## Parliament roles

| File | Voice | Primary tension |
|---|---|---|
| `parliament/world-building-systems-designer.md` | World-Building Systems Designer | Legible interacting systems vs. arbitrary complexity |
| `parliament/simulation-evidence-auditor.md` | Simulation Evidence Auditor | Reproducible claims vs. persuasive-looking output |
| `parliament/playable-slice-producer.md` | Playable Slice Producer | Player value vs. simulator and launcher machinery |
| `parliament/shared-kernel-boundary-engineer.md` | Shared Kernel Boundary Engineer | BANISH policy vs. reusable RALLY, MUDDLE, and SCENARIUM contracts |
| `parliament/originality-and-provenance-reviewer.md` | Originality & Provenance Reviewer | Genre learning vs. copying identifiable commercial content |
| `parliament/skeptical-game-director.md` | Skeptical Game Director | Expansive ideation vs. one coherent game worth building |

## Editorial roles

| File | Role | Checks |
|---|---|---|
| `editorial/evidence-contract-editor.md` | Evidence Contract Editor | Seeds, metrics, findings, comparisons, and packet fields remain stable and interpretable |
| `editorial/product-narrative-editor.md` | Product Narrative Editor | README, commands, plans, and findings describe the same current product |

## Stakeholder roles

| File | Stakeholder | Primary concern |
|---|---|---|
| `stakeholders/world-builder-player.md` | World-Builder Player | Decisions create understandable consequences and meaningful recovery |
| `stakeholders/gameplay-programmer.md` | Gameplay Programmer | The slice can evolve without policy leaking into shared crates |
| `stakeholders/future-agent.md` | Future Agent | Work can resume from explicit commands, boundaries, evidence, and stop gates |

## Review order

1. Use the World-Building Systems Designer and Simulation Evidence Auditor for
   simulator or metric changes.
2. Add the Shared Kernel Boundary Engineer for RALLY, MUDDLE, SCENARIUM, or
   other cross-repository work.
3. Use the Playable Slice Producer and World-Builder Player for player-facing
   commands, launchers, or vertical-slice changes.
4. Use the Originality & Provenance Reviewer when reference games, external
   research, names, assets, or genre claims are involved.
5. Use the Skeptical Game Director before expanding the product surface.
6. Finish promoted evidence and product documentation with both editorial
   roles.

## Required review output

Record concrete findings, not role-play prose:

- owner-boundary violations;
- unsupported or non-reproducible claims;
- player-facing complexity that can be deleted;
- compatibility, migration, and rollback gaps;
- originality or provenance risks;
- the smallest evidence needed to pass or falsify the change.
