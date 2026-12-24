# Security policy

## Reporting

Report vulnerabilities privately through GitHub's security-advisory flow for
`dekopon-agents/dekopon-provider-echo`. Do not include sensitive invocation content in public
issues. Published release bytes are immutable; fixes require a new version.

## Authority and data boundary

All capabilities are deterministic computation over caller-provided JSON. Handwritten provider
code performs no filesystem, network, HTTP, storage, subprocess, environment, clock, random, or
WASI operation. Decoded component WIT must have zero imports and exactly `describe` and `invoke`.
The broker separately authenticates callers and authorizes each capability.

`echo.echo` returns its semantic JSON input unchanged. The direct trait accepts any JSON value,
while Dekopon hosts require capability input to be an object. Transformations accept exactly one
string field named `message`. Rust Unicode scalar iteration and default Unicode case mapping are
deliberate compatibility behavior, not locale-aware or grapheme-aware text processing.

The SDK parses the complete WIT `input-json` into `serde_json::Value` before provider invocation.
Malformed/trailing JSON is rejected there. Duplicate object names cannot be detected afterward;
Serde retains the last value. Producers must emit unique names.

Deployments must admit only reviewed component digests and enforce serialized input/output,
linear-memory, fuel, and deadline limits. The tested release profile uses 1 MiB input/output,
64 MiB memory, 50,000,000 fuel, and 30 seconds. Compilation caches must be owner-writable only.

## Supply chain and release

`Cargo.lock` fixes registry versions/checksums; direct SDK, Serde JSON, testkit, and Tokio versions
are exact. `cargo-deny` denies git/unknown registries, disallowed licenses, advisories, yanked
crates, and wildcard direct dependencies.

CI and releases run the workflows in
[`provider-workflows`](https://github.com/dekopon-agents/provider-workflows), which this
repository's callers follow at `@main`. Both check formatting, dependency policy and lints, build
the component, and run the native and broker tests against it.

A release starts from an annotated `v<version>` tag whose commit is in `main`'s history and whose
version equals the one `cargo metadata` reports. It publishes three assets, `echo-provider.wasm`,
`echo-provider.wasm.sha256` and the SBOM `echo-provider.cdx.json`, attests the component and the
SBOM, and pushes the same Wasm as the one `application/wasm` layer of
`ghcr.io/dekopon-agents/provider-echo:<version>`. A tag that already has a published release stops
the run. After publication it downloads the assets without credentials and verifies their checksum
and attestations.

Releases 0.1.0 to 0.2.1 came from this repository's own earlier workflow and carry two assets,
without an SBOM.
