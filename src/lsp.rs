use log::debug;
use std::env;
use std::path::{Path, PathBuf};
use zed_extension_api::serde_json::{Value, from_str};
use zed_extension_api::{
    Command, EnvVars, LanguageServerId, LanguageServerInstallationStatus, Result, Worktree,
    npm_install_package, npm_package_installed_version, npm_package_latest_version,
    set_language_server_installation_status,
};

pub const OXSTYLE_SERVER_ID: &str = "oxstyle";

pub trait ZedLspSupport: Send + Sync {
    fn get_package_name(&self) -> &'static str;

    fn get_package_cli_relative_path(&self) -> &'static str;

    fn get_workspace_cli_path(&self, worktree: &Worktree) -> Result<Option<PathBuf>> {
        // Reading files from node_modules doesn't seem to be possible now,
        // https://github.com/zed-industries/zed/issues/10760.
        // Instead read `package.json` to see whether the package is installed.
        let package_json =
            worktree.read_text_file("package.json").unwrap_or_else(|_| String::from("{}"));

        let package_json: Option<Value> = from_str(package_json.as_str()).ok();
        let package_name = self.get_package_name();
        if package_json
            .as_ref()
            .is_some_and(|package_json| package_exists(package_json, package_name))
        {
            let workspace_root_path = worktree.root_path();
            let workspace_root = Path::new(workspace_root_path.as_str());
            return Ok(Some(cli_path_from(
                workspace_root,
                package_name,
                self.get_package_cli_relative_path(),
            )));
        }

        Ok(None)
    }

    fn get_extension_installed_cli_path(&self) -> Result<PathBuf> {
        let current_dir = env::current_dir().map_err(|err| err.to_string())?;
        Ok(cli_path_from(
            &current_dir,
            self.get_package_name(),
            self.get_package_cli_relative_path(),
        ))
    }

    fn update_extension_language_server_if_outdated(
        &self,
        language_server_id: &LanguageServerId,
    ) -> Result<()> {
        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let package_name = self.get_package_name();
        let current_version = npm_package_installed_version(package_name)?;
        let latest_version = npm_package_latest_version(package_name)?;
        debug!(
            "Package {package_name:?} versions - Current: {current_version:?}, Latest: {latest_version:?}",
        );
        if current_version.is_some_and(|version| version == latest_version) {
            set_language_server_installation_status(
                language_server_id,
                &LanguageServerInstallationStatus::None,
            );
            return Ok(());
        }

        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::Downloading,
        );
        npm_install_package(package_name, &latest_version)?;
        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::None,
        );
        Ok(())
    }

    fn language_server_command(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command>;

    fn language_server_initialization_options(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>>;

    fn language_server_workspace_configuration(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>>;
}

pub fn package_exists(package_json: &Value, package_name: &str) -> bool {
    !package_json["dependencies"][package_name].is_null()
        || !package_json["devDependencies"][package_name].is_null()
}

pub fn cli_path_from(root: &Path, package_name: &str, cli_relative_path: &str) -> PathBuf {
    root.join("node_modules").join(package_name).join(cli_relative_path)
}

pub fn arguments_with_lsp(mut arguments: Vec<String>) -> Vec<String> {
    if !arguments.iter().any(|argument| argument == "--lsp") {
        arguments.insert(0, "--lsp".to_owned());
    }
    arguments
}

pub fn default_arguments(arguments: Option<Vec<String>>) -> Vec<String> {
    match arguments {
        Some(arguments) if !arguments.is_empty() => arguments_with_lsp(arguments),
        _ => vec!["--lsp".to_owned()],
    }
}

#[expect(clippy::disallowed_types, reason = "HashMap comes from Zed API")]
pub fn normalize_env(env_map: Option<std::collections::HashMap<String, String>>) -> EnvVars {
    let mut env: Vec<(String, String)> = env_map.unwrap_or_default().into_iter().collect();
    env.sort_by(|left, right| left.0.cmp(&right.0));
    env.into_iter().collect()
}
