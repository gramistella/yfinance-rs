# Contributing to yfinance-rs

Thanks for considering a contribution to yfinance-rs! This guide helps you get set up and submit effective pull requests.

## Code of Conduct

Please read and follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Getting Started

### Prerequisites

- Rust (latest stable)
- Cargo
- Git
- Just command runner

### Setup

```bash
git clone https://github.com/gramistella/yfinance-rs.git
cd yfinance-rs
```

## Development Workflow

### Test (full test, live recording + offline)

```bash
just test
```

### Offline test

```bash
just test-offline
```

### Routine run and doctests

For routine changes, run the library and integration tests without doctests:

```bash
cargo test --features test-mode,dataframe,stream --lib --tests
```

Doctests compile each example as its own crate, which takes about 3 s on a warm
build, so run them only when a change touches doc comments or examples:

```bash
cargo test --features test-mode,dataframe,stream --doc
```

The default run is offline: live tests are `#[ignore]`d and also return early
unless `YF_LIVE=1` or `YF_RECORD=1` is set, and every other test talks only to
a local mock server. To check that a change keeps it offline, run the suite
with networking disabled (Linux; build first, outside the namespace, and bring
up loopback so the mock server can listen):

```bash
cargo test --features test-mode,dataframe,stream --lib --tests --no-run
unshare -rn sh -c 'ip link set lo up && cargo test --offline --features test-mode,dataframe,stream --lib --tests'
```

### One suite

All integration tests build into one binary, `tests/all/main.rs`, with one
module per suite (`analysis`, `auth`, `core`, `currency`, `download`, `esg`,
`fundamentals`, `history`, `holders`, `news`, `profile`, `quotes`,
`quotes_status_mapping`, `screener`, `search`, `stream`, `ticker`). The
`test-offline`, `test-live`, `test-record`, `test-with-fixdir`, `test-full`
and `test-full-debug` recipes take a suite name as their first argument and
run `cargo test --test all -- <suite>::`, which selects exactly that suite:

```bash
just test-offline history
just test-record fundamentals
```

Test-name filters after the suite replace the suite filter, because libtest
ORs filters and keeping both would run the whole suite. They match anywhere in
the `all` binary, so use a name unique there or a module path:

```bash
just test-live ticker live_quote_smoke     # runs: --test all -- live_quote_smoke
just test-offline analysis::price_target   # module path, no suite argument
```

### Lint & Format

```bash
just fmt
just lint
```

To format staged `.rs` and `.toml` files on every commit, install the pre-commit hook (the TOML step needs [`taplo`](https://taplo.tamasfe.dev/)):

```bash
cp hooks/pre-commit .git/hooks/pre-commit
```

## Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/) for clear history.

## Pull Requests

1. Create a feature branch.
2. Add tests and documentation as needed.
3. Ensure CI basics pass locally (fmt, clippy, test).
4. Open a PR with a concise description and issue links.

## Release

- Maintainers handle releases following [Semantic Versioning](https://semver.org/).
- Update `CHANGELOG.md` with notable changes.

## Support

Open an issue with details, environment info, and steps to reproduce.
