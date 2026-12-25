use zed_extension_api::{self as zed, Result, serde_json::Value, settings::LspSettings};

mod rust_analyzer;
mod starpls;

struct BazelExtension;

impl zed::Extension for BazelExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        server: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let (executable, defaults): (&str, &[&str]) = match server.as_ref() {
            "starpls" => ("starpls", &["server"]),
            "buck2-lsp" => ("buck2", &["lsp"]),
            "tilt" => ("tilt", &["lsp", "start"]),
            name => return Err(format!("unknown language server: {name}")),
        };

        let (path, args, env) = LspSettings::for_worktree(server.as_ref(), worktree)?
            .binary
            .map(|b| (b.path, b.arguments, b.env))
            .unwrap_or_default();
        let command = match path {
            Some(path) => path,
            None if executable == "starpls" => starpls::binary_path(server)?,
            None => worktree.which(executable).ok_or_else(|| {
                format!(
                    "Install {executable} or set lsp.{}.binary.path",
                    server.as_ref()
                )
            })?,
        };
        let args = args.unwrap_or_else(|| defaults.iter().map(|arg| arg.to_string()).collect());
        let env = env.unwrap_or_default().into_iter().collect();
        Ok(zed::Command { command, args, env })
    }

    fn language_server_initialization_options(
        &mut self,
        server: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        Ok(LspSettings::for_worktree(server.as_ref(), worktree)?.initialization_options)
    }

    fn language_server_workspace_configuration(
        &mut self,
        server: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        Ok(LspSettings::for_worktree(server.as_ref(), worktree)?.settings)
    }

    fn language_server_additional_initialization_options(
        &mut self,
        server: &zed::LanguageServerId,
        target: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        rust_analyzer::options(server.as_ref(), target.as_ref(), worktree)
    }

    fn language_server_additional_workspace_configuration(
        &mut self,
        server: &zed::LanguageServerId,
        target: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        // workspace/configuration asks for the "rust-analyzer" section.
        Ok(
            rust_analyzer::options(server.as_ref(), target.as_ref(), worktree)?
                .map(|options| zed::serde_json::json!({"rust-analyzer": options})),
        )
    }
}

zed::register_extension!(BazelExtension);
