"""Check local documentation links and the synthetic play evidence fixtures."""

import json
from pathlib import Path
import re
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validate_links():
    count = 0
    for document in ROOT.rglob("*.md"):
        if document.relative_to(ROOT).parts[0] in {".git", "projects", "crates", "target"}:
            continue
        for destination in re.findall(r"\]\(([^\s()]+)\)", document.read_text(encoding="utf-8")):
            url = urlsplit(destination)
            if url.scheme or url.netloc or not url.path:
                continue
            target = (document.parent / unquote(url.path)).resolve()
            require(target.is_relative_to(ROOT) and target.exists(), f"{document}: {destination}")
            count += 1
    return count


def validate_fixture(path):
    fixture = json.loads(path.read_text(encoding="utf-8"))
    require(fixture["contract_version"] == 1 and fixture["project"] == path.stem, str(path))
    require(fixture["scenario"] and fixture["scenario_revision"], f"{path}: missing scenario identity")
    require(fixture["method"] == "synthetic-fixture", f"{path}: fixture must identify its method")
    require(isinstance(fixture["start"], dict), f"{path}: missing starting observation")
    observed = fixture["start"]
    outcomes = set()
    for sequence, step in enumerate(fixture["steps"], 1):
        require(step["sequence"] == sequence and step["action"], f"{path}: unordered or empty attempt")
        status = step["status"]
        require(status in {"accepted", "rejected"}, f"{path}: invalid outcome")
        if status == "rejected":
            require(step.get("reason"), f"{path}: missing rejection reason")
        observed = step["observation"]
        require(isinstance(observed, dict), f"{path}: missing resulting observation")
        outcomes.add(status)
    require(outcomes == {"accepted", "rejected"}, f"{path}: expected both outcome types")
    require(observed == fixture["expected_final"], f"{path}: final observation differs from expectation")


def main():
    count = validate_links()
    for name in ("amaze.json", "tigris.json"):
        validate_fixture(ROOT / "contracts" / "fixtures" / name)
    print(f"Verified {count} local links and both synthetic play evidence fixtures.")


if __name__ == "__main__":
    main()
