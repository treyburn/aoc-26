# List available recipes
default:
    @just --list

# Scaffold a new day: just new day-05
new name:
    #!/usr/bin/env bash
    set -euo pipefail
    day="{{name}}"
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
run day:
    cargo run --bin {{day}}

# Run one part: just run-part day-05 2
run-part day part:
    cargo run --bin {{day}} -- {{part}}

# Type-check one day: just check day-05
check day:
    cargo check --bin {{day}}

# Test one day: just test day-05
test day:
    cargo test --bin {{day}}
