# Follow-up work

- Add managed macOS and Windows downloads once the [Starpls fork](https://github.com/agluszak/starpls) has native test results and verified release assets for those platforms. The current release covers Linux x86-64 and ARM64. Keep explicit binary paths available on all platforms.
- Separate the Linux release job from the full native build matrix in Starpls. The current tag workflow waits for every runner, so a queued macOS build can block publishing a verified Linux binary.
- Exercise the development extension inside Zed in CI, including first installation, an offline restart, two projects with different server settings and navigation between the example files. The current tests cannot catch changes in Zed’s extension host or UI.
- Review registry publishing before using `publish.nu`. The upstream registry tracks a different repository. A fork needs a registry entry pointing at its own repository and a release process that cannot accidentally update the upstream extension.
- See [Starpls follow-up work](https://github.com/agluszak/starpls/blob/main/FOLLOW_UPS.md) for backend limitations and indexing benchmarks.

## Editor features

- Track the [Bazel IDE roadmap](https://github.com/agluszak/starpls/blob/main/FOLLOW_UPS.md#bazel-ide-roadmap) in Starpls. In a sibling checkout see `../starpls/FOLLOW_UPS.md`.
- Check workspace search, completion details, quick fixes, inlay hints, semantic tokens and clickable labels and imports in Zed. Keep analysis in Starpls and use Zed’s existing LSP UI.
- Improve outline grouping and symbol presentation. Build/run tasks, build-event diagnostics and snippets are out of scope.
- Support Buildifier formatting with a project-selected executable and pass the filename so it can distinguish BUILD, MODULE and .bzl files.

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
