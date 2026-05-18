#!/usr/bin/env python3
import json
import sys
from pathlib import Path


def fail(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    sys.exit(1)


def main() -> None:
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("data/knowledge-system-gamepack.json")
    data = json.loads(path.read_text(encoding="utf-8"))
    required_systems = data.get("required_systems", [])
    rubric_axes = data.get("rubric_axes", [])
    games = data.get("games", [])

    if len(games) != 10:
        fail(f"expected 10 games, found {len(games)}")
    if sorted(required_systems) != sorted(["LUCIA", "MAXIM", "CERES", "PORTO", "CANON"]):
        fail("required_systems must be LUCIA, MAXIM, CERES, PORTO, and CANON")

    seen_game_ids = set()
    seen_canon_ids = set()
    for index, game in enumerate(games, start=1):
        game_id = game.get("game_id", "")
        canon_id = game.get("canon_id", "")
        if not game_id:
            fail(f"game {index} is missing game_id")
        if game_id in seen_game_ids:
            fail(f"duplicate game_id {game_id}")
        seen_game_ids.add(game_id)
        if not canon_id.startswith("scenario:banish:"):
            fail(f"{game_id} canon_id must start with scenario:banish:")
        if canon_id in seen_canon_ids:
            fail(f"duplicate canon_id {canon_id}")
        seen_canon_ids.add(canon_id)

        systems = game.get("systems", {})
        for system in required_systems:
            if not systems.get(system):
                fail(f"{game_id} is missing {system} contribution")

        rubric = game.get("rubric", {})
        for axis in rubric_axes:
            score = rubric.get(axis)
            if not isinstance(score, int) or score < 0 or score > 4:
                fail(f"{game_id} rubric axis {axis} must be an integer 0..4")

    print(f"validated {len(games)} BANISH knowledge-system games")


if __name__ == "__main__":
    main()
