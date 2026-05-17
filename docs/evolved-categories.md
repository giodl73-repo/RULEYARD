# Evolved World-Builder Categories

## What the rubric is telling us

The 50-game corpus does not primarily split by theme, camera, setting, or
historical period. It splits by **pressure engine**: what the game makes scarce,
how failure becomes legible, and whether the settlement is a durable place, a
social body, a story machine, a logistics machine, or a repeatable run.

The strongest corpus-wide axes are:

| Axis | Corpus signal | Meaning for BANISH |
|---|---|---|
| Logistics Friction | 7.04 average | Pathing, storage, throughput, and service bottlenecks are central to world-builder identity. |
| Resource Legibility | 6.94 average | Players need to read which loop failed before failure becomes useful. |
| Failure Texture | 6.36 average | Collapse is valuable when it teaches a specific next design question. |

Survival pressure is important, but not sufficient. BANISH should not build one
generic "survive or die" simulator. It should build several simulators that
explain different kinds of failure.

## Evolved categories

### 1. Deep Fortress / Logistics Machine

**Definition:** The world is a system of flows, queues, bottlenecks,
transformations, and cascading failures.

**Corpus profile:** 16 games tagged `deep-fortress`.

**Dominant axes:** logistics friction, resource legibility, failure texture.

**BANISH implication:** This becomes the **Logistics Flow** stream. It should
simulate storage, paths, service access, transport capacity, waste, maintenance,
and diagnostics. The win condition is not survival; it is whether the player can
see why throughput failed.

### 2. Exile Village / Frontier Survival

**Definition:** A local town tries to keep food, fuel, shelter, labor, and
seasonal risk in balance.

**Corpus profile:** 14 games tagged `exile-village`.

**Dominant axes:** resource legibility, logistics friction, survival pressure.

**BANISH implication:** This remains the **First Winter** control stream. It is
the baseline for material survival and should stay compact enough that every
failure is readable.

### 3. Society Survival

**Definition:** The settlement can materially survive while socially failing.
Trust, legitimacy, law, morale, class, fear, or institutional order become
survival resources.

**Corpus profile:** 8 games tagged `society-survival`.

**Dominant axes:** social stability, event story pressure, failure texture.

**BANISH implication:** This becomes the **Household Stability** stream. First
Winter's scalar `stability` metric is only a placeholder; the real simulator
should model groups or households with different tolerance, trust, and needs.

### 4. Story Colony

**Definition:** The settlement is a story generator because people, incidents,
relationships, wounds, quirks, and external events co-author the run.

**Corpus profile:** 8 games tagged `story-colony`.

**Dominant axes:** event story pressure, failure texture, population
individuality.

**BANISH implication:** This is now the **Story Colony** stream. It follows
Household Stability and models colonist bonds, stress, scars, memories,
memorable incidents, and continuity without making harm the only story output.

### 5. Storm Cycle / Run Settlement

**Definition:** The settlement is one run in a larger campaign loop. It is meant
to be solved, cashed out, abandoned, moved, restored, or repeated.

**Corpus profile:** 4 games tagged `storm-cycle`.

**Dominant axes:** settlement tempo, resource legibility, meta-progression fit.

**BANISH implication:** This is now the **Storm Cycle** stream. It stays
separate from First Winter because "durable town" and "repeatable settlement
run" produce different design questions: completion, abandonment, carryover,
reputation, and campaign pressure.

## New BANISH category map

| Stream | Category | Primary simulator question |
|---|---|---|
| First Winter | Exile Village / Frontier Survival | Which material loop fails first, and can the player read it? |
| Logistics Flow | Deep Fortress / Logistics Machine | Which bottleneck causes cascading failure? |
| Household Stability | Society Survival | Which policy keeps the town alive but breaks trust? |
| Story Colony | Character/Event Colony | Which agent states make a run memorable rather than merely optimal? |
| Storm Cycle | Run Settlement | What should carry over after a settlement is solved or lost? |

## Design conclusion

BANISH should evolve into **multiple video-game design streams**. The first
wave proved the control model. The 50-game rubric says the next useful move is
not another food/fuel variant; it is a second simulator that explains either
social failure or logistics failure.

Recommended next implementation order:

1. **Household Stability** because social stability is the largest gap between
   First Winter and the corpus. This stream is now active.
2. **Logistics Flow** because it is the strongest corpus-wide axis. This stream
   is now active.
3. **Storm Cycle** because it changes settlement tempo and campaign structure.
   This stream is now active.
4. **Story Colony** after households/groups exist. This stream is now active.

See [`streams.md`](streams.md) for active CLI commands and current policy
signals.
