# Reading the Runes: World's End

## Status

Candidate design. This document defines simulator hypotheses and a first
vertical-slice target. It does not promote the design to an active prototype.

## Player promise

Lead a rival institute searching ancient monuments for evidence of the disaster
that ended an earlier world. Decide which fragments belong together, commit
people and equipment to the resulting theory, and discover whether the past was
understood when the world begins to fail again.

The game is not about choosing an answer in a quiz. It is about making costly
preparations from incomplete, uneven, and sometimes misleading evidence.

## Form

- **Genre:** single-player archaeological investigation and planetary-survival
  strategy, structured as replayable campaigns.
- **Perspective:** a navigable three-dimensional globe for strategy; close
  third-person or compact site scenes for expeditions; an evidence workspace
  for interpretation.
- **Initial target:** PC, mouse and keyboard, with controller support deferred.
- **Campaign length:** six to ten hours after the core loop is proven.
- **First playable:** one 20-30 minute text-and-map slice with no bespoke art.
- **Future modes:** two-player cooperative institutes and competitive expedition
  races are candidates, not first-slice requirements.

## The design pressure

**Can causal inference improve survival without becoming either a trivia test or
an elaborate disguise for random events?**

BANISH already models warning, visibility, environmental debt, living terrain,
campaign memory, and legible loss. Reading the Runes adds causal uncertainty:
the player sees consequences and traces before knowing which process produced
them.

## The central rule

The campaign generates a hidden causal history first. That history produces the
world's traces, monument records, contradictions, and impending catastrophe.
The game never chooses an answer after seeing the player's theory.

This direction matters. If a campaign first deals miscellaneous clues and then
randomly selects a catastrophe, inference is theater. If one causal history
produces both the clues and the future event, a player can be wrong for reasons
that are recoverable and explainable.

## Core loop

1. **Observe the world.** Inspect planetary state, ancient sites, current
   anomalies, rival activity, and communities at risk.
2. **Secure access.** Negotiate excavation windows, fund local stewardship,
   trade information, expose a rival's weak claim, or accept the legitimacy
   cost of an illicit raid.
3. **Recover traces.** Survey architecture, date deposits, translate records,
   sample materials, and reproduce alignments.
4. **Connect evidence.** Build a causal graph from observations, provenance,
   contradictions, and inferred links.
5. **Test a prediction.** Ask what else must be true if a theory is right:
   timing, direction, affected latitude, material signature, or cascade order.
6. **Prepare selectively.** Place settlements, evacuate people, preserve
   knowledge, and build dependable or theory-specific equipment.
7. **Watch the world answer.** The hidden causal history advances. Some
   preparations hold, others fail, and the loss ledger explains why.
8. **Carry history forward.** Survivors, instruments, corrected theories, and
   disputed accounts become the starting evidence of the next campaign.

The short loop is observe -> connect -> test. The strategic loop is infer ->
prepare -> resolve. The campaign loop is lose visibly -> remember -> revise.

## The World Engine

The globe is the primary interface and the simulation's shared state. It is not
an animated menu.

It tracks:

- axial orientation and latitude;
- daylight and solar exposure;
- ice mass and glacial impoundments;
- ocean level and flood routes;
- atmospheric opacity and thermal stress;
- tectonic and volcanic stress;
- orbital proximity and debris corridors;
- settlements, expeditions, monuments, observatories, and refuges;
- known, inferred, and unknown relationships between those systems.

Ordinary rotation changes observation windows and exposure. Rare scenario rules
can change axial orientation, orbital proximity, or crustal registration. The
player can rewind reconstructed ancient states but cannot rewind the live world.

## Sites and access

The Great Pyramid is the first campaign's high-value site because it can expose
several kinds of evidence without dictating one interpretation: architecture,
orientation, chronology, later alteration, observation geometry, and cultural
transmission. Other sites complete or contradict its record.

Control means **access**, not ownership. A site has custodians, local workers,
preservation needs, political authorities, rival permits, and public legitimacy.
Players can gain privileged observation time, reserve an instrument slot, fund
conservation, or publish first. Theft and illicit entry may produce fast evidence
while damaging provenance, trust, and later access.

The intended adventure tone comes from movement, time pressure, dangerous access,
rivals, and consequential discoveries. It does not require treating monuments or
living cultures as unowned treasure containers.

## Evidence model

Every evidence object carries five fields:

| Field | Question |
|---|---|
| Observation | What was actually measured, found, or recorded? |
| Provenance | Where did it come from, and was custody preserved? |
| Resolution | How precisely does it constrain time, place, direction, or process? |
| Independence | Does it corroborate another source or merely repeat it? |
| Epistemic status | Is the claim established, disputed, speculative, fictionalized, or unknown? |

The player draws typed links between evidence:

- **supports** -- the observation raises a theory's plausibility;
- **contradicts** -- the observation makes a required prediction fail;
- **depends on** -- two claims share a dating method, translation, or source;
- **resembles** -- a pattern exists but no causal link has been shown;
- **predicts** -- the theory commits to another observable consequence.

Resemblance is intentionally useful but weak. Many extraordinary chains begin
with a resemblance that deserves a test, not immediate belief or dismissal.

## Competing cosmologies

Each campaign selects or generates one causal model and then derives evidence
from it. Initial model families are:

| Family | Primary processes | Representative preparations |
|---|---|---|
| Historical Earth | Regional flood, earthquake, eruption, drought, social collapse | evacuation, robust construction, distributed stores |
| Fire and Ice | impact or airburst coupled to fire, ice loss, and flooding | shelters, firebreaks, protected food, upland routes |
| Solar Crisis | radiation, grid loss, atmospheric chemistry, fire weather | shielding, hardened systems, low-tech redundancy |
| Earth in Motion | fictionalized rotational or ECDO-like displacement | mobile settlements, latitude-independent stores, rapid climate adaptation |
| Worlds in Collision | fictionalized close approach, tides, debris, and plasma discharge | field protection, orbital observation, coastal withdrawal |
| Ancient Machine | fictional lost technology interacting with monuments | deciphered controls, redundant conventional defenses |

The model families are not presented as equally supported accounts of real Earth
history. Historical, scientific, disputed, fringe, and fictional elements retain
their labels in the archive and codex. A speculative scenario may make an unusual
model true within that campaign without turning fiction into a documentary claim.

## Catastrophe cascades

A catastrophe is a causal chain, not a single damage event. Example chains:

- orbital debris -> airburst -> regional fires -> soot -> cooling -> crop loss;
- warming -> ice-dam failure -> flood pulse -> sediment burial -> migration;
- earthquake -> lake-dam failure -> flood -> port destruction -> famine;
- eruption -> ash -> cooling -> harvest failure -> political fracture;
- close approach -> tidal stress -> quake -> volcanic activity -> debris fall;
- axial displacement -> latitude change -> ice imbalance -> ocean migration.

Each link can be anticipated, interrupted, endured, or misunderstood. Generic
preparations cover several chains weakly. A correct causal theory allows narrow,
high-leverage preparation but becomes brittle when built on a false link.

## Equipment

Equipment belongs to three reliability classes:

1. **Robust:** boats, shelters, seed stores, firebreaks, redundant radios, seismic
   foundations. These remain useful across several models.
2. **Conditional:** radiation shielding, high-altitude refuges, ash filtration,
   ice-route evacuation, orbital tracking. These are strong when the predicted
   process occurs.
3. **Speculative:** zero-point generators, field shields, antigravity craft, and
   monument interfaces. These require an unusually strong evidence chain and
   can fail as a connected system if a shared premise is wrong.

The design should never make cautious engineering foolish. Speculative equipment
buys exceptional reach at exceptional epistemic risk.

## Investigator backgrounds

Backgrounds change how evidence is acquired and tested; they are not fixed
answers to the mystery.

- **Archaeologist:** preserves provenance and extracts more chronology from a
  site, but moves slowly through permit and conservation work.
- **Engineer:** gains more value from robust equipment and can diagnose why a
  defense failed.
- **Astronomer:** reconstructs sky states and observes future celestial windows.
- **Revisionist:** can reopen a dismissed theory and gains value from genuine
  contradictions, but pays a legitimacy cost for weak claims.
- **Collector:** acquires artifacts and access quickly, while provenance and
  public trust remain persistent risks.
- **Vibe Coder:** uses an AI Pattern Engine to propose cross-domain links and
  counterfactual tests.

### The Vibe Coder

The Pattern Engine can search the player's archive, propose overlooked links,
simulate alignments, and ask what evidence would distinguish two theories. It
cannot silently create observations.

Its risky action, **Connect the Dots**, proposes one high-value relationship and
one plausible false relationship without identifying which is which. The player
must spend field time or instrument access to corroborate either link. Accepting
an untested link builds confidence faster but creates shared-premise brittleness:
all equipment depending on that link can fail together.

This makes AI neither a joke nor an oracle. It is excellent at search and
hypothesis generation and unreliable as a substitute for provenance and testing.

## Rivals

Rivals need different incentives so conflict is not only a race timer:

- a public institute values reproducible evidence and may lock weak finds behind
  a long verification window;
- a private collector secures access and artifacts quickly but damages trust;
- a state bureau controls observatories and evacuation infrastructure;
- a media theorist converts attention into funding and can make a weak theory
  politically difficult to abandon;
- a preservation coalition can close endangered sites to everyone, including
  the player.

Rivals publish, conceal, bargain, raid, conserve, and prepare. Their mistakes can
harm communities, but the player cannot simply seize every site to prevent that.

## Progress and victory

The campaign does not require preventing the terminal event. Success has four
records:

- lives and communities preserved;
- knowledge preserved with its provenance;
- causal accuracy at each decision point;
- continuity carried into the next age.

A player can identify the cause and still fail to move people. They can save a
population for the wrong reason. They can lose a city while preserving the
evidence that saves the next one. The ending names those differences.

## Failure texture

The loss ledger reports:

- what the player observed;
- which links they asserted;
- which predictions passed or failed;
- which equipment depended on each assertion;
- what survived, moved, burned, flooded, or was forgotten;
- which competing account became the accepted history.

The player should be able to point to the moment a defensible theory became an
overconfident one. A low score without this explanation is a failed design.

## First simulator hypothesis

Compare five preparation policies against the same generated causal histories:

| Policy | Behavior under uncertainty |
|---|---|
| `generic-fortification` | Invests evenly in robust defenses; performs consistently but cannot exploit strong clues. |
| `corroboration-first` | Requires independent evidence before committing; slow but accurate. |
| `theory-rush` | Commits early to the leading model; high upside and high regret. |
| `vibe-chain` | Accepts AI-proposed cross-domain links before full testing; finds rare truths and compound failures. |
| `mixed-readiness` | Keeps a robust survival floor, then spends the remainder on the best-supported model. |

Metrics:

- lives preserved and continuity preserved;
- causal-match rate;
- independent-corroboration rate;
- false-link acceptance rate;
- preparedness regret: resources committed to mechanisms that did not occur;
- theory revision count and last safe revision moment;
- robust versus conditional equipment value;
- failure-legibility score;
- clue diversity and source-dependency concentration.

The first desired design result is not one dominant policy. `mixed-readiness`
should offer the best survival floor, `corroboration-first` should lead causal
accuracy, `theory-rush` should win some high-information histories, and
`vibe-chain` should have both the most surprising correct inference and the most
severe shared-premise failure. If one policy dominates every metric, the clue or
equipment economy is too forgiving.

## First playable slice

The first slice contains:

- one rotatable globe with three risk regions;
- the Great Pyramid plus two corroborating sites;
- twelve evidence objects with provenance and dependency;
- three hidden causal histories generated before clues;
- three expedition actions: survey, negotiate access, and sample;
- three interpretation actions: link, contradict, and predict;
- three preparation packages: robust, conditional, and speculative;
- one Vibe Coder Pattern Engine action;
- one catastrophe cascade and one loss ledger.

The slice ends immediately after resolution. It does not need combat, traversal,
voice acting, a full settlement builder, or a cinematic destruction pipeline to
test the core claim.

## Acceptance questions

1. Can a player explain why they preferred one theory before resolution?
2. Can at least one clue change both a theory and a preparation decision?
3. Does independent corroboration behave differently from repeated sourcing?
4. Can robust preparation save lives when the theory is wrong without erasing
   the value of correct inference?
5. Can the Vibe Coder discover a useful connection without becoming an automatic
   best choice?
6. Does the loss ledger identify the consequential false or missing link?
7. Is manipulating the globe necessary to understand exposure and consequence?

## Non-goals

- No claim that ECDO, planetary close approaches, plasma cosmology, ancient
  zero-point machinery, or micronova scenarios are established accounts of real
  history.
- No documentary recreation of a living culture's sacred property.
- No copied archaeology-adventure characters, plots, puzzles, UI, art, maps, or
  combat systems.
- No open world, complete planetary climate model, or general game engine in the
  first prototype.
- No multiplayer before the single-player evidence-to-preparation loop works.
- No catastrophe spectacle as a substitute for an explainable causal result.

## Research record

**Question:** Which existing BANISH findings can support a game about uncertain
catastrophe causes?

**Repo-local evidence reviewed:** the world-builder rubric; original-design
seeds; prototype findings for Lowland Bell, Lantern Census, Salt Year, Rootwater,
and Pilgrim Engine; the Storm Cycle and Story Colony streams; the Legible Loss
thesis; and the TIGRIS HOP-035 concept that supplied the physical-world and
competing-cosmology premise.

**Simulator implication:** combine visibility-before-collapse, warning lead,
environmental cascade, and remembered loss, then add evidence provenance and
causal-link dependence as new variables. Do not begin with graphics or a full
world simulation.

**Decision:** open a separate candidate wave and test causal inference with a
small deterministic simulator before promoting Reading the Runes into BANISH's
active prototype table.

