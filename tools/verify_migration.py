"""Verify imported source history, test it, or stage an exact standalone source tree."""

import argparse
import json
from pathlib import Path
import subprocess


ROOT = Path(__file__).resolve().parents[1]
COMPONENTS = json.loads((ROOT / "migration.json").read_text(encoding="utf-8"))


def git(path, *args):
    completed = subprocess.run(
        ["git", "-C", path, *args], capture_output=True, text=True, encoding="utf-8",
        check=True,
    )
    return completed.stdout.strip()


def source_tree(component, revision):
    source = component["commit"]
    git(ROOT, "merge-base", "--is-ancestor", source, revision)
    original = git(ROOT, "rev-parse", f"{source}^{{tree}}")
    imported = git(ROOT, "rev-parse", f"{revision}:{component['path']}")
    if imported != original:
        raise ValueError(f"{component['path']} differs from its pinned upstream source at {revision}")
    for manifest in (component["manifest"], component["browser"]):
        git(ROOT, "cat-file", "-e", f"{revision}:{component['path']}/{manifest}")
    for ref, commit in component.get("references", {}).items():
        if git(ROOT, "rev-parse", f"{ref}^{{commit}}") != commit:
            raise ValueError(f"Unexpected historical reference {ref}")
    return original


def stage_source(component, revision, destination):
    tree = source_tree(component, revision)
    destination.mkdir(parents=True)
    git(destination, "init", "--quiet")
    git(destination, "config", "core.autocrlf", "false")
    git(destination, "fetch", "--quiet", "--no-tags", str(ROOT), component["commit"])
    for ref in component.get("references", {}):
        git(destination, "fetch", "--quiet", "--no-tags", str(ROOT), f"{ref}:{ref}")
    git(destination, "-c", "core.longpaths=true", "checkout", "--quiet", "--detach", component["commit"])
    if git(destination, "rev-parse", "HEAD^{tree}") != tree or git(destination, "status", "--porcelain"):
        raise ValueError(f"Staged source did not match {component['path']}")
    git(destination, "remote", "add", "origin", f"https://github.com/giodl73-repo/{component['upstream']}.git")
    print(json.dumps(dict(component=component["path"], workspace_revision=revision,
                          original_commit=component["commit"], tree=tree, directory=str(destination))))


def validate_component(component, browser, target):
    project = ROOT / component["path"]
    command = ["cargo", "+1.95.0"]
    if browser:
        command += ["build", "--locked", "--lib", "--target", "wasm32-unknown-unknown",
                    "--manifest-path", project / component["browser"]]
    else:
        command += ["test", "--locked", "--workspace", "--manifest-path", project / component["manifest"]]
    if target:
        command += ["--target-dir", target.resolve()]
    subprocess.run(command, cwd=project, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("trees", help="Verify the exact imported trees and their ancestry")
    stage = modes.add_parser("stage", help="Create one standalone checkout with only that component's history")
    stage.add_argument("component", choices=COMPONENTS)
    stage.add_argument("destination", type=Path)
    test = modes.add_parser("validate", help="Run locked native tests or build browser cores")
    test.add_argument("components", nargs="*", choices=COMPONENTS)
    test.add_argument("--browser", action="store_true")
    test.add_argument("--target-dir", type=Path)
    args = parser.parse_args()
    revision = git(ROOT, "rev-parse", "HEAD")
    if args.mode == "trees":
        for name, component in COMPONENTS.items():
            print(f"{name}: {source_tree(component, revision)}")
    elif args.mode == "stage":
        stage_source(COMPONENTS[args.component], revision, args.destination.resolve())
    else:
        for name in args.components or COMPONENTS:
            print(f"Validating {name}", flush=True)
            validate_component(COMPONENTS[name], args.browser, args.target_dir)


if __name__ == "__main__":
    main()
