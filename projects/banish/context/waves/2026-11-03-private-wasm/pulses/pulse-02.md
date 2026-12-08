# Pulse 02 — portable Rust and original-value compatibility

Status: core complete. Browser/package delivery tracked separately in pulse 03.

The separate portable crate directly references the original BANISH source files;
there is no copied or rewritten simulation, comparison or host policy. Original
native Cargo manifest/lock remain unchanged. Original old-version oracle is
independent of JSON, WASM and adapter code.

Runtime dependency finding: native MUDDLE cf13a86 has no LICENSE at that revision.
Use existing licensed f3ed593 only for the portable build. Removing only its
named RUNE imports/derive attributes/constants/registry additions for comparison
yields the exact original production token stream, including every original
method, field and string literal. Source versions stay unmodified. RUNE pins are
immutable and have an existing MIT notice. No retroactive grant for historical
native references is inferred. Retain the upstream proof and exact notice.

448 full original typed values match the portable core. Validation-only Debug
translation independently checks every projected field and floating-point bit,
not merely adapter-to-adapter agreement. 491 complete native/WASM responses,
three raw stdin refusals, original eight native tests and six original host
tests linked against the licensed core pass. Formatting and adapter all-target
clippy with warnings denied pass. Actual WASM maximum memory is 64 MiB.

Admission rejects unknown/duplicate fields, byte/work bounds, unknown native
identities and unsafe checkpoint counters/string sizes. Runs use u32 transport
fields before bounded usize conversion, so oversized integers do not diverge
between native 64-bit and WASM32. Native errors remain native structured errors;
transport/profile refusals are separate and expose no partial native answer.

An initial mutation test used unescaped checkpoint keys against native percent-
encoded save bytes. It was corrected to assert the actual encoded mutation and
native error/refusal outcome; the earlier no-op fixture is not relied on.

Validation: `python browser/settlement-workbench/build-core.py --bindgen
<absolute-wasm-bindgen-0.2.127-path>`. See BUILD.md and SOURCE-SCOPE.md for bounds,
seed/comparison quirks, original source rights and canonical local-patch handling.
