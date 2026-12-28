use winreg::enums::*;
use winreg::RegKey;

const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP_VALUE_NAME: &str = "AetherEngine";

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(RUN_SUBKEY)
        .map_err(|e| format!("Failed to open registry Run key: {e}"))?;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to resolve executable path: {e}"))?;
        let command = format!("\"{}\" --minimized", exe.display());
        key.set_value(APP_VALUE_NAME, &command)
            .map_err(|e| format!("Failed to enable autostart: {e}"))?;
    } else {
        let _ = key.delete_value(APP_VALUE_NAME);
    }

    Ok(())
}

pub fn is_autostart_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey(RUN_SUBKEY) {
        Ok(key) => key.get_value::<String, _>(APP_VALUE_NAME).is_ok(),
        Err(_) => false,
    }
}
