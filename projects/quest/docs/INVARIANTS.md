# QUEST Invariants

## QUEST-I-01: Campaign-permanent facts bind future narration

**Claim:** Facts established in played sessions are carried forward through
handoffs, campaign retrospectives, and `CLAUDE.md`.

**Why it matters:** Contradicting a played fact converts campaign evidence into
optional prose and invalidates later continuity claims.

**Test:** Inspect `CLAUDE.md`, session handoffs, and campaign retrospectives for
closed facts before authoring or reviewing future narration.

**Status:** VERIFIED

## QUEST-I-02: Session gates lock rubric version before scoring

**Claim:** The rubric version is locked during PREP and used at GATE.

**Why it matters:** Later amendments may raise the bar for future sessions, but
they must not change the evidence baseline for earlier sessions.

**Test:** `docs/vtrace/REQUIREMENTS.md` REQ-QST-006 and REQ-QST-007; inspect
gate records, rubric version history, and amendment ratification records.

**Status:** VERIFIED

## QUEST-I-03: Dice and state transitions are logged and reproducible

**Claim:** Dice rolls, mutable state, checkpoints, and accepted events remain
inspectable and reproducible enough for review.

**Why it matters:** Reviewers must be able to distinguish mechanical truth from
narrative presentation during recovery, replay, and validation.

**Test:** `docs/vtrace/VERIFICATION.md` VER-QST-002 through VER-QST-005; run or
inspect selected engine commands and state/event/dice logs.

**Status:** VERIFIED

## QUEST-I-04: Accessibility floor remains intact

**Claim:** Modules and session logs may reward campaign readers, but they remain
legible to a new Dragonlance reader.

**Why it matters:** Campaign continuity should add depth without becoming a
hidden prerequisite for understanding setting terms or mechanics.

**Test:** Apply adventure-craft and table-module review roles to first-use
terms, mechanical explanations, and continuity references before module
promotion.

**Status:** VERIFIED

## QUEST-I-05: Shared-client fixtures do not transfer rule ownership

**Claim:** MUDDLE or other shared clients may render or exercise QUEST-owned
fixtures, but they do not own adventure rules, mechanical truth, rubric
semantics, or campaign state.

**Why it matters:** Shared fixtures can look like public APIs if ownership and
contract boundaries are not explicit.

**Test:** `docs/vtrace/REQUIREMENTS.md` REQ-QST-008,
`docs/vtrace/INTERFACES.md` IF-QST-005, and selected fixture execution evidence.

**Status:** VERIFIED
