use std::path::PathBuf;

// GLFW Super is Command on macOS. Keep the Ctrl shortcuts as well.
pub(crate) fn edit_flags(flags: u32) -> u32 {
    if cfg!(target_os = "macos") && flags & 8 != 0 {
        flags | 2
    } else {
        flags
    }
}

pub fn downloads() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    #[cfg(target_os = "linux")]
    {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".config"));
        if let Ok(dirs) = std::fs::read_to_string(config.join("user-dirs.dirs")) {
            return linux_downloads(&home, &dirs);
        }
    }
    Some(home.join("Downloads"))
}

#[cfg(any(target_os = "linux", test))]
fn linux_downloads(home: &std::path::Path, dirs: &str) -> Option<PathBuf> {
    let Some(value) = dirs.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == "XDG_DOWNLOAD_DIR").then(|| value.trim())
    }) else {
        return Some(home.join("Downloads"));
    };
    // Read the quoted path as data. XDG uses the home directory to disable a folder.
    let value = value.strip_prefix('"')?.strip_suffix('"')?;
    let path = match value.strip_prefix("$HOME/") {
        Some(relative) => home.join(relative),
        None if value.starts_with('/') => PathBuf::from(value),
        _ => return None,
    };
    (path != home && path.parent().is_some()).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downloads_respect_xdg() {
        let home = std::path::Path::new("/users/test");
        let get = |s: &str| linux_downloads(home, s);
        assert_eq!(get(""), Some(home.join("Downloads")));
        assert_eq!(
            get("XDG_DOWNLOAD_DIR=\"$HOME/Mes téléchargements\""),
            Some(home.join("Mes téléchargements"))
        );
        assert_eq!(
            get("XDG_DOWNLOAD_DIR = \"/mnt/data\""),
            Some("/mnt/data".into())
        );
        for path in ["$HOME/", "/users/test", "/", "$OTHER/inputs", "relative"] {
            assert_eq!(get(&format!("XDG_DOWNLOAD_DIR=\"{path}\"")), None);
        }
    }

    #[test]
    fn command_is_an_edit_modifier_only_on_mac() {
        assert_eq!(
            edit_flags(9),
            if cfg!(target_os = "macos") { 11 } else { 9 }
        );
        assert_eq!(edit_flags(3), 3);
    }
}
