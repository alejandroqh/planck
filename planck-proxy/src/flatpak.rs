//! Inside a Flatpak the programs the user names (their shell, language
//! servers) are on the host, not in the sandbox, so they are started there
//! with `flatpak-spawn --host`. The working directory carries over; the
//! environment does not, so it is passed as `--env` arguments.

use std::{collections::HashMap, path::Path, process::Command};

pub const SPAWN: &str = "flatpak-spawn";

pub fn in_flatpak() -> bool {
    Path::new("/.flatpak-info").exists()
}

/// The `flatpak-spawn` arguments that run `program` on the host.
// shortcut: host programs get the desktop session's environment, not the login
// shell's, so a PATH set only in a shell profile is missed; run them through
// the host login shell if language servers go missing.
pub fn host_args(
    program: &str,
    args: &[String],
    env: &HashMap<String, String>,
) -> Vec<String> {
    // --watch-bus: the host process ends with Planck, even if flatpak-spawn is killed
    let mut out = vec!["--host".to_string(), "--watch-bus".to_string()];
    out.extend(env.iter().map(|(k, v)| format!("--env={k}={v}")));
    out.push(program.to_string());
    out.extend_from_slice(args);
    out
}

/// The user's shell on the host; `$SHELL` in the sandbox is always /bin/sh.
pub fn host_shell() -> String {
    Command::new(SPAWN)
        .args(["--host", "printenv", "SHELL"])
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|shell| shell.trim().to_string())
        .filter(|shell| !shell.is_empty())
        .unwrap_or_else(|| "/bin/sh".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_args_put_env_before_the_program() {
        let env = HashMap::from([("A".to_string(), "b c".to_string())]);
        assert_eq!(
            host_args("zsh", &["-i".to_string()], &env),
            ["--host", "--watch-bus", "--env=A=b c", "zsh", "-i"]
        );
    }
}
