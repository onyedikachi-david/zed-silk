//! Starts Silk's language server, `silk lsp`, for Silk files in Zed.
//!
//! The extension runs the `silk` tool on the worktree's PATH. Because Zed starts language
//! servers with the worktree root as their working directory, `silk lsp` serves with the Silk
//! version the project pins in `silk.toml`, downloading that version on first use.
//!
//! The shell environment is merged in on purpose: Zed launched from the macOS Dock inherits a
//! minimal PATH, so `~/.silk/bin/silk` is otherwise invisible. Users can override the binary,
//! arguments and environment under `lsp.silk.binary`, and turn off automatic toolchain
//! installation with `lsp.silk.settings.auto_install`.

use std::collections::BTreeMap;
use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

struct SilkExtension;

impl zed::Extension for SilkExtension {
    fn new() -> Self {
        SilkExtension
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;
        server_command(settings, worktree.shell_env(), || worktree.which("silk"))
    }
}

/// Resolves the server command without touching Zed APIs, so the settings precedence can be
/// tested on the host: `auto_install` beats `binary.env`, which beats the shell environment,
/// which beats the default of installing missing toolchains.
fn server_command(
    settings: LspSettings,
    shell_env: Vec<(String, String)>,
    find_silk: impl FnOnce() -> Option<String>,
) -> Result<zed::Command> {
    let auto_install = settings
        .settings
        .as_ref()
        .and_then(|settings| settings.get("auto_install"))
        .map(|value| {
            value
                .as_bool()
                .ok_or_else(|| "lsp.silk.settings.auto_install must be a boolean".to_string())
        })
        .transpose()?;

    let binary = settings.binary;
    let configured_path = binary.as_ref().and_then(|binary| binary.path.clone());
    let arguments = binary
        .as_ref()
        .and_then(|binary| binary.arguments.clone())
        .unwrap_or_else(|| vec!["lsp".to_string()]);

    let mut env: BTreeMap<String, String> = shell_env.into_iter().collect();
    if let Some(extra) = binary.and_then(|binary| binary.env) {
        env.extend(extra);
    }
    match auto_install {
        Some(enabled) => {
            env.insert(
                "SILK_AUTO_INSTALL".to_string(),
                if enabled { "1" } else { "0" }.to_string(),
            );
        }
        None => {
            env.entry("SILK_AUTO_INSTALL".to_string())
                .or_insert_with(|| "1".to_string());
        }
    }

    let command = match configured_path {
        Some(path) => path,
        None => find_silk().ok_or_else(|| {
            "silk was not found on PATH. Install Silk (https://silklang.org) or set \
             lsp.silk.binary.path in your Zed settings."
                .to_string()
        })?,
    };

    Ok(zed::Command {
        command,
        args: arguments,
        env: env.into_iter().collect(),
    })
}

zed::register_extension!(SilkExtension);

#[cfg(test)]
mod tests {
    use super::*;
    use zed::settings::CommandSettings;

    #[test]
    fn default_launcher_installs_missing_toolchains() {
        let command =
            server_command(LspSettings::default(), vec![], || Some("/bin/silk".into())).unwrap();
        assert_eq!(command.command, "/bin/silk");
        assert_eq!(command.args, ["lsp"]);
        assert!(command
            .env
            .contains(&("SILK_AUTO_INSTALL".into(), "1".into())));
    }

    #[test]
    fn shell_can_disable_automatic_installation() {
        let command = server_command(
            LspSettings::default(),
            vec![("SILK_AUTO_INSTALL".into(), "0".into())],
            || Some("/bin/silk".into()),
        )
        .unwrap();
        assert_eq!(command.env, [("SILK_AUTO_INSTALL".into(), "0".into())]);
    }

    #[test]
    fn custom_binary_bypasses_path_lookup_and_settings_override_shell() {
        let binary = CommandSettings {
            path: Some("/custom/silkc".into()),
            arguments: Some(vec!["lsp".into(), "--custom-argument".into()]),
            env: Some([("SILK_AUTO_INSTALL".into(), "0".into())].into()),
        };
        let command = server_command(
            LspSettings {
                binary: Some(binary),
                ..Default::default()
            },
            vec![
                ("SILK_AUTO_INSTALL".into(), "1".into()),
                ("SILK_HOME".into(), "/custom/home".into()),
            ],
            || panic!("a custom binary must work without silk on PATH"),
        )
        .unwrap();
        assert_eq!(command.command, "/custom/silkc");
        assert_eq!(command.args, ["lsp", "--custom-argument"]);
        assert_eq!(
            command.env,
            [
                ("SILK_AUTO_INSTALL".into(), "0".into()),
                ("SILK_HOME".into(), "/custom/home".into()),
            ]
        );
    }

    #[test]
    fn auto_install_setting_overrides_binary_and_shell_environment() {
        for enabled in [false, true] {
            let opposite = if enabled { "0" } else { "1" };
            let settings = zed::serde_json::from_value(zed::serde_json::json!({
                "settings": { "auto_install": enabled },
                "binary": { "env": { "SILK_AUTO_INSTALL": opposite } }
            }))
            .unwrap();
            let command = server_command(
                settings,
                vec![("SILK_AUTO_INSTALL".into(), opposite.into())],
                || Some("/bin/silk".into()),
            )
            .unwrap();
            assert_eq!(
                command.env,
                [(
                    "SILK_AUTO_INSTALL".into(),
                    if enabled { "1" } else { "0" }.into()
                )]
            );
        }
    }

    #[test]
    fn invalid_auto_install_setting_is_reported_instead_of_enabling_downloads() {
        let settings = zed::serde_json::from_value(zed::serde_json::json!({
            "settings": { "auto_install": "false" }
        }))
        .unwrap();
        let error = server_command(settings, vec![], || Some("/bin/silk".into())).unwrap_err();
        assert_eq!(error, "lsp.silk.settings.auto_install must be a boolean");
    }

    #[test]
    fn missing_silk_names_the_setting_that_fixes_it() {
        let error = server_command(LspSettings::default(), vec![], || None).unwrap_err();
        assert!(error.contains("lsp.silk.binary.path"), "{error}");
    }
}
