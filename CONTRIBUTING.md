# Working on BAP

Use stable Rust with edition 2024, rustfmt, Clippy and Make. Run
`make setup` once to fetch locked crates. Subsequent Make checks use
offline Cargo builds. Run `make help` for targets.

Use `make fmt` to format and `make check` to verify formatting, Clippy,
tests, the temporary demo and bootstrap freshness. CI runs these on Linux
and macOS and runs `make release-check` on Linux. The latter smoke-tests
the optimized binary. `make release` assembles a local tarball and SHA-256
checksum in dist. It never uploads, tags or publishes.

Keep docs/spec-v1.md and integration tests synchronized. Review the
bean-ledger golden file by hand. Never refresh it as a side effect of a
test. After editing bootstrap skills, regenerate and inspect the changes.

```sh
make build
target/debug/bap --manifest-path examples/bootstrap/bap.toml build
git diff -- examples/bootstrap
make bootstrap-check
```

Use UTC DateVer YYYYMMDD.0.N for workspace versions, starting at zero each
day. Keep the manifest schema independent. Keep terminal behavior in the
CLI and test rendering separately from disk operations.
