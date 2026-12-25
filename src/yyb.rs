//! 腾讯应用宝电脑版（Androws）已安装 APK 应用的兼容读取。
//!
//! 应用宝把 Android 应用登记在 `InstalledApp.db` 的 `apps` 表中（引擎不是
//! `PCGame`），启动参数与图标缓存则由 `local_app_info.db` 和 `apps/<包名>/` 提供。
//! 这里只以只读方式读取这些本地文件；未安装应用宝或数据库被占用时静默跳过，
//! 不影响桌面与开始菜单的常规扫描。

use rusqlite::{Connection, OpenFlags};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const SOURCE: &str = "tencent_yyb";

#[derive(Debug, Clone)]
pub struct YybApp {
    pub package: String,
    pub name: String,
    pub version: String,
    pub launcher: PathBuf,
    pub arguments: String,
    pub icon_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
struct RawApp {
    package: String,
    name: String,
    version: String,
}

#[derive(Debug, Clone)]
struct LaunchInfo {
    launcher: PathBuf,
    arguments: String,
    name: String,
    version: String,
}

fn data_root() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .map(|p| p.join("Tencent").join("Androws"))
}

fn open_readonly(path: &Path) -> Option<Connection> {
    if !path.is_file() {
        return None;
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags).ok()?;
    // 应用宝可能正在写入 WAL；短暂等待即可，不阻塞启动器的扫描线程。
    let _ = conn.busy_timeout(Duration::from_millis(180));
    Some(conn)
}

/// 读取应用宝登记的全部已安装 Android 应用。
fn load_installed_apps(root: &Path) -> Option<Vec<RawApp>> {
    let db = root.join("db").join("InstalledApp.db");
    let conn = open_readonly(&db)?;
    let mut stmt = conn
        .prepare(
            "SELECT package_name, name, version_name FROM apps \
             WHERE state = 1003 \
               AND lower(COALESCE(engine_name, '')) NOT IN ('', 'pcgame') \
               AND package_name NOT LIKE 'com.tencent.pcgame.%'",
        )
        .ok()?;
    let rows = stmt
        .query_map([], |row| {
            Ok(RawApp {
                package: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                name: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                version: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
            })
        })
        .ok()?;
    let mut apps = Vec::new();
    for row in rows.flatten() {
        if !row.package.trim().is_empty() {
            apps.push(row);
        }
    }
    Some(apps)
}

/// 从应用宝的本地应用信息库读取启动器和官方启动参数。
fn load_launch_info(root: &Path) -> (Option<PathBuf>, HashMap<String, LaunchInfo>) {
    let mut launcher = None;
    let mut map = HashMap::new();
    let db = root.join("db").join("local_app_info.db");
    let Some(conn) = open_readonly(&db) else {
        return (launcher, map);
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT pkg_name, display_name, launcher_path, launcher_param, version_name \
         FROM app_info \
         WHERE launcher_path <> '' AND launcher_param <> '' \
           AND launcher_path LIKE '%AndrowsLauncher.exe'",
    ) else {
        return (launcher, map);
    };
    let Ok(rows) = stmt.query_map([], |row| {
        Ok((
            row.get::<_, Option<String>>(0)?.unwrap_or_default(),
            row.get::<_, Option<String>>(1)?.unwrap_or_default(),
            row.get::<_, Option<String>>(2)?.unwrap_or_default(),
            row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        ))
    }) else {
        return (launcher, map);
    };

    for (package, name, launcher_path, arguments, version) in rows.flatten() {
        let path = PathBuf::from(launcher_path.trim());
        if !path.is_file() {
            continue;
        }
        if package.starts_with("com.pubunk.pcapp.yingyongbao") {
            launcher = Some(path);
            continue;
        }
        if package.is_empty() || !arguments.contains("--launch-pkg-name") {
            continue;
        }
        if launcher.is_none() {
            launcher = Some(path.clone());
        }
        map.insert(
            package.clone(),
            LaunchInfo {
                launcher: path,
                arguments: arguments.trim().to_string(),
                name,
                version,
            },
        );
    }
    (launcher, map)
}

fn safe_icon(root: &Path, package: &str) -> Option<PathBuf> {
    if package.contains('/') || package.contains('\\') || package.contains("..") {
        return None;
    }
    let ico = root
        .join("apps")
        .join(package)
        .join(format!("{package}.ico"));
    ico.is_file().then_some(ico)
}

/// 生成应用宝启动 APK 应用时使用的参数（与它创建的快捷方式保持一致）。
pub fn arguments_for(package: &str) -> String {
    format!(
        "--from \"2\" --launch-pkg-name \"{package}\" --launch-proc-name \"Androws.exe\""
    )
}

pub fn version_text(version: &str) -> String {
    let version = version.trim();
    if version.is_empty() {
        "手机应用".to_string()
    } else {
        format!("版本 {version}")
    }
}

/// 识别应用宝产生的普通快捷方式目标。
pub fn is_launcher_target(target: &str) -> bool {
    Path::new(target)
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("AndrowsLauncher.exe"))
}

/// `androws://tips/...` 一类是应用宝自己的清理、壁纸等推广入口，不是独立应用。
pub fn is_utility_shortcut(target: &str, arguments: &str) -> bool {
    is_launcher_target(target) && arguments.trim_start().to_lowercase().starts_with("androws://")
}

/// 从快捷方式/数据库启动参数中解析 APK 包名。
pub fn package_from_args(arguments: &str) -> Option<String> {
    let lower = arguments.to_lowercase();
    let marker = "--launch-pkg-name";
    let start = lower.find(marker)? + marker.len();
    let rest = arguments[start..].trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest).trim_start();
    let mut chars = rest.chars();
    let first = chars.next()?;
    if first == '"' || first == '\'' {
        let quoted: String = chars.take_while(|c| *c != first).collect();
        (!quoted.trim().is_empty()).then(|| quoted.trim().to_string())
    } else {
        let value: String = rest
            .chars()
            .take_while(|c| !c.is_whitespace())
            .collect();
        (!value.is_empty()).then_some(value)
    }
}

/// 读取当前账户下应用宝已安装的 APK 应用；未安装或读取失败时返回空列表。
pub fn discover() -> Vec<YybApp> {
    let Some(root) = data_root() else {
        return Vec::new();
    };
    let (global_launcher, launch_info) = load_launch_info(&root);
    let installed = load_installed_apps(&root);

    let mut raw = installed.clone().unwrap_or_default();
    if installed.is_none() {
        // 旧版/异常情况下 InstalledApp.db 可能不可读，用 local_app_info.db 中带 APK 启动参数的记录兜底。
        for (package, info) in &launch_info {
            raw.push(RawApp {
                package: package.clone(),
                name: info.name.clone(),
                version: info.version.clone(),
            });
        }
    }

    let mut apps = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in raw {
        let package = item.package.trim().to_string();
        if package.is_empty() || !seen.insert(package.clone()) {
            continue;
        }
        let extra = launch_info.get(&package);
        let Some(launcher) = extra
            .map(|info| info.launcher.clone())
            .or_else(|| global_launcher.clone())
        else {
            continue;
        };
        if !launcher.is_file() {
            continue;
        }
        let arguments = extra
            .map(|info| info.arguments.clone())
            .filter(|args| package_from_args(args).as_deref() == Some(package.as_str()))
            .unwrap_or_else(|| arguments_for(&package));
        let name = if item.name.trim().is_empty() {
            extra
                .map(|info| info.name.trim().to_string())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| package.clone())
        } else {
            item.name.trim().to_string()
        };
        let version = if item.version.trim().is_empty() {
            extra.map(|info| info.version.clone()).unwrap_or_default()
        } else {
            item.version
        };
        apps.push(YybApp {
            icon_path: safe_icon(&root, &package),
            package,
            name,
            version,
            launcher,
            arguments,
        });
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_from_official_launch_arguments() {
        let args = "--from \"4\" --launch-pkg-name \"com.dragon.read\" --launch-proc-name \"Androws.exe\"";
        assert_eq!(package_from_args(args).as_deref(), Some("com.dragon.read"));
        assert_eq!(
            package_from_args("--launch-pkg-name=com.phoenix.read --from 2").as_deref(),
            Some("com.phoenix.read")
        );
        assert_eq!(package_from_args("--from 2"), None);
    }

    #[test]
    fn generated_arguments_round_trip() {
        let args = arguments_for("com.example.app");
        assert_eq!(package_from_args(&args).as_deref(), Some("com.example.app"));
        assert!(args.contains("--launch-proc-name \"Androws.exe\""));
    }

    #[test]
    fn recognizes_launcher_and_utility_entries() {
        assert!(is_launcher_target(
            r"D:\Tencent\Androws\Application\AndrowsLauncher.exe"
        ));
        assert!(!is_launcher_target(r"D:\Tencent\Androws\Application\AndrowsStore.exe"));
        assert!(is_utility_shortcut(
            r"D:\Tencent\Androws\Application\AndrowsLauncher.exe",
            "androws://tips/openWallpaperTab?entry=start_menu_wallpaper"
        ));
        assert!(!is_utility_shortcut(
            r"D:\Tencent\Androws\Application\AndrowsLauncher.exe",
            "--from \"4\" --launch-pkg-name \"com.dragon.read\" --launch-proc-name \"Androws.exe\""
        ));
    }
}
