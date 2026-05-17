# Pulse 07 - Story Colony

## Goal

Activate the character/event colony stream from the evolved rubric by modeling
relationships, stress, scars, memory, memorable incidents, and continuity.

## Work

- Add `--stream story` and `--stream story-colony`.
- Compare `baseline`, `incident-board`, `kinship-council`, `hero-spotlight`,
  and `chronicle-keepers`.
- Track memorable events, harm rate, average bond, average stress, and
  continuity across chapter-scale colony runs.
- Keep the model abstract and original: no commercial events, character names,
  maps, balance tables, or story text.

## Early signal

`chronicle-keepers` is the strongest first Story Colony policy because it
improves all five tracked dimensions together. `hero-spotlight` creates more
memorable incidents, but it also raises harm and stress, which makes it a useful
warning: more drama is not automatically better colony storytelling.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream story --seed story-smoke --compare-policies --runs 24 --chapters 8
```
