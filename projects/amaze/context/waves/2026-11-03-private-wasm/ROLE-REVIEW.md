# Concrete role findings

These are implementation review lenses, not human sign-off or room approval.

| Lens | Finding | Disposition |
|---|---|---|
| Simulation evidence | Most policy lives inside CLI commands; copying a simplified timing/simulation algorithm would drift. | Include the original command/parser/rule modules and replace only IO/output boundaries. Independent original CLI reports/proposals constrain behavior. |
| Safety governance | Structural score and lifecycle text can be mistaken for approval of a real room. | Preserve native findings and label all results as supplied-packet/simulation evidence. Source readiness gates and real safety/build/ops review remain authoritative. Actual artifact browser cases verify the boundary. |
| Reset/operations | Native `record` writes PLAYTEST.md and reports that it changed. | Writes affect only the request's in-memory packet; return separate proposed files. Browser tests verify the proposal bytes, unchanged editor/source packet and visible boundary. |
| Template contract | The existing template's Device bench tests table uses `Result`, while native lint requires `Status`. Native corpus lint excludes TEMPLATE. | The new synthetic example uses `Status`; the existing template and room corpus are untouched. This is a recorded native template follow-up, not a silent global contract change. |
| Evidence/editorial | Windows portfolio paths differ from WASM paths even when native policy values match. | Retain exact raw native controls; restrict cross-platform reference changes to known pathname cells/prefixes. No numeric, arbitrary text or proposed-file normalization. |
| Source custody | A new browser manifest must not consume canonical TRACKER-generated local Cargo patches. | Reject local patch configuration in the recipe; use Git dependencies and isolated/source-ZIP builds, preserving owner configuration. |
| Provenance/licensing | Native GUI and adapter references have different dependencies and license history from this harness task. | Portable closure contains MDPATH/RALLY plus serialization/WASM tooling; exact candidate notices/source and both platform replays pass. Existing split grants and native reference manifests remain untouched. Native macroquad advisory is open and excluded from the portable closure. |

Native lint/clippy still reports two pre-existing style warnings in included
simulation/timing source (`unusual_byte_groupings`, `cast_abs_to_unsigned`). No
lint suppression or unrelated policy edit is introduced. Native tests, exact
original report controls and full compiled-WASM outcomes are the behavior gates.
