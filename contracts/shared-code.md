# Shared code contract v1

| Component | Owns |
| --- | --- |
| RALLY | Seeded validation, ordered events, findings, and evidence reports |
| COURT | Portable snapshots, available actions, view intent, and adapter contracts |
| MUDDLE | Command and session UI, transcripts, and host adapters |
| RACKET | COURT-to-runtime frame planning, diagnostics, and adapter behavior |
| Each game | Rules, action legality, state transitions, hidden data, balance, art, and release criteria |

Games depend on shared contracts through adapters. Shared crates remain independent of project rules and paths. A project can adopt evidence recording without choosing a renderer.

Promote a new shared behavior after two contrasting consumers demonstrate the same semantics. Provide a passing case and a structured rejection case, document versioning and rollback, and run compatibility checks on every affected consumer before changing a released contract. Keep optional capabilities explicit so a puzzle validator and a playable runtime can share evidence while supporting different actions.
