//! AppleScript, que `osascript` compile et exécute.

use super::{App, Refusal};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::NSString;
use std::process::Command;

/// Le même pour toutes les versions du logiciel.
fn identifier(app: App) -> &'static str {
    match app {
        App::Illustrator => "com.adobe.illustrator",
        App::Photoshop => "com.adobe.Photoshop",
    }
}

pub fn is_installed(app: App) -> bool {
    let identifier = NSString::from_str(identifier(app));
    NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&identifier)
        .is_some()
}

/// Le démarrage peut dépasser les deux minutes qu'AppleScript accorde.
fn order(identifier: &str) -> String {
    format!(
        "on run {{colorstepsCode}}
    with timeout of 600 seconds
        tell application id \"{identifier}\"
            activate
            return do javascript colorstepsCode
        end tell
    end timeout
end run"
    )
}

pub fn run(app: App, script: &str) -> Result<String, Refusal> {
    let answer = Command::new("/usr/bin/osascript")
        .args(["-e", &order(identifier(app)), script])
        .output()?;
    if answer.status.success() {
        return Ok(String::from_utf8_lossy(&answer.stdout).into_owned());
    }
    let problem = String::from_utf8_lossy(&answer.stderr);
    // errAEEventNotPermitted
    if problem.contains("(-1743)") {
        return Err(Refusal::Forbidden);
    }
    Err(anyhow::anyhow!("{}", problem.trim()).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Safari connaît le même ordre, et tous les Mac ont Safari.
    #[test]
    fn the_order_compiles() {
        let folder = tempfile::tempdir().unwrap();
        let answer = Command::new("/usr/bin/osacompile")
            .args(["-e", &order("com.apple.Safari"), "-o"])
            .arg(folder.path().join("order.scpt"))
            .output()
            .unwrap();
        assert!(answer.status.success(), "{answer:?}");
    }
}
