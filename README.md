# Starlark and Bazel for Zed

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
        "arguments": ["server", "--experimental_enable_label_completions"]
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
