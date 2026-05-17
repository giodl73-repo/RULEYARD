# BANISH 50-Game World-Builder Corpus

## Purpose

This is BANISH's first 50-game review pass. It is a pattern matrix, not a rules
archive: each row records a public source URL, an abstract profile, rubric
pressure scores, and the simulator lesson BANISH should test next. It avoids
commercial rules tables, copied event text, balance values, maps, UI, or asset
descriptions.

Full structured data lives in [`../data/world-builder-corpus.csv`](../data/world-builder-corpus.csv).

## Coverage summary

| Slice | Count | Examples | BANISH use |
|---|---:|---|---|
| Local survival towns | 14 | Banished, Timberborn, Farthest Frontier, Settlement Survival | First Winter baseline and resource-legibility tests. |
| Society survival | 8 | Frostpunk, Tropico 6, IXION, They Are Billions | Stability, legitimacy, and crisis-law simulation. |
| Character/story colonies | 8 | RimWorld, Going Medieval, Clanfolk, Kenshi | Future household/agent individuality simulator. |
| Deep logistics/fortress/factory | 16 | Dwarf Fortress, Anno 1800, Oxygen Not Included, Factorio | Logistics drag, failure texture, and diagnostic output. |
| Run-based/placement tempo | 4 | Against the Storm, ISLANDERS, Dorfromantik, Terra Nil | Settlement tempo and campaign carryover. |

## Findings

### BANISH-50-01: Survival is not enough.

Many games use collapse pressure, but the strongest design lessons come from
what kind of collapse happened: material shortage, environmental shock, social
instability, logistics jam, or external event pressure. BANISH should keep
validation findings specific instead of reporting only pass/fail survival.

### BANISH-50-02: Resource legibility is the control surface.

Games with heavy logistics or survival pressure need clear feedback on which
loop failed. BANISH's simulator should continue reporting food, wood/fuel,
housing, shortage years, blocked planner turns, stability, and event rate as
separate metrics.

### BANISH-50-03: Social stability is the first missing simulator.

The corpus repeatedly points to trust, law, legitimacy, morale, family, class,
or institutional order. First Winter now has a scalar `stability` metric, but
BANISH needs a follow-up simulator where households or groups react differently
to policy.

### BANISH-50-04: World-builder tempo splits into durable-town and repeated-run.

Some designs ask the player to keep one place alive indefinitely. Others ask the
player to solve a settlement, bank progress, and start again. BANISH should not
force both into one simulator; it should keep `exile-village` and `storm-cycle`
as separate profile families.

### BANISH-50-05: Failure texture is the BANISH differentiator.

TIGRIS uses disagreement; HUNT uses review gates. BANISH should use readable
failure texture: every simulation loss should explain the next design question.

## Current profile distribution

| Profile | Count | Role |
|---|---:|---|
| `exile-village` | 14 | Local material survival and readable town pressure. |
| `society-survival` | 8 | Social order, crisis, legitimacy, and external threat. |
| `story-colony` | 8 | Agent individuality, relationships, and emergent incidents. |
| `deep-fortress` | 16 | Logistics drag, system depth, and failure diagnostics. |
| `storm-cycle` | 4 | Repeated settlement tempo and campaign fit. |

## Next simulator implications

1. Add a **Household Stability** simulator for family/class/morale pressure.
2. Add a **Logistics Flow** simulator for storage, paths, transport, and service
   bottlenecks.
3. Add a **Storm Cycle** simulator for run-based settlement decisions and
   campaign carryover.
4. Keep First Winter as the control model for material survival.

The category interpretation is now captured in
[`evolved-categories.md`](evolved-categories.md).
