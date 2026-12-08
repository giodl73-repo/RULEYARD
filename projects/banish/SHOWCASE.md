# BANISH Showcase

## Browser door

The [private Rust/WASM design desk](browser/settlement-workbench/BUILD.md)
offers these same two showcase wedges: own-seed First Winter inspection and
comparison, plus native Pilgrim Loss text commands and save/resume. Source,
complete results/Debug, original file bytes and native saves have separate
downloads. Private access and all existing prototype/adoption boundaries remain.


**Who this is for:** someone you would hand the repo to for 15–40 minutes —
a **game / systems designer** who cares whether settlement and loss pressure is
legible, or a **sim / CLI implementer** wiring RALLY + MUDDLE without drowning in
stream flags.

**Posture:** video-game design **lab**. Broad stream catalog exists; showable
wedges are **First Winter** (pressure sim) and **Pilgrim Loss** (MUDDLE play
surface). Not a commercial-game clone, not a general game engine.

| Audience | Open this first | Time |
|---|---|---|
| Systems designer | [Designer brief](docs/show/designer-brief.md) | 15–25 min |
| Sim implementer | [Implementer brief](docs/show/implementer-brief.md) | 20–40 min |
| Either, hands-on | Commands below | ~15 min |

## One-minute pitch

World-building design needs deterministic pressure loops and a playable spine:

```text
SEED → STREAM YEARS/BEATS → METRICS / TRACE → VARIANT COMPARE
                ↘
            PILGRIM LOSS (MUDDLE rooms / host / launchers)
```

## Two doors

### A. Systems designer

**Question:** *Which pressure loops and loss beats create legible design decisions?*

| Step | Look at | Why |
|---|---|---|
| 1 | README SKU + non-goals | Honest lab posture |
| 2 | [Designer brief](docs/show/designer-brief.md) | Design questions |
| 3 | First Winter compare-variants | Survival surface |
| 4 | `docs/vertical-slice.md` | Pilgrim Loss narrative arc |
| 5 | `docs/pilgrim-loss-spine.md` | Loss spine product intent |

**Do not say:** commercial clone, engine readiness, every `--stream` is GA product.

### B. Sim implementer

**Question:** *Where does domain policy live vs RALLY/MUDDLE?*

| Step | Look at | Why |
|---|---|---|
| 1 | [Implementer brief](docs/show/implementer-brief.md) | Layout map |
| 2 | `docs/dev/cli-layout.md` | CLI peel doctrine |
| 3 | `src/commands.rs` + `src/support/` | Command surface vs sim guts |
| 4 | `src/lib.rs` MUDDLE surface/host | Adapter boundary |
| 5 | `cargo test --quiet` | Regression baseline |

## Hands-on

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke --compare-variants --runs 24 --years 5
cargo run --quiet -- --stream playable --seed slice-smoke
cargo run --quiet --bin banish-muddle
```

## Claim boundaries

| Claim | Status |
|---|---|
| Deterministic multi-stream pressure lab on RALLY | Yes |
| Pilgrim Loss MUDDLE surface/host + launchers | Yes |
| Lab SHOWCASE dual-audience path | Yes |
| Shipped commercial game / full engine | **No** |
| Every stream flag is a finished product SKU | **No** — wedges first |

## Related

| Repo | Role |
|---|---|
| [RALLY](https://github.com/giodl73-repo/RALLY) | Seeded sim substrate |
| [MUDDLE](https://github.com/giodl73-repo/MUDDLE) | Room-command UX engine |
| TIGRIS / HUNT / QUEST / AMAZE | Sister design labs |
