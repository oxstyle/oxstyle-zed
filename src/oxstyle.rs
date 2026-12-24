mod lsp;
mod server;

use crate::lsp::{OXSTYLE_SERVER_ID, ZedLspSupport};
use crate::server::ZedOxstyleLsp;
use log::Level;
use simple_logger::init_with_level;
use zed_extension_api::serde_json::Value;
use zed_extension_api::{
    Command, Extension, LanguageServerId, Result, Worktree, register_extension,
};

struct OxstyleExtension {
    lsp: ZedOxstyleLsp,
}

impl Extension for OxstyleExtension {
    fn new() -> Self
    where
        Self: Sized,
    {
        let _ = init_with_level(Level::Debug);
        Self { lsp: ZedOxstyleLsp::new() }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        if language_server_id.as_ref() != OXSTYLE_SERVER_ID {
            return Err(format!("Unsupported language server id: {language_server_id:?}"));
        }
        self.lsp.language_server_command(language_server_id, worktree)
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        if language_server_id.as_ref() != OXSTYLE_SERVER_ID {
            return Err(format!("Unsupported language server id: {language_server_id:?}"));
        }
        self.lsp.language_server_initialization_options(language_server_id, worktree)
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        if language_server_id.as_ref() != OXSTYLE_SERVER_ID {
            return Err(format!("Unsupported language server id: {language_server_id:?}"));
        }
        self.lsp.language_server_workspace_configuration(language_server_id, worktree)
    }
}

register_extension!(OxstyleExtension);

#[cfg(test)]
mod tests {
    use crate::lsp::{arguments_with_lsp, cli_path_from, default_arguments, package_exists};
    use std::path::{Path, PathBuf};
    use zed_extension_api::serde_json::from_str;

    #[test]
    fn package_dependencies_are_detected() {
        let dependencies = from_str(r#"{"dependencies":{"oxstyle":"0.3.0"}}"#).unwrap();
        assert!(package_exists(&dependencies, "oxstyle"));

        let dev_dependencies = from_str(r#"{"devDependencies":{"oxstyle":"0.3.0"}}"#).unwrap();
        assert!(package_exists(&dev_dependencies, "oxstyle"));

        let missing = from_str(r#"{"dependencies":{"stylelint":"16.0.0"}}"#).unwrap();
        assert!(!package_exists(&missing, "oxstyle"));
    }

    #[test]
    fn package_cli_path_uses_the_node_modules_layout() {
        let root = Path::new("/project");
        let expected = PathBuf::from("/project")
            .join("node_modules")
            .join("oxstyle")
            .join("src-js")
            .join("cli.js");
        assert_eq!(cli_path_from(root, "oxstyle", "src-js/cli.js"), expected);
    }

    #[test]
    fn default_command_uses_lsp_args() {
        assert_eq!(default_arguments(None), vec!["--lsp".to_owned()]);
        assert_eq!(default_arguments(Some(Vec::new())), vec!["--lsp".to_owned()]);
    }

    #[test]
    fn custom_command_args_keep_lsp_mode() {
        assert_eq!(
            default_arguments(Some(vec!["--config".to_owned(), "--lsp".to_owned(),])),
            vec!["--config".to_owned(), "--lsp".to_owned()]
        );
        assert_eq!(
            default_arguments(Some(vec!["--config".to_owned()])),
            vec!["--lsp".to_owned(), "--config".to_owned()]
        );
    }

    #[test]
    fn arguments_with_lsp_inserts_missing_flag_once() {
        assert_eq!(arguments_with_lsp(vec!["--lsp".to_owned()]), vec!["--lsp".to_owned()]);
        let arguments = arguments_with_lsp(vec!["--config".to_owned()]);
        assert_eq!(arguments, vec!["--lsp".to_owned(), "--config".to_owned()]);
        assert_eq!(arguments.iter().filter(|arg| *arg == "--lsp").count(), 1);
    }
}
