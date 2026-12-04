# List available recipes
default:
    @just --list

# Scaffold a new day: just new day-05
new day-XX:
    #!/usr/bin/env bash
    set -euo pipefail
    day="{{day-XX}}"
    if [[ ! "$day" =~ ^day-[0-9]{2}$ ]]; then
        echo "expected day-NN (e.g. day-05), got '$day'" >&2
        exit 1
    fi
    if [[ -e "src/bin/$day.rs" ]]; then
        echo "src/bin/$day.rs already exists; refusing to overwrite" >&2
        exit 1
    fi
    mkdir -p inputs
    sed "s/__DAY__/$day/g" templates/day.rs.tmpl > "src/bin/$day.rs"
    touch "inputs/$day.txt"
    echo "created src/bin/$day.rs (input: inputs/$day.txt)"

# Run both parts: just run day-05
run day-XX:
    cargo run --bin {{day-XX}}

# Run one part: just run-part day-05 2
run-part day-XX part:
    cargo run --bin {{day-XX}} -- {{part}}

# Type-check one day: just check day-05
check day-XX:
    cargo check --bin {{day-XX}}

# Test one day: just test day-05
test day-XX:
    cargo nextest run --bin {{day-XX}}

# Runs Clippy with warnings enabled: just lint
lint:
    cargo clippy --all-targets -- -D warnings

# Formats the code: just fmt
fmt:
    cargo fmt --all

# Runs Clippy with pendantic lints enabled: just roast
roast:
    cargo clippy --all-targets -- -W clippy::pedantic

# Opens the local generated cargo docs in your browser: just docs
docs:
    cargo docs -o
