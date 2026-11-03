# Private source, behavior and licensing scope

The workbench reuses exact BANISH source files for First Winter and the Pilgrim
Loss host. Original native commands, algorithms, policies, data, Cargo manifest
and lock remain unchanged. The portable crate is a separate locked workspace;
its relative source references stay inside this child repository. Canonical
generated local Cargo patches are excluded from delivery and are not required.

The independent old-version oracle uses the native lock's original MUDDLE
cf13a86. That historical revision has no repository LICENSE notice. No retroactive
license grant or native-binary redistribution permission is inferred. The
distributed WASM instead uses the existing licensed MUDDLE f3ed593 revision,
whose complete retained production token stream equals the old version after
removing only named RUNE metadata additions for comparison. Neither upstream
version is modified. Its existing split license and pinned RUNE MIT notice are
retained. Full old-native typed values and field/float-bit projections must also
match: source comparison is not a substitute for behavior qualification.

BANISH's original LICENSE retains separate software/content grants and prior
distributed grants. The adapter's MIT software declaration does not reclassify
embedded story/content, original design material, fixtures or third-party data.
The complete source ZIP is a mixed-scope repository provenance archive, not a
uniform software-license grant. Upstream dependencies keep their own notices.
Historical native-only dependencies without notices are references for retained
baseline/source verification, not distributed runtime components or newly
licensed native binaries. Full release notices distinguish these scopes.

These models are exploratory design evidence and this play surface is a text
prototype. Every report retains prototype-evidence-not-release-ready. Native
metrics, findings, comparison labels and all old behaviors stay visible,
including distinct single/batch seeds, variant/profile-specific random streams,
ties labelled regressed, zero-year results and repeatable hearth increments.
No commercial-game fidelity, empirical balance, player validation, production
readiness, adopted gamepack or stable shared API is claimed.

MUDDLE owns sessions, replay/save decoding and client snapshots. BANISH owns host
state and choices. The browser renders native text/cards/commands and retains
all original visual-node/control metadata. Sprite assets are not invented or
fetched from unrelated locations; native graphical clients remain separate.
Other lab streams, gamepack validation/adoption, filesystem command workflows,
renderer/window clients and production launcher gates remain native workflows.
Review those boundaries only with explicit product/custody/renderer contracts
and consumer compatibility evidence. No shared policy is moved upstream.

Save imports are untrusted prototype inputs. Native decode/resume acceptance does
not authenticate history or checkpoint consistency. Source file bytes remain
independently downloadable; native re-encoding can differ from original CRLF,
BOM or malformed input. Invalid UTF-8 is refused before conversion. The bounded
browser profile admits at most 128 commands total, 256 UTF-8 bytes per command,
64 KiB saves, +/-1000000 checkpoint counters and 128-byte selected choices. These
are transport/execution bounds, not historical or game-state validity rules.

Private delivery uses authenticated Actions downloads and loopback serving;
there is no public Pages publication. Review the access exception on public-
subset, visibility, fixture/dependency, save contract or delivery changes. Source
and artifact access remain private. Expired artifacts require rebuilding and
requalification. See BUILD.md for exact reproducibility and qualification steps.


Native graphics advisory boundary: GitHub reports existing high-severity
GHSA-gg76-hg3v-5q6c / RUSTSEC-2025-0035 for macroquad <=0.4.14 in the original
native Cargo.lock. No patched version was listed by that alert at this check.
The portable target closure excludes macroquad, miniquad, muddle-macroquad and
muddle-window, and the build verifies that exclusion. The original native
graphical advisory remains open; this delivery does not clear it or certify
native launcher security. See upstream/native-graphics-advisory.json in the
complete source archive for the dated source and exact dependency scope.
