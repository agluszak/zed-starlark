# Follow-up work

- Add managed macOS and Windows downloads once the [Starpls fork](https://github.com/agluszak/starpls) has native test results and verified release assets for those platforms. The current release covers Linux x86-64 and ARM64. Keep explicit binary paths available on all platforms.

## Linux editor checks

- The Starpls tag workflow now selects Linux runners only. Branch and pull request builds retain the native matrix. No release was published during local verification.
- `tools/test-zed` runs the built development extension in an isolated profile on Xvfb. It checks a first managed download, navigation from example.bzl to lib.bzl, a cached restart with an unreachable HTTPS proxy, and two projects with different executable paths. The test passed locally on Zed 1.33.0. The Linux workflow builds the extension and pinned grammars first.
- The outline queries were checked against both grammars with examples of BUILD targets, definitions, module extensions, imports and named configurations. The development server’s LSP tests cover hints, semantic highlighting, links, refactorings, module intelligence, configuration edits and Buildifier formatting. See the [Starpls roadmap](https://github.com/agluszak/starpls/blob/main/FOLLOW_UPS.md#bazel-ide-roadmap).
- `tools/prepare-registry /path/to/registry` checks the separate Bazel registration, fork URL, release tag and manifest before staging the submodule and version. `publish.nu` delegates to this helper. An upstream URL was rejected with a clean checkout in a local test. Publication still needs a registered fork and a matching release tag.

## Multi-project reload check

On Zed 1.33.0 for Linux x86-64, three Starpls processes were active across two project roots. Reloading the development extension stopped all three. Updating the binary arguments, toggling language servers and separating unload from install did not restart them in the existing windows. The extension API supplies a command when Zed requests a server. It has no operation to restart servers in other windows.

Opening the Starpls checkout and the extension example in fresh Zed windows after startup launched two separate processes with the expected working directories and the configured binary. Automatic recovery of existing windows remains a Zed host issue.

For a regression check, open two Bazel projects with a BUILD file and a .bazelrc file visible. Record each server's working directory and executable, reload the development extension, then check both projects again. On Linux, compare `/proc/<pid>/cwd` and `/proc/<pid>/exe` for the processes listed by `pgrep -ax starpls`. Look for stop and start events in Zed's log. A successful reload restores a server in each original project without opening new windows.

## Dependency audit on 2026-12-24

Direct dependencies were current after the update. The table lists indirect dependencies with older versions in the resolved graph. Some packages have multiple versions because dependents require different releases. Check upstream version constraints before overriding them.

| Source | Dependency | Resolved | Latest stable |
| --- | --- | --- | --- |
| crates.io | `auditable-serde` | 0.8.0 | 0.9.0 |
| crates.io | `foldhash` | 0.1.5 | 0.2.0 |
| crates.io | `hashbrown` | 0.15.5, 0.17.2 | 0.17.2 |
| crates.io | `prettyplease` | 0.2.37 | 0.3.0 |
| crates.io | `spdx` | 0.10.9 | 0.13.8 |
| crates.io | `syn` | 2.0.119, 3.0.10 | 3.0.10 |
| crates.io | `topological-sort` | 0.2.2 | 0.3.1 |
| crates.io | `wasm-encoder` | 0.227.1 | 0.264.0 |
| crates.io | `wasm-metadata` | 0.227.1 | 0.264.0 |
| crates.io | `wasmparser` | 0.227.1 | 0.264.0 |
| crates.io | `wit-bindgen` | 0.41.0 | 0.64.1 |
| crates.io | `wit-bindgen-core` | 0.41.0 | 0.64.1 |
| crates.io | `wit-bindgen-rt` | 0.41.0 | 0.44.0 |
| crates.io | `wit-bindgen-rust` | 0.41.0 | 0.64.1 |
| crates.io | `wit-bindgen-rust-macro` | 0.41.0 | 0.64.1 |
| crates.io | `wit-component` | 0.227.1 | 0.264.0 |
| crates.io | `wit-parser` | 0.227.1 | 0.264.0 |
