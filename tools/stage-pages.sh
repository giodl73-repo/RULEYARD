#!/usr/bin/env bash
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
name="$1"
case "$name" in
    ceres) revision=dfa877ab6f2e311a95f2a0f01e37975b604e2dad ;;
    hunt) revision=50e4ff9017f197e3204ddf2a7b8eebabdfa15b3f ;;
    parlor) revision=149e8f77a03b6accaa9b86500067674fd9bd582f ;;
    tigris) revision=d32fa651cdd115d81678c3a673e1ceced0a89ab2 ;;
    *) echo "Unknown RULEYARD workbench: $name" >&2; exit 1 ;;
esac

tree="$(git rev-parse "HEAD:projects/$name")"
owner_revision="$(git rev-parse HEAD)"
release_tree="$(git rev-parse "$revision^{tree}")"
qualify_owned_tigris=false
if [[ "$name" == tigris && "$tree" != "$release_tree" ]]; then
    # Qualify the reviewed native tree with checkpoint and CLI tests.
    # The browser workbench builds from its independent release pin.
    reviewed_tree=802adc84b42d837057a7ff14008c8c6cab43637e
    if [[ "$tree" != "$reviewed_tree" ]]; then
        echo "Unqualified RULEYARD TIGRIS tree: $tree (reviewed: $reviewed_tree)" >&2
        exit 1
    fi
    qualify_owned_tigris=true
elif [[ "$name" == ceres && "$tree" != "$release_tree" ]]; then
    # The owner tree adds review metadata. Keep the source archive on its release pin.
    reviewed_tree=9d884da7f678738751bb413607ea8a0394bd883f
    if [[ "$tree" != "$reviewed_tree" ]]; then
        echo "Unqualified RULEYARD CERES tree: $tree (reviewed: $reviewed_tree)" >&2
        exit 1
    fi
elif [[ "$name" == hunt && "$tree" != "$release_tree" ]]; then
    expected=$'browser/planner/package-site.py\nbrowser/planner/tests/launcher-readiness.spec.js\nbrowser/planner/verify-source.py\nbrowser/planner/web/app.js\nbrowser/planner/web/worker.js'
    test "$(git diff --name-only "$release_tree" "$tree")" = "$expected"
    date="$(git show -s --format=%cI HEAD)"
    revision="$(printf 'HUNT source from RULEYARD revision %s\n' "$owner_revision" |
        GIT_AUTHOR_NAME='RULEYARD Pages' GIT_COMMITTER_NAME='RULEYARD Pages' \
        GIT_AUTHOR_EMAIL='ruleyard-pages@example.invalid' GIT_COMMITTER_EMAIL='ruleyard-pages@example.invalid' \
        GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
        git commit-tree "$tree" -p "$revision")"
    test "$(git rev-parse "$revision^{tree}")" = "$tree"
elif [[ "$tree" != "$release_tree" ]]; then
    echo "$name source tree $tree differs from release pin $release_tree" >&2
    exit 1
fi
source_dir="$RUNNER_TEMP/$name-source"
git worktree add --detach "$source_dir" "$revision"
cd "$source_dir"
if [[ "$name" != ceres ]]; then
    export CARGO_TARGET_DIR="$RUNNER_TEMP/$name-target"
fi

case "$name" in
    ceres)
        rustup show
        cargo install wasm-bindgen-cli --version 0.2.127 --locked
        npm ci
        npx playwright install --with-deps chromium
        python tests/input_custody.py
        input_sha=$(cut -d' ' -f1 cargo-inputs/sha256.txt)
        python tools/input-custody.py --sha256 "$input_sha" --inputs "$RUNNER_TEMP/ceres-inputs" --cargo-home "$RUNNER_TEMP/ceres-cargo-home"
        export CARGO_HOME="$RUNNER_TEMP/ceres-cargo-home"
        export CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0
        cargo fmt --all --check
        cargo test --locked --offline --workspace --all-targets
        cargo clippy --locked --offline --no-deps --workspace --all-targets --all-features -- -D warnings
        python tools/build-pages.py
        python tests/source_custody.py
        cargo build --locked --offline -p ceres-web --example reader-control
        python tools/check-reader.py --site dist/CERES --output reader-parity.json
        npm test
        manifest_sha=$(python -c "import hashlib,pathlib; print(hashlib.sha256(pathlib.Path('dist/CERES/BUILD-MANIFEST.json').read_bytes()).hexdigest())")
        python tools/qualify-source.py --site dist/CERES --manifest-sha256 "$manifest_sha" --scratch "$RUNNER_TEMP/ceres-source-replay"
        site=dist/CERES
        ;;
    hunt)
        rustup toolchain install 1.95.0 --profile minimal --component rustfmt,clippy,rust-docs --target wasm32-unknown-unknown
        rustup default 1.95.0
        curl -fsSL https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.127/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl.tar.gz -o /tmp/hunt-bindgen.tar.gz
        echo '61d4a7dc85acfa0d2354ccc0b8361928c7e52a746d17f28ebaa795ed3dc1614a  /tmp/hunt-bindgen.tar.gz' | sha256sum --check
        tar -xzf /tmp/hunt-bindgen.tar.gz -C /tmp
        git cat-file -e edd0f6e6fd447be78c869cfccf7101bd3f6e608b || git fetch --no-tags https://github.com/giodl73-repo/HUNT.git edd0f6e6fd447be78c869cfccf7101bd3f6e608b
        python browser/planner/verify-foundation.py
        pwsh -NoProfile -File tests/check-pitfall-policy.ps1
        cargo fmt --manifest-path tools/hunt-sim/Cargo.toml -- --check
        cargo fmt --manifest-path tools/hunt-sim/core/Cargo.toml -- --check
        cargo fmt --manifest-path browser/planner/Cargo.toml -- --check
        cargo test --locked --manifest-path tools/hunt-sim/Cargo.toml
        python tools/hunt-sim/verify-native-controls.py
        cargo clippy --locked --manifest-path tools/hunt-sim/Cargo.toml --all-targets -- -D warnings
        cargo test --locked --manifest-path browser/planner/Cargo.toml
        cargo clippy --locked --manifest-path browser/planner/Cargo.toml --all-targets -- -D warnings
        cargo clippy --locked --manifest-path browser/planner/Cargo.toml --target wasm32-unknown-unknown --lib -- -D warnings
        python browser/planner/build-prototype.py --bindgen /tmp/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl/wasm-bindgen
        python browser/planner/verify-prototype-custody.py
        HUNT_RULEYARD_OWNER_REVISION="$owner_revision" python browser/planner/package-site.py
        python browser/planner/verify-site.py target/hunt-release/HUNT --commit "$(git rev-parse HEAD)"
        (cd browser/planner
            npm ci
            npx playwright install --with-deps chromium
            npm run test:pages
        )
        python browser/planner/verify-source.py --site target/hunt-release/HUNT --bindgen /tmp/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl/wasm-bindgen
        site=target/hunt-release/HUNT
        ;;
    parlor)
        rustup toolchain install 1.95.0 --profile minimal --component rustfmt,clippy,rust-docs --target wasm32-unknown-unknown
        rustup default 1.95.0
        curl -fsSL https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.127/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl.tar.gz -o /tmp/parlor-bindgen.tar.gz
        echo '61d4a7dc85acfa0d2354ccc0b8361928c7e52a746d17f28ebaa795ed3dc1614a  /tmp/parlor-bindgen.tar.gz' | sha256sum --check
        tar -xzf /tmp/parlor-bindgen.tar.gz -C /tmp
        git cat-file -e aea809441e907a4f9de764ae2466c4305a13496b || git fetch --no-tags https://github.com/giodl73-repo/PARLOR.git aea809441e907a4f9de764ae2466c4305a13496b
        python browser/workbench/verify-foundation.py
        cargo fmt --all -- --check
        cargo test --release --locked --workspace
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo run --release --locked -p parlor-cli -- verify
        if [[ -n "${2:-}" ]]; then
            python tools/ferris-contract/check.py --ferris-source "$2"
        else
            python tools/ferris-contract/check.py
        fi
        cargo fmt --manifest-path browser/workbench/Cargo.toml -- --check
        cargo test --release --locked --manifest-path browser/workbench/Cargo.toml
        cargo clippy --release --locked --manifest-path browser/workbench/Cargo.toml --all-targets -- -D warnings
        cargo clippy --release --locked --manifest-path browser/workbench/Cargo.toml --target wasm32-unknown-unknown --lib -- -D warnings
        python browser/workbench/build-prototype.py --bindgen /tmp/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl/wasm-bindgen
        python browser/workbench/package-site.py
        python browser/workbench/verify-site.py target/kernel-release/PARLOR --commit "$(git rev-parse HEAD)"
        (cd browser/workbench
            npm ci
            npx playwright install --with-deps chromium
            npm run test:pages
        )
        python browser/workbench/verify-source.py --site target/kernel-release/PARLOR --bindgen /tmp/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl/wasm-bindgen
        site=target/kernel-release/PARLOR
        ;;
    tigris)
        export RUSTUP_TOOLCHAIN=1.95.0
        rustup toolchain install 1.95.0 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
        if [[ "$qualify_owned_tigris" == true ]]; then
            echo "Qualifying RULEYARD's native TIGRIS tree $tree at $owner_revision"
            CARGO_TARGET_DIR="$RUNNER_TEMP/tigris-owned-target" \
                cargo test --manifest-path "$root/projects/tigris/tools/tigris-sim/Cargo.toml" \
                    --locked --all-targets
        fi
        cargo fmt --manifest-path tools/tigris-sim/Cargo.toml --all -- --check
        cargo fmt --manifest-path browser/parliament/Cargo.toml --all -- --check
        cargo test --manifest-path tools/tigris-sim/Cargo.toml --all-targets --locked
        cargo test --manifest-path tools/tigris-sim/Cargo.toml --no-default-features --all-targets --locked
        cargo clippy --manifest-path tools/tigris-sim/Cargo.toml --all-targets --locked -- -D warnings
        cargo clippy --manifest-path tools/tigris-sim/Cargo.toml --no-default-features --lib --target wasm32-unknown-unknown --locked -- -D warnings
        cargo test --manifest-path browser/parliament/Cargo.toml --all-targets --locked
        cargo clippy --manifest-path browser/parliament/Cargo.toml --all-targets --locked -- -D warnings
        cargo clippy --manifest-path browser/parliament/Cargo.toml --lib --target wasm32-unknown-unknown --locked -- -D warnings
        cargo install wasm-bindgen-cli --version 0.2.127 --locked
        python browser/parliament/build-prototype.py --bindgen "$HOME/.cargo/bin/wasm-bindgen"
        (cd browser/parliament
            npm ci
            npx playwright install --with-deps chromium
        )
        (cd browser/parliament
            npm run test:pages
        )
        python browser/parliament/package-site.py
        python browser/parliament/verify-release.py
        python browser/parliament/verify-source.py --bindgen "$HOME/.cargo/bin/wasm-bindgen"
        site=target/parliament-release/TIGRIS
        ;;
esac

mkdir -p "$root/target/pages/$name"
cp -a "$site/." "$root/target/pages/$name/"
