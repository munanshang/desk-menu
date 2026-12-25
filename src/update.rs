//! GitHub Release 自动更新：直连与国内镜像多路线、SHA-256 校验、独立进程替换自身。

use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

const REPO: &str = "munanshang/desk-menu";
const APP_ASSET: &str = "desk-menu.exe";
const API_LATEST: &str = "https://api.github.com/repos/munanshang/desk-menu/releases/latest";

/// Release API 路线：优先使用可代理 API 的国内镜像，直连作为回退。
const METADATA_ROUTES: &[(&str, &str)] = &[
    ("gh-proxy", "https://gh-proxy.com/"),
    ("GitHub 直连", ""),
    ("ghfast", "https://ghfast.top/"),
];

/// Release 资产下载路线：按顺序尝试，任一成功且校验通过即停止。
const DOWNLOAD_ROUTES: &[(&str, &str)] = &[
    ("gh-proxy", "https://gh-proxy.com/"),
    ("ghproxy.net", "https://ghproxy.net/"),
    ("GitHub 直连", ""),
    ("ghfast", "https://ghfast.top/"),
];

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: Version,
    pub tag: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    Checking,
    UpToDate,
    Available {
        release: ReleaseInfo,
        route: String,
    },
    Progress {
        release: ReleaseInfo,
        route: String,
        downloaded: u64,
    },
    Ready {
        release: ReleaseInfo,
        path: PathBuf,
        route: String,
    },
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum UpdatePhase {
    Idle,
    Checking,
    UpToDate,
    Downloading {
        release: ReleaseInfo,
        route: String,
        downloaded: u64,
    },
    Ready {
        release: ReleaseInfo,
        path: PathBuf,
        route: String,
    },
    Failed(String),
}

impl Default for UpdatePhase {
    fn default() -> Self {
        Self::Idle
    }
}

#[derive(Debug, Deserialize)]
struct ApiRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Debug, Deserialize)]
struct ApiAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

fn network_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(30))
        .timeout_write(Duration::from_secs(15))
        .redirects(8)
        .user_agent(concat!("DeskMenu/", env!("CARGO_PKG_VERSION")))
        .build()
}

fn current_version() -> Result<Version, String> {
    Version::parse(env!("CARGO_PKG_VERSION")).map_err(|err| format!("当前版本号无效：{err}"))
}

fn api_url(prefix: &str) -> String {
    format!("{prefix}{API_LATEST}")
}

fn asset_download_url(release: &ReleaseInfo, prefix: &str) -> String {
    format!(
        "{prefix}https://github.com/{REPO}/releases/download/{}/{}",
        release.tag, release.asset_name
    )
}

fn fetch_text(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let response = agent
        .get(url)
        .set("Accept", "application/vnd.github+json")
        .set("X-GitHub-Api-Version", "2022-11-28")
        .timeout(Duration::from_secs(12))
        .call()
        .map_err(|err| err.to_string())?;
    response.into_string().map_err(|err| err.to_string())
}

fn parse_release(json: &str, current: &Version) -> Result<Option<ReleaseInfo>, String> {
    let release: ApiRelease =
        serde_json::from_str(json).map_err(|err| format!("发布信息格式异常：{err}"))?;
    if release.draft || release.prerelease || release.tag_name.trim().is_empty() {
        return Ok(None);
    }
    let tag = release.tag_name.trim().to_string();
    let normalized = tag.trim_start_matches(['v', 'V']);
    let version = Version::parse(normalized).map_err(|err| format!("发布版本号无效：{err}"))?;
    if version <= *current {
        return Ok(None);
    }

    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name.eq_ignore_ascii_case(APP_ASSET))
        .ok_or_else(|| format!("发布 {tag} 中没有 {APP_ASSET}"))?;
    let digest = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .map(|digest| digest.trim().to_lowercase())
        .filter(|digest| digest.len() == 64 && digest.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| format!("发布 {tag} 缺少有效的 SHA-256 摘要"))?;
    if asset.size == 0 {
        return Err(format!("发布 {tag} 的安装包大小为 0"));
    }
    Ok(Some(ReleaseInfo {
        version,
        tag,
        asset_name: asset.name.clone(),
        asset_size: asset.size,
        sha256: digest,
    }))
}

/// 依次查询官方 API 与镜像 API，返回第一个可用的新版本。
fn check_for_update() -> Result<Option<(ReleaseInfo, String)>, String> {
    let current = current_version()?;
    let agent = network_agent();
    let mut errors = Vec::new();
    for (name, prefix) in METADATA_ROUTES {
        let url = api_url(prefix);
        match fetch_text(&agent, &url).and_then(|json| parse_release(&json, &current)) {
            Ok(Some(release)) => return Ok(Some((release, (*name).to_string()))),
            Ok(None) => return Ok(None),
            Err(err) => errors.push(format!("{name}: {err}")),
        }
    }
    Err(format!("所有更新检查路线均不可用（{}）", errors.join("；")))
}

fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

fn to_hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(output, "{byte:02x}");
    }
    output
}

pub fn updates_dir() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA")
        .or_else(|_| std::env::var("APPDATA"))
        .ok()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .map(|base| base.join("DeskMenu").join("updates"))
}

fn hash_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|err| format!("无法读取文件：{err}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|err| format!("读取更新文件失败：{err}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(to_hex(hasher.finalize().as_slice()))
}

fn verify_file(path: &Path, release: &ReleaseInfo) -> Result<(), String> {
    let metadata = fs::metadata(path).map_err(|err| format!("文件不存在：{err}"))?;
    if metadata.len() != release.asset_size {
        return Err("文件大小不一致".to_string());
    }
    let digest = hash_file(path)?;
    if digest != release.sha256 {
        return Err("SHA-256 校验失败".to_string());
    }
    Ok(())
}

fn part_path(dest: &Path) -> PathBuf {
    let name = dest
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "desk-menu.exe".to_string());
    dest.with_file_name(format!(".{name}.{}.part", std::process::id()))
}

fn download_one(
    agent: &ureq::Agent,
    url: &str,
    route: &str,
    dest: &Path,
    release: &ReleaseInfo,
    tx: &Sender<UpdateEvent>,
) -> Result<(), String> {
    let overall_timeout = if route == "GitHub 直连" { 60 } else { 180 };
    let response = agent
        .get(url)
        .timeout(Duration::from_secs(overall_timeout))
        .call()
        .map_err(|err| err.to_string())?;
    if let Some(length) = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
    {
        if length != release.asset_size {
            return Err(format!(
                "镜像返回的大小不符（预期 {}，实际 {length}）",
                release.asset_size
            ));
        }
    }

    let part = part_path(dest);
    let mut file = File::create(&part).map_err(|err| format!("无法创建临时文件：{err}"))?;
    let mut reader = response.into_reader();
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut downloaded = 0u64;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|err| format!("下载中断：{err}"))?;
        if read == 0 {
            break;
        }
        downloaded += read as u64;
        if downloaded > release.asset_size {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err("下载内容超过预期大小".to_string());
        }
        if let Err(err) = file.write_all(&buffer[..read]) {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err(format!("写入更新文件失败：{err}"));
        }
        hasher.update(&buffer[..read]);
        let _ = tx.send(UpdateEvent::Progress {
            release: release.clone(),
            route: route.to_string(),
            downloaded,
        });
    }
    file.flush().map_err(|err| format!("写入更新文件失败：{err}"))?;
    drop(file);

    if downloaded != release.asset_size {
        let _ = fs::remove_file(&part);
        return Err(format!(
            "下载不完整（预期 {} 字节，实际 {downloaded} 字节）",
            release.asset_size
        ));
    }
    let digest = to_hex(hasher.finalize().as_slice());
    if digest != release.sha256 {
        let _ = fs::remove_file(&part);
        return Err("SHA-256 校验失败，已丢弃下载内容".to_string());
    }
    fs::rename(&part, dest).map_err(|err| {
        let _ = fs::remove_file(&part);
        format!("保存更新文件失败：{err}")
    })?;
    Ok(())
}

fn download_release(
    release: &ReleaseInfo,
    tx: &Sender<UpdateEvent>,
) -> Result<(PathBuf, String), String> {
    let dir = updates_dir().ok_or_else(|| "找不到本地更新目录".to_string())?;
    fs::create_dir_all(&dir).map_err(|err| format!("无法创建更新目录：{err}"))?;
    let dest = dir.join(format!("desk-menu-v{}.exe", release.version));
    if verify_file(&dest, release).is_ok() {
        return Ok((dest, "本地更新缓存".to_string()));
    }
    if dest.exists() {
        let _ = fs::remove_file(&dest);
    }

    let agent = network_agent();
    let mut errors = Vec::new();
    for (name, prefix) in DOWNLOAD_ROUTES {
        let url = asset_download_url(release, prefix);
        match download_one(&agent, &url, name, &dest, release, tx) {
            Ok(()) => return Ok((dest, (*name).to_string())),
            Err(err) => errors.push(format!("{name}: {err}")),
        }
    }
    Err(format!("所有更新镜像均下载失败（{}）", errors.join("；")))
}

/// 后台检查并自动下载新版本；成功后发送 `Ready`，不会擅自重启正在使用的窗口。
pub fn spawn_update_job(tx: Sender<UpdateEvent>) {
    let _ = std::thread::Builder::new()
        .name("desk-menu-update".to_string())
        .spawn(move || {
            let _ = tx.send(UpdateEvent::Checking);
            match check_for_update() {
                Ok(Some((release, route))) => {
                    let _ = tx.send(UpdateEvent::Available {
                        release: release.clone(),
                        route,
                    });
                    match download_release(&release, &tx) {
                        Ok((path, download_route)) => {
                            let _ = tx.send(UpdateEvent::Ready {
                                release,
                                path,
                                route: download_route,
                            });
                        }
                        Err(message) => {
                            let _ = tx.send(UpdateEvent::Failed(message));
                        }
                    }
                }
                Ok(None) => {
                    let _ = tx.send(UpdateEvent::UpToDate);
                }
                Err(message) => {
                    let _ = tx.send(UpdateEvent::Failed(message));
                }
            }
        });
}

fn apply_staged_update(payload: &Path, target: &Path) -> Result<Option<PathBuf>, String> {
    if !payload.is_file() {
        return Err("下载的更新文件不存在".to_string());
    }
    let target_name = target
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| APP_ASSET.to_string());
    let backup = target.with_file_name(format!("{target_name}.old-{}", std::process::id()));

    let mut backed_up = false;
    for attempt in 0..150 {
        if !target.exists() {
            break;
        }
        match fs::rename(target, &backup) {
            Ok(()) => {
                backed_up = true;
                break;
            }
            Err(err) if attempt == 149 => {
                return Err(format!("旧版本仍在占用，无法替换：{err}"));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }

    let staged = target.with_file_name(format!(".{target_name}.new-{}", std::process::id()));
    let replace_result = fs::copy(payload, &staged).and_then(|_| fs::rename(&staged, target));
    if let Err(err) = replace_result {
        let _ = fs::remove_file(&staged);
        if backed_up {
            let _ = fs::rename(&backup, target);
        }
        return Err(format!("替换应用程序失败：{err}"));
    }
    Ok(backed_up.then_some(backup))
}

/// 启动新版本副本作为独立更新助手，等待旧进程退出后替换主程序并重新启动。
pub fn launch_installer(payload: &Path) -> Result<(), String> {
    let target = std::env::current_exe().map_err(|err| format!("无法获取当前程序路径：{err}"))?;
    let dir = updates_dir().ok_or_else(|| "找不到本地更新目录".to_string())?;
    fs::create_dir_all(&dir).map_err(|err| format!("无法创建更新目录：{err}"))?;
    let helper = dir.join(format!("desk-menu-updater-{}.exe", std::process::id()));
    fs::copy(payload, &helper).map_err(|err| format!("无法准备更新助手：{err}"))?;
    let _ = fs::remove_file(dir.join("last-error.txt"));

    use std::os::windows::process::CommandExt;
    std::process::Command::new(&helper)
        .arg("--apply-update")
        .arg(payload)
        .arg(&target)
        .creation_flags(0x0800_0000)
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("无法启动更新助手：{err}"))
}

/// 由 `--apply-update <payload> <target>` 调用；成功或失败都会重新打开主程序。
pub fn run_update_helper(args: &[String]) -> i32 {
    let Some(payload) = args.first().map(PathBuf::from) else {
        return 2;
    };
    let Some(target) = args.get(1).map(PathBuf::from) else {
        return 2;
    };
    // 给旧窗口一点时间释放互斥/缓存；实际替换时还会重试等待文件解锁。
    std::thread::sleep(Duration::from_millis(450));
    let result = apply_staged_update(&payload, &target);
    if let Err(message) = &result {
        if let Some(dir) = updates_dir() {
            let _ = fs::create_dir_all(&dir);
            let _ = fs::write(dir.join("last-error.txt"), message);
        }
    }

    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new(&target)
        .creation_flags(0x0800_0000)
        .spawn();

    if let Ok(Some(backup)) = result {
        // 旧进程退出后即可删除备份；最多等待几秒。
        for _ in 0..50 {
            if fs::remove_file(&backup).is_ok() || !backup.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    0
}

/// 清理上次更新残留的助手、半成品和旧备份，不影响当前正在使用的主程序。
pub fn cleanup_stale_artifacts() {
    if let Some(dir) = updates_dir() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let is_helper = name.starts_with("desk-menu-updater-");
                let is_partial = name.ends_with(".part");
                if is_helper || is_partial {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }
    if let Ok(current) = std::env::current_exe() {
        if let Some(parent) = current.parent() {
            let prefix = format!(
                "{}.old-",
                current
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_else(|| APP_ASSET.to_string())
            );
            if let Ok(entries) = fs::read_dir(parent) {
                for entry in entries.flatten() {
                    if entry.file_name().to_string_lossy().starts_with(&prefix) {
                        let _ = fs::remove_file(entry.path());
                    }
                }
            }
        }
    }
}

pub fn consume_install_error() -> Option<String> {
    let path = updates_dir()?.join("last-error.txt");
    let message = fs::read_to_string(&path).ok();
    let _ = fs::remove_file(&path);
    message
}

pub fn current_version_text() -> String {
    app_version()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(version: &str, digest: &str) -> String {
        format!(
            r#"{{"tag_name":"v{version}","draft":false,"prerelease":false,"assets":[{{"name":"desk-menu.exe","size":42,"digest":"sha256:{digest}"}}]}}"#
        )
    }

    #[test]
    fn selects_newer_release_with_verified_asset() {
        let digest = "a".repeat(64);
        let current = Version::parse("0.2.0").unwrap();
        let release = parse_release(&sample("0.3.0", &digest), &current)
            .unwrap()
            .unwrap();
        assert_eq!(release.version, Version::parse("0.3.0").unwrap());
        assert_eq!(release.tag, "v0.3.0");
        assert_eq!(release.asset_size, 42);
        assert_eq!(release.sha256, digest);
    }

    #[test]
    fn ignores_current_and_older_releases() {
        let digest = "b".repeat(64);
        let current = Version::parse("0.2.0").unwrap();
        assert!(parse_release(&sample("0.2.0", &digest), &current)
            .unwrap()
            .is_none());
        assert!(parse_release(&sample("0.1.9", &digest), &current)
            .unwrap()
            .is_none());
    }

    #[test]
    fn rejects_release_without_checksum() {
        let current = Version::parse("0.2.0").unwrap();
        let json = r#"{"tag_name":"v0.3.0","assets":[{"name":"desk-menu.exe","size":42}]}"#;
        assert!(parse_release(json, &current).is_err());
    }

    #[test]
    fn checksum_verification_accepts_and_rejects_content() {
        let dir = std::env::temp_dir().join(format!("desk-menu-update-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("payload.bin");
        fs::write(&file, b"hello").unwrap();
        let release = ReleaseInfo {
            version: Version::parse("0.3.0").unwrap(),
            tag: "v0.3.0".to_string(),
            asset_name: APP_ASSET.to_string(),
            asset_size: 5,
            sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
                .to_string(),
        };
        assert!(verify_file(&file, &release).is_ok());
        fs::write(&file, b"HELLO").unwrap();
        assert!(verify_file(&file, &release).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn download_routes_include_official_and_multiple_mirrors() {
        let release = ReleaseInfo {
            version: Version::parse("0.3.0").unwrap(),
            tag: "v0.3.0".to_string(),
            asset_name: APP_ASSET.to_string(),
            asset_size: 42,
            sha256: "a".repeat(64),
        };
        let urls: Vec<String> = DOWNLOAD_ROUTES
            .iter()
            .map(|(_, prefix)| asset_download_url(&release, prefix))
            .collect();
        let official =
            "https://github.com/munanshang/desk-menu/releases/download/v0.3.0/desk-menu.exe";
        assert!(urls.iter().any(|url| url == official));
        assert_eq!(
            urls[0],
            format!("https://gh-proxy.com/{official}")
        );
        assert!(urls.iter().all(|url| url.starts_with("https://")));
        assert!(urls.len() >= 4);
    }

    #[test]
    fn staged_update_replaces_target_and_keeps_backup_for_helper() {
        let dir =
            std::env::temp_dir().join(format!("desk-menu-replace-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("desk-menu.exe");
        let payload = dir.join("payload.exe");
        fs::write(&target, b"old-version").unwrap();
        fs::write(&payload, b"new-version").unwrap();
        let backup = apply_staged_update(&payload, &target).unwrap().unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new-version");
        assert_eq!(fs::read(&backup).unwrap(), b"old-version");
        assert!(payload.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
