# BANISH Prototypes

BANISH has moved from stream discovery into concrete prototype tracks.

## Active prototypes

| Prototype | CLI | Core question | Current signal |
|---|---|---|---|
| Pilgrim Engine | `--stream pilgrim` | What should a moving settlement pack, anchor, salvage, or abandon across migrations? | `balanced-pilgrim` improves identity, cargo, strain, abandonment, and permanence together. |
| The Last Market Day | `--stream market` | How should periodic distribution prevent hidden shortages, rumors, hoarding, and trust collapse? | `market-commons` improves service, shortage visibility, rumors, hoarding, and trust together. |
| The Common Granary | `--stream granary` | Can shared food storage stay legitimate when hamlets can contribute, withdraw, or free-ride? | `common-covenant` is strongest overall, while `open-ledger` is the low-waste alternative. |
| Lantern Census | `--stream lantern` | Can the settlement see invisible households before service failure becomes collapse? | `night-watch` improves visibility, service, uptime, census accuracy, and trust together. |
| Orchard Law | `--stream orchard` | Can laws become remembered places by attaching legitimacy to living food sources? | `living-law` improves memory, legitimacy, maturity, and food yield, but keeps blight as a cost. |
| Blacksoil Compact | `--stream blacksoil` | Can mining prosperity survive when citizens must vote labor into soil repair? | `blacksoil-compact` removes soil and food debt, but trades away peak ore surplus. |
| Salt Year | `--stream salt` | Can coastal storms be both fertility and field debt? | `salt-year` prevents ruin and builds recovery memory, but gives up peak storm harvest. |
| Lowland Bell | `--stream lowland` | Can flood warnings save what walls cannot? | `lowland-bell` eliminates stranding and saves goods, while flood cleanup remains visible. |
| Hearthline | `--stream hearthline` | Can connected warmth prevent winter collapse before starvation? | `hearthline` connects homes, preserves fuel, and eliminates cold breaks; isolated stoves regress. |
| Rootwater | `--stream rootwater` | Can living terrain serve water, farms, roads, and housing without collapsing? | `rootwater` balances all living-infrastructure metrics; single-purpose roots collapse other systems. |

## Commands

```powershell
cargo run --quiet -- --stream pilgrim --seed pilgrim-smoke --compare-policies --runs 24 --migrations 6
cargo run --quiet -- --stream market --seed market-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream granary --seed granary-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream lantern --seed lantern-smoke --compare-policies --runs 24 --nights 12
cargo run --quiet -- --stream orchard --seed orchard-smoke --compare-policies --runs 24 --years 10
cargo run --quiet -- --stream blacksoil --seed blacksoil-smoke --compare-policies --runs 24 --years 12
cargo run --quiet -- --stream salt --seed salt-smoke --compare-policies --runs 24 --years 9
cargo run --quiet -- --stream lowland --seed lowland-smoke --compare-policies --runs 24 --years 8
cargo run --quiet -- --stream hearthline --seed hearthline-smoke --compare-policies --runs 24 --winters 7
cargo run --quiet -- --stream rootwater --seed rootwater-smoke --compare-policies --runs 24 --seasons 10
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```

## Legible Loss thesis

The current prototype thesis is **legible loss**: a crisis is useful when the
player can understand what survived, what failed, and what meaning carried
forward.

| Dimension | Prototype source | Meaning |
|---|---|---|
| Packed | Pilgrim Engine + Lowland Bell | What can move forward without losing identity. |
| Shared | Common Granary + Blacksoil Compact + Salt Year + Hearthline + Rootwater | What the community can trust enough to pool, repair, reseed, warm, or tend. |
| Revealed | Last Market Day + Lantern Census + Lowland Bell | What shortages or flood warnings become visible before collapse. |
| Wasted | Common Granary + Market + Orchard Law + Blacksoil Compact + Salt Year + Lowland Bell + Hearthline + Rootwater | What abundance, hoarding, living-place failure, industry, storms, floods, cold, or overgrowth destroy. |
| Remembered | Pilgrim + Granary + Market + Lantern + Orchard Law + Blacksoil Compact + Salt Year + Lowland Bell + Hearthline + Rootwater | What remains as community or campaign memory. |

Current smoke signal:

| Metric | Value |
|---|---:|
| Packed | 99.0 |
| Shared | 109.2 |
| Revealed | 87.7 |
| Wasted | 6.9 |
| Remembered | 102.4 |
| Legibility score | 98.3 |

Interpretation: BANISH now has a strong material/social/visibility prototype
base. Blacksoil Compact, Salt Year, Lowland Bell, Hearthline, and Rootwater show
the next pressure clearly: prosperity, recovery, warning, warmth, and terrain
growth are strongest when they become visible civic connections instead of
invisible upkeep taxes.

## Pilgrim Engine interpretation

Pilgrim Engine should not be a normal town that occasionally changes maps. The
prototype signal says its identity needs three linked forms:

- **Packed identity:** mobile structures and supplies that preserve continuity.
- **Anchored identity:** permanent places that make prior settlements matter.
- **Salvaged identity:** recoverable loss that keeps abandonment strategic
  instead of purely punitive.

The first strong policy is `balanced-pilgrim`, which keeps all three forms in
tension without letting migration strain dominate the loop.

## Last Market Day interpretation

The Last Market Day should not be a generic stockpile optimizer. The prototype
signal says the market loop needs three coupled pressures:

- **Cadence:** how often households can actually access distribution.
- **Visibility:** whether shortages are seen before they become private crisis.
- **Legitimacy:** whether trust survives rumors and hoarding.

The first strong policy is `market-commons`, which combines cadence,
transparency, ration fairness, and rumor control. `weekly-stalls` and
`ration-tokens` help distribution, but they do not rebuild trust enough on their
own.

## Common Granary interpretation

The Common Granary should not be a simple shared stockpile. The prototype signal
says the food store is also a legitimacy machine:

- **Contribution:** whether hamlets put enough into the shared system.
- **Withdrawal pressure:** whether demand turns shared storage into a panic
  drain.
- **Audit legitimacy:** whether hamlets trust the store enough not to free-ride.

`common-covenant` creates the strongest political and food-security result, but
its large reserve produces spoilage. `open-ledger` is nearly as strong and avoids
that waste, making it the safer first playable rule if the design wants sharper
tradeoffs instead of abundance.

## Lantern Census interpretation

Lantern Census should not be a UI overlay. The prototype signal says visibility
itself is a survival resource:

- **Lantern uptime:** whether households remain visible long enough to be served.
- **Census accuracy:** whether planners know who exists before allocating help.
- **Service trust:** whether visibility feels protective rather than punitive.

`night-watch` is the first strong policy because it improves all five tracked
dimensions. `oil-ration` keeps lights on but does not build enough trust, while
`census-walkers` and `signal-windows` solve much of the visibility problem with
less complete civic confidence.

## Orchard Law interpretation

Orchard Law should not be a tech tree with decorations. The prototype signal
says law is stronger when it is spatial, productive, and costly to repeal:

- **Maturity:** whether a public place grows into a stabilizing institution.
- **Legitimacy:** whether law feels inherited and maintained rather than imposed.
- **Blight:** whether long-lived civic food sources can also fail visibly.

`living-law` is the first strong policy because it turns law into memory while
also keeping ecological failure visible. That makes it a better BANISH fit than
a pure bonus system: the place remembers, feeds, legitimizes, and can still rot.

## Blacksoil Compact interpretation

Blacksoil Compact should not be a mining bonus with pollution flavor. The
prototype signal says prosperity must create a visible repair obligation:

- **Ore surplus:** whether industry creates short-term civic capacity.
- **Soil toxicity:** whether extraction becomes delayed food loss.
- **Compact trust:** whether citizens believe remediation votes are real.

`blacksoil-compact` is the first strong policy because it eliminates crisis
runs, food debt, and toxicity while raising trust and farm yield. Its weakness is
also the point: it gives up peak ore surplus, making prosperity a negotiated
future cost instead of a one-way upgrade.

## Salt Year interpretation

Salt Year should not be a random storm event. The prototype signal says a
disaster is interesting when it is both resource and debt:

- **Storm yield:** whether coastal shocks create short-term abundance.
- **Salt exposure:** whether that abundance becomes delayed field ruin.
- **Recovery memory:** whether the settlement learns how to rotate, drain, and
  reseed after storms.

`salt-year` is the first strong policy because it eliminates ruined field runs
and salt exposure while improving fertility, drainage, seed reserve, and recovery
memory. It does not maximize storm yield, which is exactly the BANISH tradeoff:
disaster abundance becomes playable only when recovery has a cost.

## Lowland Bell interpretation

Lowland Bell should not be a wall-building problem. The prototype signal says a
floodplain survives by making loss mobile and early:

- **Warning lead:** whether bells create enough time to act.
- **Evacuation capacity:** whether districts can move people, livestock, and
  goods before water rises.
- **Partial recovery:** whether flooded districts become salvageable instead of
  erased.

`lowland-bell` is the first strong policy because it improves all tracked
dimensions and keeps flood cleanup visible. `high-walls` regresses because it
reduces warning practice and mobility, proving the core premise: the point is
not to deny water, but to make recovery legible before the water arrives.

## Hearthline interpretation

Hearthline should not be a heat-radius upgrade. The prototype signal says winter
survival is a connected civic network:

- **Connection rate:** whether homes can reach workshops and food stores through
  warm public rooms.
- **Fuel buffer:** whether shared heat preserves fuel instead of duplicating
  private stoves.
- **Travel exposure:** whether cold breaks stability before starvation becomes
  the main pressure.

`hearthline` is the first strong policy because it improves all tracked
dimensions and eliminates cold-break runs. `isolated-stoves` regresses because
private warmth does not make the town traversable. That makes warmth a spatial
commitment, not a household stat.

## Rootwater interpretation

Rootwater should not be a static infrastructure menu. The prototype signal says
the map is alive, and every root assignment changes future terrain:

- **Water flow:** whether drought can be carried through the living city.
- **Route capacity:** whether root roads keep pace with farms and housing.
- **Terrain health:** whether infrastructure growth repairs the map instead of
  exhausting it.

`rootwater` is the first strong policy because it improves all tracked
dimensions and drops drought-break rate from total collapse to recoverable
pressure. `deep-wells` and `terrace-roots` prove the danger of single-purpose
growth: maximizing one root role can starve roads, homes, and terrain health.
