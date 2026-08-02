# Pulse 01 - Reading the Runes design brief

## Question

Can imperfect historical inference create better survival decisions than generic
preparation without becoming a quiz, an arbitrary hidden-answer game, or a
catastrophe cutscene?

## Change

- Added `docs/reading-the-runes-worlds-end.md` as the candidate game brief.
- Defined the hidden-history-first causal contract.
- Defined the evidence, cosmology, equipment, investigator, rival, and loss
  systems.
- Limited the first playable to three sites, three histories, three preparation
  classes, and one resolved cascade.
- Defined the first five policy variants and their comparison metrics.

## Evidence reviewed

- `docs/world-builder-rubric.md`
- `docs/original-designs.md`
- `docs/prototypes.md`
- `docs/streams.md`
- TIGRIS `ideas/hopper.md`, HOP-035

The applicable BANISH findings are warning before collapse, information as a
survival resource, disaster as delayed debt, living terrain, campaign continuity,
and legible loss.

## Decision

Open the design as a candidate wave. Do not add an active simulator stream or
promise a full video-game prototype until the causal-history comparison exists.

## Validation

```powershell
git diff --check
cargo test --quiet
```

## Next pulse

Add a deterministic `runes` simulator that creates a causal history first,
derives clues from it, and compares the five preparation policies without any
rendering dependency.

