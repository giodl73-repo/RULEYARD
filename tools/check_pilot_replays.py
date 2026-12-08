"""Rehearse both imported games through their existing native MUDDLE hosts."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
PILOTS = {
    "amaze": {
        "package": "amaze-harness",
        "start_room": "silverstream-entry",
        "commands": [
            "go route", "sort postcards", "go breaker", "set breakers",
            "go galley", "sort galley", "go table", "align table", "go radio",
            "unlock hatch", "tune radio", "unlock hatch", "go hatch",
        ],
        "checks": [
            (10, "rejected", "The hatch interlock waits for the final broadcast."),
            (12, "accepted", "The hatch unlocks with a clean resettable latch motion."),
        ],
        "final_room": "hatch-exit",
    },
    "tigris": {
        "package": "tigris-sim",
        "start_room": "table",
        "commands": ["go board", "stake claim", "draft axis", "stake claim", "go score"],
        "checks": [
            (2, "rejected", "Draft an axis before committing stake tokens."),
            (4, "accepted", "Human chair stakes 2 tokens on Tension Budget and earns an opening point."),
        ],
        "final_room": "score",
    },
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def run_host(project, binary, scenario, directory):
    directory.mkdir()
    script = directory / "commands.txt"
    transcript = directory / "transcript.txt"
    save = directory / "save.txt"
    script.write_text("\n".join([*scenario["commands"], "quit", ""]), encoding="utf-8")
    completed = subprocess.run(
        [binary, "--script", script, "--transcript", transcript, "--save", save],
        cwd=project, capture_output=True, text=True, encoding="utf-8", check=True,
    )
    require("Command failed:" not in completed.stdout, completed.stdout)
    return transcript.read_text(encoding="utf-8"), save.read_bytes()


def inspect_transcript(name, scenario, transcript):
    header, *turns = re.split(r"(?m)^## Turn \d+\n", transcript)
    require(header.startswith("MUDDLE_TRANSCRIPT_V1\n"), f"{name}: unexpected transcript version")
    require(f"current_room={scenario['final_room']}" in header.splitlines(), f"{name}: wrong final room")
    require(len(turns) == len(scenario["commands"]), f"{name}: wrong number of turns")
    require(turns[0].splitlines()[0] == f"room: {scenario['start_room']}", f"{name}: wrong starting room")
    for command, turn in zip(scenario["commands"], turns, strict=True):
        require(turn.splitlines()[1] == f"command: {command}", f"{name}: unexpected command order")
    results = []
    for sequence, status, expected in scenario["checks"]:
        room, command, response_heading, *response = turns[sequence - 1].splitlines()
        expected_command = scenario["commands"][sequence - 1]
        require(command == f"command: {expected_command}" and response_heading == "response:",
                f"{name}: unexpected command at turn {sequence}")
        observation = "\n".join(line.removeprefix("  ") for line in response).strip()
        require(observation == expected, f"{name}: unexpected outcome at turn {sequence}: {observation}")
        results.append(dict(sequence=sequence, action=expected_command, status=status,
                            observation=observation, room=room.removeprefix("room: ")))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target" / "pilots")
    parser.add_argument("--output", type=Path, help="Write the local replay report as JSON")
    args = parser.parse_args()
    target = args.target_dir.resolve()
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    reports = []
    with TemporaryDirectory() as scratch:
        for name, scenario in PILOTS.items():
            project = ROOT / "projects" / name
            binary_name = f"{name}-muddle"
            binary = target / "debug" / (binary_name + (".exe" if os.name == "nt" else ""))
            manifest = project / "tools" / scenario["package"] / "Cargo.toml"
            subprocess.run(
                ["cargo", "+1.95.0", "build", "--locked", "--manifest-path", manifest,
                 "--target-dir", target, "--bin", binary_name],
                cwd=project, check=True,
            )
            first = run_host(project, binary, scenario, Path(scratch) / f"{name}-first")
            second = run_host(project, binary, scenario, Path(scratch) / f"{name}-second")
            require(first == second, f"{name}: transcript or save changed on repeat")
            results = inspect_transcript(name, scenario, first[0])
            reports.append(dict(contract_version=1, project=name, workspace_revision=revision,
                                method="native-scripted-replay", commands=scenario["commands"],
                                start_room=scenario["start_room"], checked_turns=results,
                                final_room=scenario["final_room"],
                                identical_transcript_and_save_on_repeat=True))
            print(f"{name}: checked rejected and accepted actions, final room, and repeat replay.")
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(reports, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
