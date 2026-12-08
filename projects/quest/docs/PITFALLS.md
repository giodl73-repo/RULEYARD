# QUEST Pitfalls

## QUEST-PF-01: Treasure becomes loot instead of narrative decision

**Pattern:** A campaign passes structural review while leaving objects as
generic rewards.

**Domain:** Adventure design, campaign spines, treasure forging, module review,
and public methodology claims.

**Why it is hard to catch:** The module can still run at the table and the
reward can still be mechanically useful.

**Structural solution:** Require each signature treasure to carry story
pressure, provenance, consequence, or a meaningful choice before promotion.

**Status:** MITIGATED

**Evidence:** `README.md`, `CLAUDE.md`, `.roles/ROLE.md`, and
`docs/specs/reviews/SUMMARY.md`.

## QUEST-PF-02: Rubric amendments become retroactive rescoring

**Pattern:** Forward learning drifts into rewriting old evidence with new
standards.

**Domain:** Playtest gates, rubric governance, innovation clustering, player
style promotion, and research claims.

**Why it is hard to catch:** Retroactive cleanup can make the research record
look cleaner and more consistent.

**Structural solution:** Lock rubric version at PREP, apply it at GATE, and
allow amendments only for future sessions after threshold evidence and
ratification.

**Status:** MITIGATED

**Evidence:** `README.md`, `docs/vtrace/REQUIREMENTS.md` REQ-QST-006 and
REQ-QST-007, and `.roles/ROLE.md`.

## QUEST-PF-03: Narrative invents over campaign-permanent facts

**Pattern:** An authored scene ignores an awkward played outcome, dead NPC,
resolved thread, or canon record.

**Domain:** Session narration, campaign handoffs, modules, retrospectives, and
canon tracking.

**Why it is hard to catch:** The replacement scene may read better locally than
the continuity-preserving scene.

**Structural solution:** Treat campaign-permanent facts as binding inputs and
update new narration or modules when a contradiction is found.

**Status:** MITIGATED

**Evidence:** `CLAUDE.md`, `README.md`, and campaign retrospective files under
`docs/campaign/`.

## QUEST-PF-04: LLM rolls or state become unaudited truth

**Pattern:** Narration resolves dice, HP, checkpoints, route state, or mutable
facts without engine evidence.

**Domain:** Session engine, state files, event logs, checkpoint recovery, and
validation.

**Why it is hard to catch:** The narrated outcome can sound authoritative in the
session log even when no reproducible mechanical record exists.

**Structural solution:** Keep dice, state transitions, checkpoints, and accepted
events under deterministic engine control with inspectable logs.

**Status:** MITIGATED

**Evidence:** `README.md`, `docs/vtrace/REQUIREMENTS.md` REQ-QST-003 and
REQ-QST-004, and `docs/vtrace/ARCHITECTURE.md`.

## QUEST-PF-05: Reuse fixtures become a general QUEST schema

**Pattern:** Shared-client integration makes product-specific state look like a
reusable contract.

**Domain:** MUDDLE fixtures, shared clients, Rust crate boundaries, public
interfaces, and repo dependency planning.

**Why it is hard to catch:** A fixture that works for one consumer can look like
an intentional stable schema.

**Structural solution:** Keep QUEST-owned fixture surfaces separate from public
library contracts unless a named adopter pins versioning, neutral fixtures, and
consumer compatibility tests.

**Status:** MITIGATED

**Evidence:** `README.md`, `docs/vtrace/REQUIREMENTS.md` REQ-QST-008, and
`docs/vtrace/INTERFACES.md`.
