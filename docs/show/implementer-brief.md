# BANISH — sim implementer brief

**Timebox:** 20–40 minutes

## Layout (current main)

| Path | Owns |
|---|---|
| `src/main.rs` | Binary entry / thin-ish dispatch |
| `src/commands.rs` | CLI command surface (large) |
| `src/lib.rs` | Library + MUDDLE surface/host exports |
| `src/support/{sim,report,print,misc,io}.rs` | Sim + reporting guts |
| `src/types.rs` / `constants.rs` | Domain types |
| `src/bin/banish-muddle*.rs` | MUDDLE launchers |
| `docs/dev/cli-layout.md` | Peel doctrine |

## Boundaries

- **RALLY:** seeds, metrics, traces, validation, comparison — do not fork schemas.
- **MUDDLE:** room UX engine; BANISH owns Pilgrim Loss surface/host policy.
- **BANISH:** settlement/stream domain policy stays here.

## Smoke

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke
cargo run --quiet --bin banish-muddle
```

## Peel taste

Prefer extracting from `commands.rs` / `support/sim.rs` by **stream or tier**,
not new encyclopedia arms in `main`. New P2 launcher flags should not bury First
Winter + Pilgrim Loss in `--help` noise without SHOWCASE pointers.
