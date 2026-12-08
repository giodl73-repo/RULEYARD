# PITFALL Doctrine Integration

## Scope

Add AMAZE's PITFALL doctrine index for recurring physical escape-room failure
classes, then connect it to README discovery, design-system rules, lifecycle
gates, roles, scoring, and harness validation.

## Findings

- Search can become undirected engagement unless every puzzle beat names its
  aha, clue source, red herring posture, stuck signal, and hint ladder.
- Magical props can be satisfying prototypes while still failing durability,
  transport, reset, spare, abuse, or staff-recovery needs.
- Operators need visible room state, stuck signals, false-positive and
  false-negative handling, intervention triggers, and recovery authority.
- Reset must be designed and verified under schedule pressure, not left to
  designer memory.
- Safety review has to start at the brief and floorplan stage; unresolved
  egress, override, hazard, accessibility, or extraction issues block
  promotion.

## Integration

- `.pitfall/PITFALL.md` indexes AMAZE principles, invariants, and pitfalls.
- `.pitfall/amaze-principles.md` maps durable decision rules to the design
  system, lifecycle contract, roles, harness, and scoring evidence.
- `.pitfall/amaze-invariants.md` records room-surface, safety, physical-beat,
  forward-versioning, and product-owned fixture boundaries.
- `.pitfall/amaze-pitfalls.md` records mitigated failure classes for future room
  design, simulation, build, playtest, and ops passes.

## Validation

Planned before commit:

```powershell
cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- check --room rooms\TEMPLATE
cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- bench --rooms rooms --open
git diff --check
```
