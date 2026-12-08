# RULEYARD review panel

Roles are review responsibilities. Record the reviewer, exact revision or fixture, observed evidence, open findings, and decision in the active wave. Identify human playtest observations and automated checks in the record.

| Role | Responsibility | Review trigger |
| --- | --- | --- |
| Workspace Maintainer | Owns project intake, repo boundaries, migration decisions and release routing. Confirms the project still has an independent build and review path. | Imports, retirement proposals, changes affecting multiple games |
| Game Steward | Owns a game’s rules, legal actions, hidden information, scenarios, balance and release criteria. Checks that shared code preserves the game’s behavior. | Game rules, scenarios, project imports and adapters |
| Contract Steward | Owns shared field meanings and versioning. Checks two consumers before promoting a shared capability and documents migration or compatibility. | Shared contracts, RALLY evidence, COURT adapters and shared crates |
| Playtest Reviewer | Reviews a playable or scripted case against its stated expectations. Checks starting facts, accepted and rejected actions, and final state. Records evidence at the level tested. | First playable proofs, replay changes and release claims |
| Asset and Rights Steward | Verifies source commits, required assets, licenses, attribution, privacy and restoration. Checks that a clean checkout can retrieve permitted input data. | Imports, asset changes, playtest exports and publication |

For an import, establish rights and asset access first. Verify the game in a fresh checkout next, then review shared behavior and retirement separately. The game steward decides what counts as correct play. The contract steward decides how shared records describe that play. The workspace owner approves archiving and external publication.
