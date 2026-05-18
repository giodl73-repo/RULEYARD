# PORTO/CERES Map-Economy Project

Status: project map  
Date: 2026-05-17

## Goal

Create a BANISH game slice where the playable map is grounded by PORTO, the
settlement economy is grounded by CERES, and facilities use RLINE
`rfacility-core` as the shared vocabulary.

This is not a new engine. It is a cross-system design packet that lets BANISH
test a world-building loop with real place constraints and economic consequences.

## Project thesis

BANISH gets stronger when the map is not just background. A forge, granary,
hearth hall, kiln, roadhead, or market should matter because:

1. PORTO says where it sits and how routes, terrain, climate, and seasonality
   constrain it.
2. RLINE `rfacility-core` gives the facility a product-neutral shape.
3. CERES says whether the facility/industry works economically at that settlement
   scale and ownership model.
4. BANISH turns those facts into playable pressure: repair delays, winter travel,
   supply fragility, civic warmth, abandonment, memory, and loss.

## First map: Ash Vale

Use PORTO's provisional `ash-vale` seed region as the first BANISH map packet.

| PORTO place | BANISH role | CERES/RLINE facility fit |
|---|---|---|
| Riverford | market town / regional access anchor | market-facing forge, wagon repair, civic services |
| Hillkiln | upland village / fragile industry site | small shared forge, kiln yard, charcoal-dependent workshop |
| Pineclay Wood | resource node | fuelwood, charcoal, clay inputs |
| Southgate Roadhead | external connector | imported stock, trade route, evacuation/resupply edge |

## Facility alignment

| Facility | RLINE `rfacility-core` category | CERES owns | PORTO owns | BANISH owns |
|---|---|---|---|---|
| Shared forge | `Production`, possibly `Civic` | capital cost, throughput, payback, coop/civic viability | Hillkiln vs Riverford access burden | repair availability, tool failure, winter maintenance drama |
| Granary | `Storage`, `Civic` | facility economics if cataloged later | route reach to hamlets and flood/winter risk | food buffer, legitimacy, spoilage, free-riding pressure |
| Hearth hall | `Civic`, `Utility` | facility economics if cataloged later | heated-route network and exposure | cold break rate, civic warmth, household survival |
| Kiln yard | `Production`, `Utility` | baking/pottery/smithing input economics | clay/fuel route fragility | build queue, bottleneck, repair/craft availability |
| Roadhead market | `Market`, `Transport` | market viability when cataloged | regional access and toll risk | trade cadence, shortages, rumors, hoarding |

## First playable loop

Working title: **Ash Vale: Last Road Before Winter**

The player manages a small moving or fragile settlement network before winter.
The core choice is not "build everything." The core choice is where to keep
facilities alive when routes degrade.

### Turn pressure

1. Choose which facilities remain active this season.
2. Assign labor to routes, maintenance, production, or household needs.
3. Resolve PORTO route constraints: mud, winter closure, flood, toll, capacity.
4. Resolve CERES facility implications: which industries remain viable at the
   current access burden.
5. Resolve BANISH outcomes: repairs missed, food saved, warmth network preserved,
   memory gained/lost, abandonment pressure.

## First design questions

| Question | Source system |
|---|---|
| Is Hillkiln's shared forge still valuable if wet winter breaks wagon reliability? | PORTO + CERES |
| Does Riverford's market access justify higher dependence on imported fuel or stock? | PORTO + CERES |
| Does maintaining the Riverford-Hillkiln road beat adding a new facility? | PORTO + BANISH |
| Which facility loss is most legible to the player: forge, granary, hearth hall, kiln, or roadhead? | BANISH |
| Can `rfacility-core` express the facility shape without absorbing CERES economics or BANISH mechanics? | RLINE |

## Validation path

1. PORTO: Ash Vale has places, routes, access profiles, and provisional custody.
2. RLINE: `rfacility-core` validates product-neutral facility specs.
3. CERES: catalog entries project to `FacilitySpec` while keeping economics local.
4. BANISH: project map identifies playable pressures without adding mechanics yet.

## Non-goals

- Do not move BANISH game mechanics into PORTO, CERES, or RLINE.
- Do not move CERES economic formulas into RLINE.
- Do not make PORTO a real GIS system before the game slice proves the need.
- Do not treat Ash Vale as sourced geography; it is provisional until backfilled.
