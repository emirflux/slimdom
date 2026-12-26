# Contributing to slimdom

Contributions are welcome — especially real-world HTML fixture edge cases, commerce schema parsers, and latency benchmarks.

## Local Setup

```bash
cargo test
cargo build --release
python bench/compare_extractors.py
```

## Pull Request Checklist
1. All `cargo test` tests pass.
2. Benchmark claims are reproduced locally with exact fixture names and commands.
3. Keep binary size minimal and zero headless-browser dependencies.
