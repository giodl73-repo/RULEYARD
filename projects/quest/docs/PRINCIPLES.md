# QUEST Principles

## QUEST-P-01: Treasures are the story

**Statement:** Every adventure is anchored by artifacts whose history, curse,
provenance, or consequence carries narrative weight.

**Rationale:** Treasure is not decoration or payout in QUEST; it is the
object-level evidence that makes player choice matter.

**Decision rule:** If an adventure or campaign spine offers objects only as
generic rewards, hold the design until the treasure carries story pressure,
provenance, consequence, or a meaningful choice.

**Consequence:** Loot tables may exist, but signature treasure must explain why
this story could not be the same without that object.

**Evidence:** `README.md`, `CLAUDE.md`, `.roles/ROLE.md`, and
`docs/specs/reviews/SUMMARY.md`.

**Status:** ACTIVE

## QUEST-P-02: The workshop learns forward-only

**Statement:** Rubrics, player-style catalogs, and skills improve through
observed play, but the improvement applies to future sessions.

**Rationale:** Historical scorecards must remain the record of the standard
that was locked when the session was prepared.

**Decision rule:** Apply rubric amendments only after threshold evidence and
ratification, then lock the new version for future PREP rather than rescoring
prior sessions.

**Consequence:** Learning is visible as version history instead of retroactive
cleanup.

**Evidence:** `README.md`, `docs/vtrace/REQUIREMENTS.md` REQ-QST-006 and
REQ-QST-007, and `.roles/ROLE.md`.

**Status:** ACTIVE

## QUEST-P-03: Mechanics are deterministic, narrative remains authored

**Statement:** The Rust engine owns dice, state, checkpoints, event logs, and
validation; the LLM owns table narration and dramatic presentation.

**Rationale:** Mechanical truth must be auditable before it is narrated as fact.

**Decision rule:** If a table event changes dice, HP, route state, checkpoint
state, or campaign/session facts, require engine-backed evidence or mark the
event invalid for mechanical truth.

**Consequence:** Narrative freedom cannot silently corrupt replay, recovery, or
verification.

**Evidence:** `README.md`, `docs/vtrace/REQUIREMENTS.md` REQ-QST-003 and
REQ-QST-004, and `docs/vtrace/ARCHITECTURE.md`.

**Status:** ACTIVE

## QUEST-P-04: Campaign continuity outranks convenience

**Statement:** Played facts become campaign-permanent.

**Rationale:** The workshop's evidence is the played campaign, including awkward
dice outcomes and closed threads.

**Decision rule:** If new narration, module text, or planning contradicts a
campaign-permanent fact, update the new artifact rather than rewriting or
ignoring the played record.

**Consequence:** Future narration, modules, and handoffs adapt to facts on
record rather than silently restoring intended branches.

**Evidence:** `CLAUDE.md`, `README.md`, and campaign retrospective files under
`docs/campaign/`.

**Status:** ACTIVE

## QUEST-P-05: Product-owned surfaces are not shared APIs

**Statement:** QUEST can expose fixtures or commands to shared clients, but its
Dragonlance workshop state, rubrics, modules, and campaign records are not a
general Rust library or portable adventure schema by default.

**Rationale:** Shared-client integration should not freeze product-specific
internals or export setting, rubric, and campaign assumptions as a reusable
contract.

**Decision rule:** Treat MUDDLE and similar integrations as QUEST-owned fixture
surfaces unless a named adopter pins a versioned contract, neutral fixtures, and
consumer compatibility tests.

**Consequence:** QUEST can integrate without promising that its internals are a
stable public schema.

**Evidence:** `README.md`, `docs/vtrace/REQUIREMENTS.md` REQ-QST-008, and
`docs/vtrace/INTERFACES.md`.

**Status:** ACTIVE
