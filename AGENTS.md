# RULEYARD agent instructions

Start with [CONTEXT.md](CONTEXT.md), [PRODUCT_PLAN.md](PRODUCT_PLAN.md), the [wave index](context/waves/PHASES.md), and the [review panel](.roles/ROLE.md). Read the [project](contracts/project.md), [play evidence](contracts/play-evidence.md), and [shared code](contracts/shared-code.md) contracts before changing their respective boundaries.

Run `python tools/validate_foundation.py` and `git diff --check` before a checkpoint. For imported projects, run the project’s own build and validation commands as well. Record exact input revisions, observed results, and pending checks in the active wave.
