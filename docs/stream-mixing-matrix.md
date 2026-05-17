# BANISH Stream Mixing Matrix

BANISH streams are a reusable design palette, not a requirement that every game
use every system. A game direction should choose a small **core** cluster, a few
**support** streams, and explicitly avoid streams that would blur its promise.

Legend:

- **Core:** the game cannot work without this stream.
- **Support:** useful pressure or texture, but not the main loop.
- **Avoid:** interesting elsewhere, but likely distracts from this game.

## Game-direction matrix

| Game direction | Core streams | Support streams | Avoid or defer |
|---|---|---|---|
| Moving settlement survival | Pilgrim Engine, Storm Cycle, Legible Loss | Lowland Bell, Salt Year, Lantern Census | Rootwater, Hearthline until the moving loop is clear |
| Civic food and politics | Common Granary, Last Market Day, Household Stability | Blacksoil Compact, Lantern Census, Orchard Law | Pilgrim Engine if permanence is the fantasy |
| Disaster readiness | Lowland Bell, Salt Year, Lantern Census | Storm Cycle, Hearthline, Legible Loss | Common Granary unless distribution politics are central |
| Living terrain ecology | Rootwater, Orchard Law, Salt Year | Blacksoil Compact, Logistics Flow, Legible Loss | Last Market Day unless markets mediate ecology |
| Winter infrastructure | Hearthline, First Winter, Logistics Flow | Household Stability, Common Granary, Lantern Census | Rootwater unless terrain growth is the hook |
| Story colony memory | Story Colony, Lantern Census, Orchard Law | Pilgrim Engine, Legible Loss, Lowland Bell | Blacksoil Compact unless industrial debt drives character drama |
| Industrial repair compact | Blacksoil Compact, Common Granary, Last Market Day | Salt Year, Household Stability, Lantern Census | Rootwater unless industry is ecological, not civic |
| Campaign anthology | Legible Loss, Storm Cycle, Pilgrim Engine | Any one disaster or civic stream per chapter | More than three simultaneous prototype streams |

## Stream families

| Family | Streams | What it contributes |
|---|---|---|
| Movement and campaign | Pilgrim Engine, Storm Cycle, Legible Loss | What carries forward, what is abandoned, and what becomes memory. |
| Civic legitimacy | Common Granary, Last Market Day, Household Stability, Orchard Law | Whether shared resources remain trusted under stress. |
| Visibility and warning | Lantern Census, Lowland Bell, Last Market Day | Whether crisis becomes visible before collapse. |
| Environmental debt | Salt Year, Blacksoil Compact, Rootwater | Whether abundance creates future repair obligations. |
| Infrastructure as map | Hearthline, Rootwater, Logistics Flow, Lowland Bell | Whether routes, heat, water, and evacuation are spatial commitments. |
| Character continuity | Story Colony, Orchard Law, Lantern Census, Pilgrim Engine | Whether events become durable community memory instead of isolated incidents. |

## Recommended first playable spines

| Candidate | Core promise | Core streams | Why it is strong now |
|---|---|---|---|
| Pilgrim Loss | A moving settlement survives by deciding what can be packed, anchored, salvaged, or abandoned. | Pilgrim Engine, Storm Cycle, Legible Loss | Now runnable as `--stream pilgrim-loss`; current spine score is 94.4. |
| Civic Scarcity | A town survives by making distribution, trust, and repair obligations public. | Common Granary, Last Market Day, Blacksoil Compact | Turns resources into social commitments instead of inventory math. |
| Disaster Commons | A settlement prepares for floods, storms, and invisibility before disaster arrives. | Lowland Bell, Salt Year, Lantern Census | Makes warning, recovery, and observability the main verbs. |
| Living Infrastructure | The map grows with the settlement, and every route or law changes future terrain. | Rootwater, Orchard Law, Hearthline | Strongest place-based fantasy, but likely needs the most UI invention. |

## Mixing rules

1. Use **three core streams or fewer** for a playable prototype. More than that
   turns a design spine into a simulator anthology.
2. Every mix needs one stream that defines **what the player moves or changes**:
   people, goods, roots, heat, laws, or warnings.
3. Every mix needs one stream that defines **how loss becomes legible**:
   packed, shared, revealed, wasted, or remembered.
4. Avoid pairing two streams that solve the same problem unless one is explicitly
   subordinate. For example, Lowland Bell and Lantern Census can pair because one
   reveals flood timing and the other reveals households.
5. Treat high-scoring synthesis as a signal to **choose**, not to add everything.
   A game should preserve the sharpest tradeoff, not average all tradeoffs into
   safety.

## Current recommendation

The current BANISH convergence pass has prototyped **Pilgrim Loss** as the
flagship spine. Keep **Civic Scarcity**, **Disaster Commons**, and **Living
Infrastructure** as separate candidate products or expansions unless they support
the first playable loop: prepare, migrate, settle, lose visibly, carry forward.

The first vertical-slice contract is in [`vertical-slice.md`](vertical-slice.md).
