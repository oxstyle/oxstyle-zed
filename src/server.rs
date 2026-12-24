use crate::lsp::{ZedLspSupport, default_arguments, normalize_env};
use log::debug;
use std::path::Path;
use zed_extension_api::serde_json::Value;
use zed_extension_api::settings::LspSettings;
use zed_extension_api::{Command, EnvVars, LanguageServerId, Result, Worktree, node_binary_path};

pub struct ZedOxstyleLsp;

impl ZedOxstyleLsp {
    pub fn new() -> Self {
        Self
    }

    fn node_command(
        &self,
        cli_path: &Path,
        arguments: Vec<String>,
        env: EnvVars,
    ) -> Result<Command> {
        let mut args = vec![cli_path.to_string_lossy().to_string()];
        args.extend(arguments);
        Ok(Command { command: node_binary_path()?, args, env })
    }
}

impl ZedLspSupport for ZedOxstyleLsp {
    fn get_package_name(&self) -> &'static str {
        "oxstyle"
    }

    fn get_package_cli_relative_path(&self) -> &'static str {
        "src-js/cli.js"
    }

    fn language_server_command(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;
        debug!("Oxstyle language_server_command LspSettings: {settings:?}");
        let binary = settings.binary.as_ref();
        let arguments = binary.and_then(|binary| binary.arguments.clone());
        let env = normalize_env(binary.and_then(|binary| binary.env.clone()));

        if let Some(path) =
            binary.and_then(|binary| binary.path.clone()).filter(|path| !path.trim().is_empty())
        {
            return Ok(Command { command: path, args: default_arguments(arguments), env });
        }

        if let Some(path) = self.get_workspace_cli_path(worktree)? {
            debug!("Found oxstyle package in worktree at path {path:?}");
            return self.node_command(&path, default_arguments(arguments), env);
        }

        if let Some(path) = worktree.which(self.get_package_name()) {
            debug!("Found oxstyle executable on worktree PATH at path {path:?}");
            return Ok(Command { command: path, args: default_arguments(arguments), env });
        }

        self.update_extension_language_server_if_outdated(language_server_id)?;
        let path = self.get_extension_installed_cli_path()?;
        debug!("Using extension-installed oxstyle at path {path:?}");
        self.node_command(&path, default_arguments(arguments), env)
    }

    fn language_server_initialization_options(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;
        debug!("Oxstyle language_server_initialization_options LspSettings: {settings:?}");
        Ok(settings.initialization_options)
    }

    fn language_server_workspace_configuration(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;
        debug!("Oxstyle language_server_workspace_configuration LspSettings: {settings:?}");
        Ok(settings.settings)
    }
}
