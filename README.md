# Dekopon echo provider

A standalone, import-free WebAssembly component with five Low-risk, read-only capabilities:

| Capability | Result |
|---|---|
| `echo.echo` | Returns the supplied JSON value unchanged. Dekopon hosts require object input. |
| `echo.reverse` | Reverses Unicode scalar values in `message`. |
| `echo.upcase` | Applies Rust Unicode uppercase mapping. |
| `echo.downcase` | Applies Rust Unicode lowercase mapping. |
| `echo.ransom-case` | Alternates alphabetic scalars lower/upper, preserving punctuation. |

Transformation input is exactly `{"message":"..."}`. Missing, non-string, or additional fields
return `invalid-input`. Reversal is by Unicode scalar, not grapheme cluster; case operations are
Unicode mappings and may expand a scalar (`Straße` becomes `STRASSE`). Ransom case starts lowercase
and punctuation does not advance alternation.

The component has zero imports and no filesystem, network, HTTP, storage, subprocess, environment,
clock, random, or WASI authority. It exports only `describe` and `invoke`; `commandWords` is empty.
The broker—not this component—owns authentication, authorization, and host resource ceilings.

## Run it

Obtain `echo-provider.wasm` and `echo-provider.wasm.sha256` from the release for the version you
want. The byte-identical Wasm is the sole layer at `ghcr.io/dekopon-agents/provider-echo:<version>`;
no `latest` tag is published.

```console
sha256sum --check echo-provider.wasm.sha256
oras pull ghcr.io/dekopon-agents/provider-echo:0.2.1
```

Point a Dekopon broker at the component to serve it. To drive it directly — the same Wasmtime host
and the same ceilings a deployment runs, with policy replaced by an allow-all gate — use
`dekopon-provider-sdk-testkit`'s `FakeBroker`, as [`tests/broker.rs`](tests/broker.rs) does.

Host limits in the release tests are 1 MiB serialized input/output, 64 MiB linear memory,
50,000,000 fuel, and 30 seconds. `echo.echo` intentionally has no separate decoded-data limit;
production hosts must enforce the documented wire/runtime limits.

## Build and validate

Every Dekopon provider is built, checked and released by the workflows in
[`provider-workflows`](https://github.com/dekopon-agents/provider-workflows). Its `build.sh` needs
`rustup`, `jq` and the `wasm-tools` version that repository pins, 1.264.0 today. From this
repository's root:

```console
git clone https://github.com/dekopon-agents/provider-workflows ../provider-workflows
rustup toolchain install 1.98.1 --profile minimal --component clippy --component rustfmt
cargo install wasm-tools --version 1.264.0 --locked
../provider-workflows/build.sh
DEKOPON_PROVIDER_COMPONENT="$PWD/echo-provider.wasm" cargo test --locked --workspace
```

`build.sh` writes `echo-provider.wasm` and `echo-provider.wasm.sha256` here. Both are ignored, like
`target/`, and must never be committed. The broker tests load that component and fail when
`DEKOPON_PROVIDER_COMPONENT` is not set. CI runs the same build and tests, plus:

```console
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --package dekopon-echo-provider --lib --target wasm32-unknown-unknown -- -D warnings
cargo deny --all-features check bans licenses sources advisories
```

To see that the component has no imports, run `wasm-tools component wit echo-provider.wasm`.

See [`PROVENANCE.md`](PROVENANCE.md), [`SECURITY.md`](SECURITY.md), and
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

## License

Project-authored source is available under MIT OR Apache-2.0. Notices for the Rust dependencies
linked into the component are in [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
