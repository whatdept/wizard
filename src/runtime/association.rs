use bevy::prelude::*;

#[cfg(windows)]
use std::io;

#[cfg(windows)]
use winreg::enums::HKEY_CURRENT_USER;
#[cfg(windows)]
use winreg::RegKey;

#[cfg(windows)]
const PROG_ID: &str = "Wizard.blend";

#[cfg(windows)]
pub fn register_blend_association() {
    let result = register().map_err(|error| error.to_string());
    match result {
        Ok(()) => info!("Registered Wizard as a .blend file handler"),
        Err(error) => warn!("Could not register .blend file association: {error}"),
    }
}

#[cfg(not(windows))]
pub fn register_blend_association() {}

#[cfg(windows)]
pub fn register_startup_autoupdate() {
    let result = register_startup_run_entry().map_err(|error| error.to_string());
    match result {
        Ok(()) => info!("Registered Wizard Blender auto-update to run at startup"),
        Err(error) => warn!("Could not register startup auto-update: {error}"),
    }
}

#[cfg(not(windows))]
pub fn register_startup_autoupdate() {}

#[cfg(windows)]
fn register_startup_run_entry() -> io::Result<()> {
    let executable = std::env::current_exe()?;
    let command = format!("\"{}\" --autoupdate", executable.display());

    let run_key_path = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    let (run_key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(run_key_path)?;
    run_key.set_value("WizardBlenderAutoUpdate", &command)?;

    Ok(())
}
#[cfg(windows)]
fn register() -> io::Result<()> {
    let executable = std::env::current_exe()?;
    let command = format!("\"{}\" \"%1\"", executable.display());

    let classes = RegKey::predef(HKEY_CURRENT_USER);

    let (prog_id, _) = classes.create_subkey(format!("Software\\Classes\\{PROG_ID}"))?;
    prog_id.set_value("", &"Wizard")?;

    let (open_command, _) = classes.create_subkey(format!("Software\\Classes\\{PROG_ID}\\shell\\open\\command"))?;
    open_command.set_value("", &command)?;

    let (application, _) = classes.create_subkey("Software\\Classes\\Applications\\wizard.exe\\shell\\open\\command")?;
    application.set_value("", &command)?;

    let (open_with, _) = classes.create_subkey("Software\\Classes\\.blend\\OpenWithProgids")?;
    open_with.set_value(PROG_ID, &String::new())?;

    Ok(())
}
