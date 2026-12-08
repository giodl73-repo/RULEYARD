# BANISH Game Analysis Notes

## Purpose

These notes start BANISH's video-game design analysis corpus. Each entry records
high-level world-building patterns that can become simulator hypotheses. The
entries intentionally avoid copied rules, tables, event text, maps, UI, or
balance data.

## BANISH-01: Banished pattern

**Source:** Shining Rock's official page describes exiled travelers restarting
in a new land, with village construction, worker/inventory management, crafting,
trade, winter/disaster preparation, and mixed food sources.
https://www.shiningrocksoftware.com/game/

**Observed pattern:** The pressure is local and material. The settlement is a
survival machine where food, fuel, housing, and labor must remain in balance.

**Simulator implication:** First Winter's baseline profile should remain the
`exile-village` profile: moderate events, clear resource loops, and survival
measured primarily through food/fuel/housing shortage.

**Confidence:** High.

## BANISH-02: Frostpunk pattern

**Source:** 11 bit studios describes Frostpunk as a society survival game where
the ruler of the last city manages citizens and infrastructure.
https://www.frostpunkgame.com/

**Observed pattern:** The city is not just a resource machine; it is a society
under stress. Infrastructure failure and social legitimacy are coupled.

**Simulator implication:** BANISH needs a `stability` metric and a
`society-survival` profile that can survive materially while still failing
socially.

**Confidence:** Medium-high.

## BANISH-03: RimWorld pattern

**Source:** RimWorld's Steam page describes a colony sim driven by an AI
storyteller; it foregrounds moods, needs, wounds, relationships, generated
worlds, weather, fires, raids, and other story events.
https://store.steampowered.com/app/294100/RimWorld/

**Observed pattern:** The design center is not optimization alone. External
events and individual colonist states co-author the story.

**Simulator implication:** BANISH should track event-year rate now and prototype
population individuality later. First Winter should avoid pretending all
world-builder pressure is deterministic resource math.

**Confidence:** High.

## BANISH-04: Dwarf Fortress pattern

**Source:** Dwarf Fortress's Steam page emphasizes generated worlds,
civilizations, personalities, starvation, madness, weather, geology, and many
interacting material/body systems.
https://store.steampowered.com/app/975370/Dwarf_Fortress/

**Observed pattern:** Depth comes from interacting systems that fail in specific
ways. Failure is a learning surface, not merely a lose condition.

**Simulator implication:** BANISH validation findings should explain the failure
texture: collapse, recurring shortage, low stability, fragile survival, and
event pressure should be distinguishable.

**Confidence:** High.

## BANISH-05: Against the Storm pattern

**Source:** Against the Storm's Steam page describes a roguelite city builder
with networks of settlements, species needs, recurring storms, biomes,
modifiers, queen impatience, and carried-forward progression.
https://store.steampowered.com/app/1336490/Against_the_Storm/

**Observed pattern:** Settlement-building can be run-based rather than a single
endless town. External countdown pressure changes what "good enough" means.

**Simulator implication:** BANISH should include a `storm-cycle` profile now,
but defer meta-progression until multiple simulations can feed a larger layer.

**Confidence:** High.
