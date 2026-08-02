# Reading the Runes - Causal Uncertainty

## Status

Candidate.

## Goal

Test whether evidence provenance, competing causal models, and selective
preparation can create a legible archaeological-survival loop before BANISH
commits to a visual globe simulation or a full video-game prototype.

## World-building pressure

Players must prepare a living world for a catastrophe whose cause is uncertain.
General defenses are dependable but shallow; causal theories enable stronger,
narrower defenses and compound failure when their shared premises are wrong.

## Scope

- Define the player promise and repeated evidence-to-preparation loop.
- Generate a hidden causal history before generating its clues.
- Represent evidence provenance, independence, resolution, and epistemic status.
- Compare robust, corroboration-first, early-commitment, AI-assisted, and mixed
  preparation policies.
- Preserve the globe as a load-bearing spatial interface while deferring bespoke
  rendering.
- Produce a loss ledger that connects theory links to equipment and survival.
- Keep disputed and fictional cosmologies visibly distinct from established
  historical and scientific claims.

## Non-goals

- No full climate, orbital, tectonic, or archaeology simulator in this wave.
- No copied commercial-game rules, plots, characters, maps, UI, or assets.
- No claim that fringe or fictional cosmologies describe real Earth history.
- No multiplayer, combat, open-world traversal, or cinematic destruction work.
- No shared simulator primitive in BANISH when RALLY should own it.

## Pulses

| Pulse | Status | Purpose |
|---|---|---|
| [Pulse 01 - Design brief](pulses/pulse-01.md) | Complete | Define the core loop, causal model, first policy comparison, and vertical-slice boundary. |
| Pulse 02 - Causal-history simulator | Planned | Implement generated histories, derived clues, policy choices, and comparison metrics. |
| Pulse 03 - Evidence workspace slice | Planned | Expose link, contradict, predict, and prepare actions through a text-first playable surface. |
| Pulse 04 - World Engine map | Planned | Test whether globe orientation materially changes observation and survival decisions. |

## Promotion gate

Reading the Runes does not enter the active prototype table until a seeded
comparison shows all of the following:

1. No single policy dominates causal accuracy, survival, and regret.
2. Independent corroboration outperforms repeated sourcing as evidence quality.
3. At least one correct inference changes a preparation outcome.
4. Robust preparation retains value when a specific theory is wrong.
5. The loss ledger identifies which accepted or rejected link changed survival.
6. The Vibe Coder policy produces both a valuable non-obvious inference and a
   measurable compound-failure risk.

## Validation

Documentation slice:

```powershell
git diff --check
cargo test --quiet
```

Planned simulator pulse:

```powershell
cargo run --quiet -- --stream runes --seed runes-smoke --compare-policies --runs 24 --epochs 6
cargo run --quiet -- --stream runes --seed runes-holdout --compare-policies --runs 120 --epochs 6
```

