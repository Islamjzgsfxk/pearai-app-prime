// Licensed under the MIT License. See LICENSE.txt in the project root.
// Build with rustc on Windows and place the executable in the development build root.

#![windows_subsystem = "windows"]

use std::env;
use std::path::Path;
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    match launch() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            show_error(&error);
            ExitCode::FAILURE
        }
    }
}

fn launch() -> Result<(), String> {
    let executable = env::current_exe().map_err(|error| error.to_string())?;
    let root = executable.parent().ok_or("Cannot find the application folder")?;
    let electron = root.join(".build/electron/PearAI.exe");
    let extension_root = root.join(".build/preview/packaged-profile/extensions");
    let pear = extension_root.join("pearai.pearai-1.7.2");
    let roo = extension_root.join("pearai.pearai-roo-cline-3.10.2");

    for path in [&electron, &root.join("out/main.js"), &pear, &roo] {
        if !path.exists() {
            return Err(format!("Required test build component is missing:\n{}", path.display()));
        }
    }

    let profile = root.join(".build/preview/launcher-profile");
    let mut command = Command::new(electron);
    command
        .current_dir(root)
        .env("VSCODE_DEV", "1")
        .env("NODE_ENV", "development")
        .env_remove("ELECTRON_RUN_AS_NODE")
        .arg(root)
        .arg(path_argument("--user-data-dir=", &profile))
        .arg(path_argument("--extensions-dir=", &profile.join("extensions")))
        .arg(path_argument("--extensionDevelopmentPath=", &pear))
        .arg(path_argument("--extensionDevelopmentPath=", &roo))
        .args(env::args_os().skip(1));
    command.spawn().map_err(|error| format!("Cannot launch PearAI: {error}"))?;
    Ok(())
}

fn path_argument(prefix: &str, path: &Path) -> std::ffi::OsString {
    let mut value = std::ffi::OsString::from(prefix);
    value.push(path);
    value
}

fn show_error(message: &str) {
    use std::os::windows::ffi::OsStrExt;
    use std::ffi::OsStr;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    let text: Vec<u16> = OsStr::new(message).encode_wide().chain(Some(0)).collect();
    let caption: Vec<u16> = OsStr::new("PearAI test build").encode_wide().chain(Some(0)).collect();
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10); }
}
