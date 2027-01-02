# Contributing to the Anthropic Rust SDK

Thanks for helping improve the project. Contributions should keep the public API,
documentation, tests, and release metadata consistent.

This is an unofficial community SDK. Do not present a change as reviewed or
endorsed by Anthropic, and do not copy credentials or customer data into an
issue, test, commit, or pull request.

## Before you start

- Search [existing issues](https://github.com/ThreatFlux/anthropic_rust_sdk/issues)
  and pull requests for related work.
- Open an issue before a large API redesign or breaking change so maintainers
  can align on scope.
- Report vulnerabilities privately through [SECURITY.md](SECURITY.md).
- Base normal work on `main` and keep unrelated changes in separate pull
  requests.

## Development setup

1. Fork and clone the repository:

   ```bash
   git clone https://github.com/YOUR-USER/anthropic_rust_sdk.git
   cd anthropic_rust_sdk
   git remote add upstream https://github.com/ThreatFlux/anthropic_rust_sdk.git
   ```

2. Install [rustup](https://rustup.rs). [rust-toolchain.toml](rust-toolchain.toml)
   selects the development toolchain, with rustfmt and clippy, for Cargo commands
   in the checkout. It is newer than the MSRV, which is `rust-version` in
   `Cargo.toml`. To check a change against the MSRV as CI does:

   ```bash
   rustup toolchain install "$(python3 scripts/check_docs.py --print-msrv)" --profile minimal
   make ci-msrv
   ```

3. Create a branch:

   ```bash
   git switch -c feature/short-description
   ```

No API key is needed for the unit and mock-server tests. Leave
`ANTHROPIC_API_KEY` and `ANTHROPIC_ADMIN_KEY` unset for them: some tests in
`integration_suite` and `e2e_test` call the live API whenever a key is set,
without any Cargo feature.

## Validation

Run the checks relevant to the change. The standard credential-free set is:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --test unit_suite
cargo test --test integration_suite
cargo test --doc --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --document-private-items
python3 scripts/check_docs.py
```

`make ci` runs all of this, the audit, license and MSRV checks, and the example
builds. It needs `cargo-audit` and `cargo-deny`, which `make install` installs,
and the MSRV toolchain.

When changing TLS features, validate both supported configurations:

```bash
cargo check --no-default-features --features native-tls
cargo check --no-default-features --features rustls-tls
```

Run `cargo audit` and `cargo deny check` for dependency or release changes when
those tools are available. CI is the final authority for the supported operating
system and toolchain matrix.

## Live API tests

Live tests can consume account quota, create remote resources, and incur
charges. `real_api_suite` needs the Cargo feature, a key, and
`RUN_REAL_API_TESTS=true`; without the last two its tests skip and still pass:

```bash
export ANTHROPIC_API_KEY="dedicated-test-key"
RUN_REAL_API_TESTS=true cargo test --features real_api_tests --test real_api_suite
```

Some end-to-end tests are also marked `#[ignore]`. Read the test before adding
`--ignored`; confirm its cleanup behavior and selected model first. Use a
dedicated least-privilege credential and never use production prompts, files, or
responses as fixtures.

Administration tests require a separate `ANTHROPIC_ADMIN_KEY` and appropriate
organization permissions.

## Making a code change

- Preserve source compatibility unless the issue and pull request explicitly
  justify a breaking change.
- Use typed request and response models where the service schema is stable
  enough; retain forward compatibility for evolving enum/event surfaces.
- Return `AnthropicError` variants with actionable context and without secrets.
- Add unit tests for serialization, validation, and error behavior.
- Add mock-server tests for paths, methods, headers, request bodies, and response
  handling.
- Keep live tests narrowly scoped and feature-gated.
- Avoid logging credentials or complete sensitive request/response bodies.
- Consider retries, timeouts, pagination, streaming termination, and cleanup for
  every new endpoint.

## Documentation changes

Public API changes normally require:

- rustdoc on public items;
- an update to [API coverage](docs/api-coverage.md);
- an example or compile-checked doctest for a new workflow;
- README changes when installation, configuration, features, or primary usage
  changes; and
- changelog context when the change is user-visible.

The README quickstart is mirrored in `examples/quickstart.rs`. Update both and
run `python3 scripts/check_docs.py`; CI rejects drift between them. The checker
also verifies the release-safe install command, MSRV, pinned local and Docker
toolchains, Cargo features, and local documentation links.

Model IDs, beta header versions, limits, and prices are time-sensitive. Verify
them against Anthropic's current official documentation and include the source
link and verification date in the pull request.

## Pull requests

A focused pull request should include:

- a clear problem statement and scope;
- user-visible behavior and compatibility impact;
- linked issue or official API reference when relevant;
- tests and documentation that cover the change;
- exact validation commands and results; and
- remaining risks, live-test gaps, or follow-up work.

Use Conventional Commit-style subjects, for example:

```text
feat(messages): support a new content block
fix(streaming): retain partial SSE frames
docs: clarify retry behavior
```

Keep the subject concise and explain the reason and tradeoffs in the commit or
pull-request body. Review the staged diff before committing so generated files,
credentials, `.env`, and unrelated edits are not included.

## Reporting bugs

A useful bug report contains:

1. The crate version or Git commit.
2. Rust version, target, operating system, and enabled Cargo features.
3. A minimal reproduction.
4. Expected and observed behavior.
5. Sanitized status, error variant, and response details.
6. Whether the issue reproduces against the current `main` branch.

Do not include API keys, bearer tokens, admin credentials, private files, or
unredacted customer content.

## Release process

Releases are managed by Release Please and the workflows under
`.github/workflows/`:

1. Conventional commits merged to `main` feed the release pull request.
   `feat` and `fix` commits are releasable; `ci`, `build`, `chore`, `docs` and
   `test` commits are not.
2. The release pull request updates the crate version and changelog. Before 1.0
   a breaking change bumps the minor version, and `feat` and `fix` bump the patch
   version. To choose another version, put a `Release-As: X.Y.Z` footer in a
   commit and keep it when squash merging.
   Release Please opens it with the organization's `threatflux-automation`
   GitHub App token, so the pull request runs CI like any other. If a run
   has no App token, Release Please falls back to `GITHUB_TOKEN` and the
   workflow logs a warning. CI on a pull request opened that way waits for a
   maintainer to approve the runs; approve them before merging.
3. Merging it creates the tag and GitHub release.
4. The same `release.yml` run then builds the `test_api` helper for Linux
   (glibc and musl), macOS and Windows, generates a CycloneDX SBOM, publishes
   the crate to crates.io, pushes the GHCR image
   `ghcr.io/threatflux/anthropic-rust-sdk`, and attaches the archives,
   checksums, SBOM and `.crate` file to the GitHub release.
5. The image is built natively for `linux/amd64` (`ubuntu-latest`) and
   `linux/arm64` (`ubuntu-24.04-arm`). Each platform is smoke-tested, pushed by
   digest and combined into one multi-arch index, staged under the
   `sha-<commit>` tag. The index gets a keyless cosign signature (the
   `release.yml` GitHub OIDC identity, logged in Rekor) and a GitHub build
   provenance attestation by digest; only then do the version and alias tags
   move to it. The archives, `.crate` and SBOM get provenance attestations
   too. The README lists the `gh attestation verify` and `cosign verify`
   commands.

crates.io publishing uses [trusted publishing](https://crates.io/docs/trusted-publishing):
the `publish` job in `release.yml` runs in the `crates-io` environment and
exchanges a GitHub OIDC token for a short-lived crates.io token. No registry
token is stored in the repository. A version that is already on crates.io is
skipped, so a re-run is safe.

To rehearse a release without publishing anything, dispatch the workflow as a
dry run. It builds every target, generates the SBOM, builds and smoke-tests the
image, and runs `cargo publish --dry-run`:

```bash
gh workflow run release.yml --ref main -f dry_run=true
```

A non-dry-run dispatch on a release tag rebuilds that existing release
(`gh workflow run release.yml --ref vX.Y.Z`). The workflow never creates or
moves a tag. The optional `auto-release.yml` helper only stages a release pull
request; Release Please remains the release owner.

Maintainers should verify the package with `cargo package` and its generated
file list before publishing. Do not manually edit a release tag after it has
been published.

## Getting help

Use [GitHub Issues](https://github.com/ThreatFlux/anthropic_rust_sdk/issues) for
reproducible SDK questions and proposals. Account, billing, service status, and
model-access questions belong with Anthropic support.
