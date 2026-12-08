# BANISH Nature-Rite Gamepack

Status: scenario pack  
Data: [`data\nature-rite-gamepack.json`](..\data\nature-rite-gamepack.json)  
Validation: `cargo run --quiet --bin validate-gamepack -- data\nature-rite-gamepack.json`

## Goal

Define ten distinct BANISH game seeds that use **FAUNA**, **FLORA**, and
**RITE** together. This pack closes the missing BANISH styles around living
ecology, plant succession, and meaning-under-pressure.

Each game must use:

- **FAUNA** for animals as living pressure: herds, pests, predators,
  pollinators, vectors, migration, livestock, and fear.
- **FLORA** for plant systems: growth, succession, blight, crops, forests,
  orchards, fuel, medicine, fiber, soil, and regeneration debt.
- **RITE** for meaning systems: taboo, sacred place, calendar, mourning, oath,
  legitimacy, pilgrimage, and costly obligation.

## Ten game seeds

| # | Game | Core pressure | Strongest hinge |
|---:|---|---|---|
| 1 | Wolf Orchard Wake | Predators enter a mourning orchard at harvest time. | FAUNA + RITE |
| 2 | Goats of the Sacred Ridge | Drought pushes livestock onto oath-bound pasture. | FAUNA + FLORA + RITE |
| 3 | Rat Year Granary Rite | Pest bloom meets sacred famine-store seals. | FAUNA + RITE |
| 4 | Bees Before the Frost | Pollinators, flowers, and harvest procession compete for the last warm week. | FAUNA + FLORA + RITE |
| 5 | Blackthorn Boundary | A hedge protects fields but blocks rescue. | FLORA + RITE |
| 6 | Fever Marsh Procession | Disease-vector marsh pressure collides with boundary ritual. | FAUNA + RITE |
| 7 | Moth Year Cloth Fast | Material pests threaten wool during a protected ritual-cloth fast. | FAUNA + FLORA + RITE |
| 8 | Elk Road Pilgrimage | Migration crosses a sacred road on a fixed calendar. | FAUNA + RITE |
| 9 | Ash Grove Fire Vow | Firebreaks, nesting habitat, and oath groves collide. | FLORA + RITE |
| 10 | Salmon Bell Funeral | River food, willow weirs, and funeral attendance share one weather window. | FAUNA + FLORA + RITE |

## Cross-system rubric

Score each game 0-4 on each axis. A game is ready for prototype planning only
when every axis is at least 3.

| Axis | 0 | 2 | 4 |
|---|---|---|---|
| BANISH playability | The idea is theme only. | The player pressure is named. | The player must make a clear, repeated, lossy choice. |
| FAUNA living pressure | Animals are decorative. | An animal role is named. | Animal behavior changes timing, safety, food, labor, disease, or trust. |
| FLORA growth/succession | Plants are scenery or generic yield. | A plant resource is named. | Growth, regeneration, blight, soil, succession, fuel, medicine, or fiber changes the decision. |
| RITE meaning/obligation | Ritual is flavor text. | A rite or taboo is named. | Sacred obligation changes what choices are legitimate, forbidden, costly, or trusted. |
| Cross-system coupling | Systems are parallel labels. | Two systems touch the same scenario. | Animal, plant, and ritual pressures form one indivisible player dilemma. |

## Validation

```powershell
cargo run --quiet --bin validate-gamepack -- data\nature-rite-gamepack.json
git grep -n "Wolf Orchard Wake" -- docs\nature-rite-gamepack.md data\nature-rite-gamepack.json
```
