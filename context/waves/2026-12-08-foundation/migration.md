# RULEYARD workspace migration

Six game projects and four shared components are present in RULEYARD. Each was imported as a subtree with its original commit and source tree preserved. The [migration registry](../../../migration.json) lists exact commits, paths, and build manifests. The imported commits matched all ten upstream default tips when checked on December 8, 2026.

| Component | RULEYARD import | Native tests passed |
| --- | --- | ---: |
| AMAZE | `616eb26` | 94 |
| TIGRIS | `428de6b` | 18 default and 18 portable |
| BANISH | `3fd34b2` | 8 |
| QUEST | `5d43fef` | 13 |
| HUNT | `dc8f8c0` | 7 |
| PARLOR | `23fd27d` | 33 |
| RALLY | `f277d05` | 29 |
| COURT | `80799f5` | 7 |
| MUDDLE | `71c8850` | 91 |
| RACKET | `220a7d6` | 6 |

A fresh RULEYARD checkout passed the locked native suites and built all ten browser cores for `wasm32-unknown-unknown` using Rust 1.95.0. The upstream license files, test fixtures, and build workflows travelled with their respective trees. Shared workspaces retain their own Cargo manifests and lockfiles. Moving source into RULEYARD leaves the original dependency revisions in place.

## Browser release rehearsal

The existing release scripts ran in separate exact-source checkouts. The packaged sites passed 192 loopback browser cases in total. AMAZE, BANISH, HUNT, PARLOR, QUEST, TIGRIS, COURT, MUDDLE, and RACKET rebuilt from their staged source archives outside Git and passed the existing behavior checks. RALLY passed its own clean Pages build and browser checks. It uses a different source-delivery workflow. No Pages deployments, private artifact uploads, or original repository settings changed.

| Component | Browser cases passed |
| --- | ---: |
| AMAZE | 21 |
| BANISH | 22 |
| HUNT | 14 |
| PARLOR | 19 |
| QUEST | 21 |
| TIGRIS | 18 |
| COURT | 16 |
| MUDDLE | 19 |
| RACKET | 21 |
| RALLY | 21 |

## Verify or stage one component

```powershell
python tools/validate_foundation.py
python tools/verify_migration.py trees
python tools/verify_migration.py validate
python tools/verify_migration.py validate --browser
python tools/check_pilot_replays.py --output target/pilot-replays.json
python tools/verify_migration.py stage tigris E:/scratch/ruleyard-tigris-source
```

The staging command takes a new directory and fetches the pinned component commit, its ancestors, and any historical release references declared for that component. It checks that the isolated Git tree matches the committed component inside RULEYARD and disables automatic Windows line-ending conversion so packaging can compare exact source bytes. Run the component's original release commands from this checkout. Packaging sees the original license, Git root and commit. The stage cannot represent a later modified component as the original revision.

Locally, the pinned Playwright browser was installed for the release tests. For package metadata and source replays that needed dependencies for additional targets, a fresh Cargo cache on E: avoided an unpack error in the shared Windows cache. These changes were confined to the release rehearsal environment.

HUNT, COURT, MUDDLE, RACKET, and PARLOR reference historical commits outside the currently imported default histories in their release checks. The registry pins these in the workspace under `refs/tags/migration/`. Push those tags explicitly when a private hosted clone is authorized. A main-branch-only transfer can omit their objects.

The seven open PR heads are also retained locally as `migration/banish/pr-2`, `migration/tigris/pr-2`, and `migration/parlor/pr-4` through `pr-8`. Treat these as snapshots of unmerged source trees. Review discussion and the original pull requests stay in their existing GitHub repositories.

AMAZE, BANISH and QUEST carry private history. Any hosted umbrella repository must retain that access boundary. Public Pages and source links for HUNT, PARLOR, TIGRIS, RALLY, COURT, MUDDLE and RACKET remain on their original repositories. PARLOR retains an independent release route. BANISH, TIGRIS and PARLOR still had open pull requests on the review date. Source intake and local validation are complete. Hosted cutover, disposition of open changes, and archival of originals are separate decisions.
