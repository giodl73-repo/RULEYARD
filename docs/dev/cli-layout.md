# banish CLI layout (ROUTE-aligned)

Thin `main` + domain modules:

| Layer | Owns |
|-------|------|
| `main.rs` | argv dispatch only |
| `commands.rs` | command entrypoints |
| `types.rs` / `constants.rs` | shared data |
| `support/{sim,report,print,io,misc}.rs` | helpers by role |

New logic goes in `commands` or `support/*`, not fat `main` arms.
