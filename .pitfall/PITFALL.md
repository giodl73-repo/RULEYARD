# BANISH PITFALL Index

BANISH uses PITFALL to preserve local doctrine for world-building simulation,
playable-slice evidence, shared-kernel boundaries, and originality constraints.

| Namespace | Kind | Path | Owner |
|---|---|---|---|
| `banish` | `principles` | [banish-principles.md](banish-principles.md) | BANISH maintainer |
| `banish` | `invariants` | [banish-invariants.md](banish-invariants.md) | BANISH maintainer |
| `banish` | `pitfalls` | [banish-pitfalls.md](banish-pitfalls.md) | BANISH maintainer |

## Integration

- ROLES: `.roles/ROLE.md` reviewers check simulation claims, shared RALLY,
  MUDDLE, and SCENARIUM boundaries, originality, and player-facing readiness.
- VTRACE: `docs/vtrace/` rows cite or preserve these doctrine IDs when
  requirements, verification, validation, or review gates depend on them.
- Tests: deterministic stream, gamepack, and playable commands are evidence
  for doctrine only when they preserve seed, policy, result, and scope labels.
- Launcher packets: outputs that expose `ready`, save/restore readiness, render
  readiness, UI handoff, or command receipts must preserve
  `readiness_scope=prototype-evidence-not-release-ready` until release gates
  explicitly close.
