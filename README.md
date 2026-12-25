# Bazel for Zed

Maintained by [Andrzej Głuszak](https://github.com/agluszak), based on the [Starlark extension by Ezekiel Warren](https://github.com/zaucy/zed-starlark).

This fork downloads [Starpls v0.1.23](https://github.com/agluszak/starpls/releases/tag/v0.1.23)
on Linux x86-64 and ARM64 (glibc 2.28+). It highlights Starlark and bazelrc
files and supports optional Buck2 and Tilt language servers.

## Install this fork

1. Clone [agluszak/zed-starlark](https://github.com/agluszak/zed-starlark).
2. In Zed, run **zed: install dev extension** and select the checkout.
3. For Bazel projects, put Bazel 9+ or Bazelisk on PATH and open the directory
   containing `MODULE.bazel`. The [example](example) pins Bazel 9.4.0.

Open `example/example.bzl` and go to the definition of `cool_fn` to check
navigation into `lib.bzl`. The first launch downloads the server. Later
launches reuse the installed binary.

### Reloading a development extension

Zed 1.33.0 can stop Starpls in all open projects when the extension reloads.
If completions disappear, run **zed: restart language server** in each affected
window. Reopening the project in a fresh Zed window also starts the server.
For a server-only update, keep the extension installed and restart the language
server after replacing the executable.

## Bazel features

- In a BUILD file, open the outline to jump to a rule or macro with a literal `name`. Try `starlark_sources` in [the example](example/BUILD.bazel).
- In [example/.bazelrc](example/.bazelrc), hover over `--jobs` or type `build --jo`. Suggestions follow the command and configuration prefix. Starpls reads the flags and descriptions from the Bazel executable selected for the worktree.
- To follow a project's `.bazelversion`, use Bazelisk as `bazel` or set the server arguments to `["server", "--bazel_path", "/path/to/bazelisk"]`.

With the development server, use Zed’s project symbol search to jump to a BUILD target by label or to a top-level Starlark definition.

The development server automatically infers rule contexts, analyzes control flow, completes generated labels and follows re-exports. Remove older experimental arguments from local server settings.

The managed download still uses v0.1.23. Flag help, automatic loads, and cross-file rename require the newer Starpls development build. Set `lsp.starpls.binary.path` to that binary until the next release.

### Rust in Bazel projects

Open the directory containing `MODULE.bazel`, then open a Rust file. If the
module references `rules_rust` and there is no root `Cargo.toml`, the extension
configures Zed's built-in rust-analyzer to discover the crate graph through
`@rules_rust//tools/rust_analyzer:discover_bazel_rust_project`. You don't need
to generate `rust-project.json` or open a BUILD file first. If a generated
`rust-project.json` already covers a file, rust-analyzer uses that graph.
Move the generated file aside and restart rust-analyzer to switch to live
Bazel discovery.

Use a version of `rules_rust` that provides this target (tested with 0.76.2)
and a rust-analyzer that supports `workspace.discoverConfig`. Discovery runs
Bazel in the worktree and can fetch dependencies and build procedural macros
and generated sources. The first run may take a few minutes. The command uses
Starpls's `--bazel_path` if configured, then looks for `bazel` or `bazelisk`
on PATH. If Zed opens a Rust file before it has passed on this configuration,
rust-analyzer reports that it failed to discover a workspace. Reopen the file
or open another one to start discovery. To supply your own project graph or discovery command, set
`linkedProjects` or `workspace.discoverConfig` under
`lsp.rust-analyzer.initialization_options` in Zed.

To connect Rust code with Bazel targets, also run the development build of
Starpls on Rust files. It is off by default. Add this to your user settings:

```json
{
  "languages": {
    "Rust": { "language_servers": ["rust-analyzer", "starpls", "..."] }
  }
}
```

Starpls then also starts in Rust projects without Bazel, where it reports that
Bazel support is limited. To avoid that, put the setting in the project's
`.zed/settings.json` instead. Project settings don't reach generated files,
because Zed opens Bazel's output tree outside the project.

F12 still goes to the Rust definition. Hover over an import to see the Bazel
label and crate version behind it. Run `editor: go to declaration` to open the
providing target from an import, the owning target from other code, or the
generator from a generated file. On a label in a BUILD file, the same action
opens the crate root.

### Development server features

The outline includes rule, macro, provider and module extension definitions. In rc files it lists named configurations and imports. Follow a configuration to its definitions, preview expanded options on hover or use Rename to update references. Enable Zed’s inlay hints for inferred types and positional parameter names.

To format on demand with a project-selected Buildifier, use the development server and set the following in `.zed/settings.json`. Replace both executable paths.

```json
{
  "lsp": {
    "starpls": {
      "binary": {
        "path": "/absolute/path/to/starpls",
        "arguments": ["server", "--buildifier_path", "/absolute/path/to/buildifier"]
      }
    }
  }
}
```

The development server checks Bazel module versions and exact `crate.spec` pins automatically. It sends versioned dependency names to the Bazel Central Registry and crates.io respectively, caching each lookup for 24 hours. A custom `--registry` in the workspace rc disables the default BCR lookup. Use `--registry_url` to select a trusted HTTPS Bazel registry.

## File icons

Select **Zed + Bazel** in the icon theme picker or set `"icon_theme": "Zed + Bazel"`
in Zed settings. The theme adds icons for build files, modules, Starlark source,
Bazel settings and version pins. Other files use Zed’s default icons, including
the lock icon for `MODULE.bazel.lock`.

## Configure the language servers

Starpls starts by default. To use a local server, set `lsp.starpls.binary.path`
to its absolute path. This also works on platforms without a managed download.
You can set `arguments` and `env` independently. Specifying `arguments`
replaces the default arguments, so include `server` when passing Starpls server flags.

```json
{
  "lsp": {
    "starpls": {
      "binary": {
        "path": "/path/to/starpls",
        "arguments": ["server"]
      }
    }
  }
}
```

To opt into Buck2 or Tilt, install the corresponding CLI and choose its server
in your Zed project settings.

### Buck2

```json
{
  "languages": {
    "Starlark": {
      "language_servers": ["buck2-lsp", "!starpls", "!tilt"]
    }
  }
}
```

### Tilt

```json
{
  "languages": {
    "Starlark": {
      "language_servers": ["tilt", "!starpls", "!buck2-lsp"]
    }
  }
}
```

## Development

```sh
rustup target add wasm32-wasip2
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release --target wasm32-wasip2
```

See [follow-up work](FOLLOW_UPS.md) for platform support and release checks.
