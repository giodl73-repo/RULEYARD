# AMAZE and TIGRIS pilot imports

| Project | Original commit | RULEYARD import commit |
| --- | --- | --- |
| [AMAZE](../../../projects/amaze/README.md) | `902219ff226bd5fb29f23d2f21fef26c81814b07` | `616eb26` |
| [TIGRIS](../../../projects/tigris/README.md) | `d32fa651cdd115d81678c3a673e1ceced0a89ab2` | `428de6b` |

The original commits are ancestors of RULEYARD main. The subtree at each import commit matches the original source tree exactly, including existing asset files, licenses, review roles, and validation scripts. Neither imported checkout listed Git LFS files or submodule entries. The native pilots built in a fresh RULEYARD clone using pinned Cargo dependencies and assets available from that checkout. The independent upstream repositories still host their existing release workflows and history.

## Results

- **AMAZE native** passed 94 tests. Silverstream refused an early hatch unlock, accepted a later unlock after the radio was tuned, and ended at the hatch exit. The native browser adapter compiled. Its focused suite passed 64 cases. Forcing `--all-targets` on the workbench also runs native filesystem tests against its sandboxed adapter and produced nine failures. The upstream manifest disables that workbench unit-test target for standard test runs.
- **TIGRIS native** passed 18 tests with default features and 18 without them. The Parliament browser adapter passed eight admission tests. The native host refused an early stake, accepted it after the player drafted an axis, and ended at the score ledger.
- **WebAssembly builds** completed for both browser adapters with Rust 1.95.0 and their locked dependencies. This covered compilation. Browser execution and source-package verification remain release gates.
- **Repeat replay** produced identical native transcripts and saved state for each project. The shared runner checked command order, the exact native responses at the selected rejected and accepted turns, and the final room.

From the RULEYARD root, run `python tools/check_pilot_replays.py --output target/pilot-replays.json`. The check uses the games' unchanged native host implementations and their Cargo lockfiles. It treats a game-rule refusal as an observed in-game outcome even when the shell command completes successfully.

## Integration boundary

The native lockfiles agree on COURT `9af0d6de0aea` and RACKET `65a1ddebd749`. They pin different MUDDLE and RALLY revisions. Preserve both pins until the same play and consumer checks pass against a common revision. The verified common surface is the native MUDDLE transcript and saved state. It provides evidence for a shared report while the games retain their own rules.

The imported GitHub workflows live inside each project, where RULEYARD GitHub Actions will not discover them. Browser release packaging still assumes the game occupies the Git root. Keep using the original repos for these releases until RULEYARD can generate and independently verify project-scoped source packages and preserve AMAZE’s private distribution boundary. The native pilot does not authorize either original repository for retirement.
