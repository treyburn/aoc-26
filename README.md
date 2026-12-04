# Advent of Code: 2026

Just a dumping ground of my attempt to solve the 2026 AoC in Rust.

## Quickstart
You need to install Rust and Just. `brew install rustup` and `brew install just`.

Once rust is installed, the test runner used in the justfile can be installed via:
```sh
cargo install cargo-nextest
```

Everything needed to work in this repo is packaged into the `Justfile`.

### Run the solution for a day
```sh
just run day-01
```

### Run tests
```sh
just test day-01
```

### Run lints, formatting, and pedantic lints
```sh
just lint
just fmt
just roast
```

### Create a new day using the template
```sh
just new day-02
```
