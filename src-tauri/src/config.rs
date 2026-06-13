use std::path::PathBuf;

pub fn load_dotenv() {
    for path in dotenv_paths() {
        if path.is_file() {
            let _ = dotenvy::from_path(&path);
        }
    }
}

/// True when `.env` sets `DEV_MODE=true` (enables dev-only API actions in the UI).
pub fn is_dev_mode() -> bool {
    load_dotenv();
    std::env::var("DEV_MODE")
        .map(|v| {
            matches!(
                v.trim().to_lowercase().as_str(),
                "true" | "1" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

pub fn dotenv_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        paths.push(cwd.join(".env"));
        paths.push(cwd.join("..").join(".env"));
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    paths.push(manifest.join(".env"));
    paths.push(manifest.join("..").join(".env"));
    paths
}
