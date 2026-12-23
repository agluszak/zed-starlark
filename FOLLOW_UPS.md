# Follow-up work

- Add managed macOS and Windows downloads once the [Starpls fork](https://github.com/agluszak/starpls) has native test results and verified release assets for those platforms. The current release covers Linux x86-64 and ARM64. Keep explicit binary paths available on all platforms.
- Separate the Linux release job from the full native build matrix in Starpls. The current tag workflow waits for every runner, so a queued macOS build can block publishing a verified Linux binary.
- Exercise the development extension inside Zed in CI, including first installation, an offline restart, two projects with different server settings and navigation between the example files. The current tests cannot catch changes in Zed’s extension host or UI.
- Review registry publishing before using `publish.nu`. The upstream registry tracks a different repository. A fork needs a registry entry pointing at its own repository and a release process that cannot accidentally update the upstream extension.
- See [Starpls follow-up work](https://github.com/agluszak/starpls/blob/main/FOLLOW_UPS.md) for the rules_rs evaluation and backend changes.

## Editor features

- Show Bazel targets in the outline. The current query captures function definitions only. Capture the literal `name` argument of top-level rule calls and reuse it for build and test tasks.
- Support Buildifier formatting with a project-selected executable and pass the filename so it can distinguish BUILD, MODULE and .bzl files.
- Check extension reloads with multiple open projects. On Zed 1.33.0, reloading the development extension stopped both Starpls processes. A newly opened project started Starpls, but the existing projects did not restart it automatically.
