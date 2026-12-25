//! Contribute Bazel discovery to Zed's built-in Rust server. Zed asks every
//! registered adapter, including when a Rust file is the first file opened.
use zed_extension_api::{
    Result, Worktree,
    serde_json::{Value, json},
    settings::LspSettings,
};

pub fn options(server: &str, target: &str, worktree: &Worktree) -> Result<Option<Value>> {
    if server != "starpls" || target != "rust-analyzer" {
        return Ok(None);
    }
    let Ok(module) = worktree.read_text_file("MODULE.bazel") else {
        return Ok(None);
    };
    if !uses_rules_rust(&module) || worktree.read_text_file("Cargo.toml").is_ok() {
        return Ok(None);
    }
    let rust = LspSettings::for_worktree(target, worktree)?;
    if rust
        .initialization_options
        .iter()
        .chain(&rust.settings)
        .any(has_project_config)
    {
        return Ok(None);
    }

    let args = LspSettings::for_worktree(server, worktree)?
        .binary
        .and_then(|b| b.arguments)
        .unwrap_or_default();
    let bazel = bazel_path(&args)
        .map(str::to_owned)
        .or_else(|| worktree.which("bazel"))
        .or_else(|| worktree.which("bazelisk"));
    Ok(bazel.map(|path| discovery(&path)))
}

fn uses_rules_rust(module: &str) -> bool {
    module.lines().any(|line| {
        let code = line.split('#').next().unwrap_or_default();
        code.contains("\"rules_rust\"")
            || code.contains("'rules_rust'")
            || code.contains("@rules_rust//")
    })
}

fn has_project_config(options: &Value) -> bool {
    let options = options.get("rust-analyzer").unwrap_or(options);
    options.get("linkedProjects").is_some()
        || options.get("workspace.discoverConfig").is_some()
        || options.pointer("/workspace/discoverConfig").is_some()
}

fn bazel_path(args: &[String]) -> Option<&str> {
    args.iter().enumerate().find_map(|(i, arg)| {
        if arg == "--bazel_path" {
            args.get(i + 1).map(String::as_str)
        } else {
            arg.strip_prefix("--bazel_path=")
        }
    })
}

fn discovery(bazel: &str) -> Value {
    // Let the workspace's pinned rules_rust return a project directly to
    // rust-analyzer. Pass Bazel through for the tool's own nested queries.
    json!({
        "workspace": {
            "discoverConfig": {
                "command": [
                    bazel, "run", "--noshow_progress",
                    "--experimental_convenience_symlinks=ignore",
                    "@rules_rust//tools/rust_analyzer:discover_bazel_rust_project",
                    "--", "--bazel", bazel, "{arg}"
                ],
                "progressLabel": "Bazel",
                "filesToWatch": ["BUILD", "BUILD.bazel", "MODULE.bazel"]
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_rust_modules_outside_comments() {
        assert!(uses_rules_rust("bazel_dep(\n    name = 'rules_rust',\n)"));
        assert!(!uses_rules_rust(
            "# bazel_dep(name = \"rules_rust\")\nmodule(name = 'other')"
        ));
    }

    #[test]
    fn preserves_explicit_project_settings() {
        assert!(has_project_config(
            &json!({"linkedProjects":["project.json"]})
        ));
        assert!(has_project_config(
            &json!({"workspace":{"discoverConfig":null}})
        ));
        assert!(has_project_config(
            &json!({"rust-analyzer":{"workspace.discoverConfig":{}}})
        ));
        assert!(!has_project_config(&json!({"workspace":{"symbol":{}}})));
    }

    #[test]
    fn custom_bazel_is_one_argument_for_both_invocations() {
        let args = [
            "server".into(),
            "--bazel_path".into(),
            "/with spaces/bazel".into(),
        ];
        let path = bazel_path(&args).unwrap();
        let options = discovery(path);
        let command = options["workspace"]["discoverConfig"]["command"]
            .as_array()
            .unwrap();
        assert_eq!(command[0], "/with spaces/bazel");
        assert!(
            command
                .windows(2)
                .any(|p| p[0] == "--bazel" && p[1] == command[0])
        );
        assert_eq!(
            bazel_path(&["--bazel_path=/bin/bazel".into()]),
            Some("/bin/bazel")
        );
    }
}
