use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/Younsko/kama-hunt/releases/latest";

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub download_url: String,
    pub asset_name: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

pub fn expected_asset_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "kama-hunt-windows-x64.exe"
    } else {
        "kama-hunt-linux-x64"
    }
}

/// Parses `"v0.4.0"` or `"0.4.0"` into `(major, minor, patch)`.
pub fn parse_semver(tag: &str) -> Option<(u64, u64, u64)> {
    let clean = tag.trim().trim_start_matches('v').trim_start_matches('V');
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(remote_tag: &str, current: &str) -> bool {
    match (parse_semver(remote_tag), parse_semver(current)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

pub fn check_latest_release(agent: &ureq::Agent) -> Result<Option<UpdateInfo>, String> {
    let resp = agent
        .get(GITHUB_LATEST_RELEASE_URL)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Vérif MAJ impossible : {}", e))?;

    let body = resp
        .into_string()
        .map_err(|e| format!("Lecture réponse GitHub : {}", e))?;

    let release: GithubRelease =
        serde_json::from_str(&body).map_err(|e| format!("JSON GitHub invalide : {}", e))?;

    if !is_newer_version(&release.tag_name, CURRENT_VERSION) {
        return Ok(None);
    }

    let target_name = expected_asset_name();
    let asset = release
        .assets
        .into_iter()
        .find(|a| a.name == target_name)
        .ok_or_else(|| format!("Binaire {} absent de la release {}", target_name, release.tag_name))?;

    Ok(Some(UpdateInfo {
        version: release.tag_name,
        download_url: asset.browser_download_url,
        asset_name: asset.name,
    }))
}

pub fn download_and_install_update(
    agent: &ureq::Agent,
    info: &UpdateInfo,
) -> Result<PathBuf, String> {
    let current_exe = env::current_exe()
        .map_err(|e| format!("Chemin exécutable introuvable : {}", e))?;
    let parent = current_exe
        .parent()
        .ok_or_else(|| "Dossier parent introuvable".to_string())?;

    let staged_path = parent.join(format!("{}.update.tmp", info.asset_name));

    let resp = agent
        .get(&info.download_url)
        .set("Accept", "application/octet-stream")
        .call()
        .map_err(|e| format!("Téléchargement échoué : {}", e))?;

    let mut reader = resp.into_reader();
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut reader, &mut bytes)
        .map_err(|e| format!("Erreur écriture téléchargement : {}", e))?;

    if bytes.len() < 100_000 {
        return Err("Fichier téléchargé invalide (trop petit)".to_string());
    }

    fs::write(&staged_path, &bytes)
        .map_err(|e| format!("Impossible d'écrire la mise à jour : {}", e))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&staged_path, fs::Permissions::from_mode(0o755));
        let backup = parent.join(format!("{}.old", info.asset_name));
        let _ = fs::remove_file(&backup);
        let _ = fs::rename(&current_exe, &backup);
        fs::rename(&staged_path, &current_exe)
            .map_err(|e| format!("Remplacement binaire échoué : {}", e))?;
        let _ = Command::new(&current_exe).spawn();
        return Ok(current_exe);
    }

    #[cfg(windows)]
    {
        // Windows locks running .exe for overwrite/delete, but allows renaming or swapping via a short cmd script.
        let pid = std::process::id();
        let bat_path = parent.join("kamahunt_update.bat");
        let cur_str = current_exe.to_string_lossy();
        let new_str = staged_path.to_string_lossy();
        let script = format!(
            "@echo off\r\n:wait\r\ntasklist /FI \"PID eq {pid}\" 2>NUL | find /I \"{pid}\" >NUL\r\nif not errorlevel 1 (\r\n  timeout /t 1 /nobreak >nul\r\n  goto wait\r\n)\r\nmove /Y \"{new_str}\" \"{cur_str}\" >nul\r\nstart \"\" \"{cur_str}\"\r\ndel \"%~f0\"\r\n"
        );
        fs::write(&bat_path, script)
            .map_err(|e| format!("Création script MAJ échouée : {}", e))?;

        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        Command::new("cmd")
            .args(["/C", &bat_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Lancement script MAJ échoué : {}", e))?;

        return Ok(current_exe);
    }

    #[allow(unreachable_code)]
    Ok(current_exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("v0.4.0", "0.3.0"));
        assert!(is_newer_version("v1.0.0", "0.9.9"));
        assert!(!is_newer_version("v0.3.0", "0.3.0"));
        assert!(!is_newer_version("v0.2.5", "0.3.0"));
    }
}
