use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::AppHandle;
use tokio::process::Command;

use crate::config::LauncherConfig;
use crate::util;

const RUNTIME_VERSION: &str = "21";

fn java_binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "java.exe"
    } else {
        "java"
    }
}

fn parse_major(text: &str) -> Option<u32> {
    let start = text.find('"')?;
    let rest = &text[start + 1..];
    let end = rest.find('"')?;
    let version = &rest[..end];
    let mut parts = version.split('.');
    let first = parts.next()?;
    if first == "1" {
        parts.next()?.parse().ok()
    } else {
        first.parse().ok()
    }
}

async fn java_major(path: &Path) -> Option<u32> {
    let output = tokio::time::timeout(
        Duration::from_secs(20),
        Command::new(path).arg("-version").output(),
    )
    .await
    .ok()?
    .ok()?;

    let mut text = String::from_utf8_lossy(&output.stderr).to_string();
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    parse_major(&text)
}

async fn is_suitable(path: &Path) -> bool {
    matches!(java_major(path).await, Some(major) if major >= 21)
}

pub fn find_java_exe(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            let is_java = path
                .file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case(java_binary_name()))
                .unwrap_or(false);
            if is_java {
                return Some(path);
            }
        } else if path.is_dir() {
            if let Some(found) = find_java_exe(&path) {
                return Some(found);
            }
        }
    }
    None
}

async fn scan_homes(bases: &[PathBuf]) -> Option<PathBuf> {
    for base in bases {
        let Ok(entries) = std::fs::read_dir(base) else {
            continue;
        };
        for entry in entries.flatten() {
            let candidate = entry.path().join("bin").join(java_binary_name());
            if candidate.is_file() && is_suitable(&candidate).await {
                return Some(candidate);
            }
        }
    }
    None
}

fn platform_java_bases() -> Vec<PathBuf> {
    if cfg!(target_os = "windows") {
        let mut bases = vec![
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
            PathBuf::from(r"C:\Program Files\Java"),
            PathBuf::from(r"C:\Program Files\Microsoft"),
        ];
        if let Some(local) = dirs::data_local_dir() {
            bases.push(local.join("Programs").join("Eclipse Adoptium"));
        }
        bases
    } else {
        // Arch Linux /usr/lib/jvm/java-21-openjdk, diğer dağıtımlar ve /opt kurulumları.
        vec![
            PathBuf::from("/usr/lib/jvm"),
            PathBuf::from("/usr/lib64/jvm"),
            PathBuf::from("/usr/java"),
            PathBuf::from("/opt"),
        ]
    }
}

fn adoptium_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

fn adoptium_arch() -> &'static str {
    if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x64"
    }
}

pub async fn ensure_java(
    app: &AppHandle,
    client: &reqwest::Client,
    config: &LauncherConfig,
) -> Result<PathBuf, String> {
    if !config.java_path.trim().is_empty() {
        let configured = PathBuf::from(config.java_path.trim());
        let path = if configured.is_dir() {
            configured.join("bin").join(java_binary_name())
        } else {
            configured
        };
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!("Ayarlardaki Java yolu bulunamadı: {}", path.display()));
    }

    if let Ok(home) = std::env::var("JAVA_HOME") {
        let candidate = Path::new(&home).join("bin").join(java_binary_name());
        if candidate.is_file() && is_suitable(&candidate).await {
            return Ok(candidate);
        }
    }

    let runtime = util::runtime_dir().join(format!("jre{RUNTIME_VERSION}"));
    if let Some(java) = find_java_exe(&runtime) {
        if is_suitable(&java).await {
            return Ok(java);
        }
    }

    let finder = if cfg!(target_os = "windows") {
        "where"
    } else {
        "which"
    };
    if let Ok(output) = Command::new(finder).arg("java").output().await {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let candidate = PathBuf::from(line.trim());
            if candidate.is_file() && is_suitable(&candidate).await {
                return Ok(candidate);
            }
        }
    }

    if let Some(java) = scan_homes(&platform_java_bases()).await {
        return Ok(java);
    }

    // Uygun Java yok: Temurin JRE 21 indir.
    util::emit_log(
        app,
        "[java] Sistemde Java 21 bulunamadı. Temurin JRE 21 indiriliyor...",
    );
    util::emit_progress(app, "java", 0, 0, "Java 21 indiriliyor...");

    let runtime_dir = util::runtime_dir();
    util::ensure_dir(&runtime_dir)?;
    let (archive_name, extension) = if cfg!(target_os = "windows") {
        ("temurin21.zip", "zip")
    } else {
        ("temurin21.tar.gz", "tar.gz")
    };
    let archive_path = runtime_dir.join(archive_name);
    let url = format!(
        "https://api.adoptium.net/v3/binary/latest/{RUNTIME_VERSION}/ga/{}/{}/jre/hotspot/normal/eclipse",
        adoptium_platform(),
        adoptium_arch()
    );

    util::download(
        client,
        &url,
        &archive_path,
        app,
        "java",
        "Java 21 çalışma zamanı",
    )
    .await?;

    let extract_dir = runtime_dir.join("jre21");
    if extract_dir.exists() {
        let _ = std::fs::remove_dir_all(&extract_dir);
    }
    util::emit_progress(app, "java", 0, 0, "Java arşivi çıkarılıyor...");
    if extension == "zip" {
        util::extract_zip(&archive_path, &extract_dir).await?;
    } else {
        util::extract_tar_gz(&archive_path, &extract_dir).await?;
    }
    let _ = std::fs::remove_file(&archive_path);

    let java = find_java_exe(&extract_dir).ok_or_else(|| {
        format!(
            "Java indirildi ancak {} bulunamadı.",
            java_binary_name()
        )
    })?;
    if !is_suitable(&java).await {
        return Err("İndirilen Java sürümü uygun değil (21 gerekli).".to_string());
    }
    util::emit_log(app, format!("[java] Java hazır: {}", java.display()));
    Ok(java)
}
