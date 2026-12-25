use crate::model::{expand_env, guess_category, should_exclude, AppEntry, Category, Config};
use crate::yyb;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Instant;

pub struct ScanOutcome {
    pub entries: Vec<AppEntry>,
    pub message: String,
}

pub struct IconOutcome {
    pub key: String,
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

struct IconTask {
    key: String,
    path: String,
    index: i32,
}

fn env_dir(key: &str) -> Option<PathBuf> {
    std::env::var(key)
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

fn base_scan_dirs() -> Vec<(PathBuf, &'static str, bool)> {
    let mut dirs: Vec<(PathBuf, &'static str, bool)> = Vec::new();
    if let Some(d) = env_dir("APPDATA") {
        dirs.push((d.join("Microsoft/Windows/Start Menu/Programs"), "start_menu", false));
    }
    if let Some(d) = env_dir("PROGRAMDATA") {
        dirs.push((d.join("Microsoft/Windows/Start Menu/Programs"), "start_menu", false));
    }
    if let Some(d) = env_dir("USERPROFILE") {
        dirs.push((d.join("Desktop"), "desktop", false));
    }
    if let Some(d) = env_dir("PROGRAMDATA") {
        dirs.push((d.join("Desktop"), "desktop", false));
    }
    if let Some(d) = env_dir("PUBLIC") {
        dirs.push((d.join("Desktop"), "desktop", false));
    }
    dirs
}

fn is_game_hint(path: &str) -> bool {
    let p = path.to_lowercase();
    [
        "steamapps", "steam", "epic games", "wegame", "battlenet", "games", "游戏",
        "gog galaxy", "ubisoft connect", "origin", "riot games", "netease",
    ]
    .iter()
    .any(|k| p.contains(k))
}

fn normalized_path(value: &str) -> String {
    value.replace('/', "\\").to_lowercase()
}

fn has_pe_header(path: &Path) -> bool {
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic).is_ok() && &magic == b"MZ"
}

/// Desk Menu 自己不应该出现在可启动应用列表中。
fn is_self_entry(entry: &AppEntry, current_exe: Option<&Path>) -> bool {
    let target = Path::new(entry.target.trim());
    let file_name = target.file_name().and_then(|name| name.to_str()).unwrap_or("");
    if file_name.eq_ignore_ascii_case("desk-menu.exe")
        || file_name.eq_ignore_ascii_case("deskmenu.exe")
    {
        return true;
    }
    let Some(current_exe) = current_exe else {
        return false;
    };
    if entry
        .target
        .trim()
        .eq_ignore_ascii_case(&current_exe.to_string_lossy())
    {
        return true;
    }
    match (std::fs::canonicalize(target), std::fs::canonicalize(current_exe)) {
        (Ok(target), Ok(current)) => target == current,
        _ => false,
    }
}

/// 自动检测只接受真正的可执行入口；快捷方式指向文件夹、网页(.url)或文档时一律跳过。
fn is_app_target(target: &str) -> bool {
    let path = Path::new(target);
    if !path.is_file() {
        return false;
    }
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(ext.as_str(), "exe" | "com" | "bat" | "cmd")
}

/// 安装器、卸载器、更新器和崩溃上报进程不是用户要启动的应用。
fn is_helper_executable(filename: &str) -> bool {
    let name = filename.to_lowercase();
    name.starts_with("unins")
        || matches!(
            name.as_str(),
            "setup.exe"
                | "installer.exe"
                | "uninstall.exe"
                | "uninst.exe"
                | "update.exe"
                | "updater.exe"
                | "crashpad_handler.exe"
                | "crashreporter.exe"
        )
}

/// 过滤系统开发组件、示例、日志面板、托盘副本等常见“不是应用”的快捷方式。
fn is_builtin_noise(name: &str, target: &str, arguments: &str) -> bool {
    let name = name.trim().to_lowercase();
    let target_norm = normalized_path(target);
    let file = Path::new(target)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    if name.ends_with("日志") || name.ends_with(" log") {
        return true;
    }
    if name.starts_with("windows powershell")
        || name == "windows app cert kit"
        || name == "windows software development kit"
        || name == "visual studio installer"
        || name == "steps recorder"
        || name.starts_with("sample desktop apps")
        || name.starts_with("sample uwp apps")
        || name.contains("native tools command prompt")
        || name.contains("cross tools command prompt")
        || name.contains("developer command prompt")
    {
        return true;
    }
    if target_norm.contains("\\windows kits\\")
        || target_norm.contains("\\windowspowershell\\")
        || target_norm.contains("\\syswow64\\windowspowershell\\")
        || target_norm.contains("\\visual studio\\installer\\")
        || target_norm.contains("\\system_tray\\")
    {
        return true;
    }
    if matches!(
        file.as_str(),
        "cmd.exe" | "powershell.exe" | "powershell_ise.exe" | "psr.exe" | "appcertui.exe" | "hipslog.exe"
    ) || is_helper_executable(&file)
    {
        return true;
    }
    // “Windows Software Development Kit” 等快捷方式实际只是用 explorer.exe 打开文件夹。
    if file == "explorer.exe"
        && !arguments.trim().is_empty()
        && !arguments.to_lowercase().contains("shell:")
    {
        return true;
    }
    false
}

/// 在后台线程执行完整扫描 + 图标提取
pub fn run_scan(
    cfg: Config,
    cached: Vec<AppEntry>,
    scan_tx: Sender<ScanOutcome>,
    icon_tx: Sender<IconOutcome>,
) {
    let started = Instant::now();
    let current_exe = std::env::current_exe().ok();
    #[cfg(windows)]
    crate::win::init_com();

    let mut stats: HashMap<String, (u32, Option<i64>, bool)> = HashMap::new();
    for e in &cached {
        stats.insert(e.id.clone(), (e.launch_count, e.last_launched, e.favorite));
    }

    let mut entries: Vec<AppEntry> = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut seen_targets: HashSet<String> = HashSet::new();

    // 1) 开始菜单与桌面
    for (root, source, force_game) in base_scan_dirs() {
        if root.exists() {
            scan_directory(
                &root,
                &source,
                force_game,
                4,
                &cfg,
                &stats,
                &mut entries,
                &mut seen_ids,
                &mut seen_targets,
            );
        }
    }

    // 2) 用户自定义扫描目录（游戏盘 / 软件目录）
    for dir_str in &cfg.scan_dirs {
        let root = PathBuf::from(dir_str);
        if !root.exists() {
            continue;
        }
        let force_game = is_game_hint(&root.to_string_lossy());
        scan_directory(
            &root,
            "custom",
            force_game,
            4,
            &cfg,
            &stats,
            &mut entries,
            &mut seen_ids,
            &mut seen_targets,
        );
    }

    // 3) 手动添加的自定义条目
    for e in cached.iter().filter(|e| e.source == "manual") {
        if seen_ids.contains(&e.id) || !e.exists() {
            continue;
        }
        let mut entry = e.clone();
        if let Some((count, last, fav)) = stats.get(&entry.id) {
            entry.launch_count = *count;
            entry.last_launched = *last;
            entry.favorite = *fav;
        }
        entry.rebuild_index();
        seen_ids.insert(entry.id.clone());
        seen_targets.insert(entry.target.to_lowercase());
        entries.push(entry);
    }

    // 4) 腾讯应用宝电脑版里安装的 APK 应用（Android 引擎），并给已有的应用宝快捷方式补全元数据
    augment_tencent_yyb(
        &mut entries,
        &stats,
        &mut seen_ids,
        &mut seen_targets,
    );

    // 无论来自开始菜单、桌面、自定义目录还是手动添加，都不展示 Desk Menu 自身。
    entries.retain(|entry| !is_self_entry(entry, current_exe.as_deref()));

    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    // 收集图标任务
    let mut tasks: Vec<IconTask> = Vec::new();
    let mut icon_keys: HashSet<String> = HashSet::new();
    for e in &entries {
        let key = e.icon_key();
        if icon_keys.insert(key.clone()) {
            tasks.push(IconTask {
                key,
                path: e.icon_path.clone(),
                index: e.icon_index,
            });
        }
    }

    let elapsed_ms = started.elapsed().as_millis();
    let message = format!("已扫描 {} 个应用 · {} ms", entries.len(), elapsed_ms);
    let _ = scan_tx.send(ScanOutcome { entries, message });

    // 逐批提取图标
    #[cfg(windows)]
    for task in tasks {
        if let Some(img) = crate::win::extract_icon(&task.path, task.index, 48) {
            let _ = icon_tx.send(IconOutcome {
                key: task.key,
                width: img.width,
                height: img.height,
                rgba: img.rgba,
            });
        }
    }
    #[cfg(not(windows))]
    let _ = (tasks, icon_tx);
}

fn scan_directory(
    root: &Path,
    source: &str,
    force_game: bool,
    max_depth: usize,
    cfg: &Config,
    stats: &HashMap<String, (u32, Option<i64>, bool)>,
    entries: &mut Vec<AppEntry>,
    seen_ids: &mut HashSet<String>,
    seen_targets: &mut HashSet<String>,
) {
    let walk = walkdir::WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            !matches!(
                name.as_str(),
                "startup" | "administrative tools" | "system tools" | "maintenance" | "accessibility"
            ) && !name.starts_with('$')
        });

    for item in walk.flatten() {
        if !item.file_type().is_file() {
            continue;
        }
        let path = item.path();
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "lnk" && ext != "exe" {
            continue;
        }

        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if stem.trim().is_empty()
            || should_exclude(&stem, &path.to_string_lossy(), &cfg.exclude_keywords)
        {
            continue;
        }

        #[cfg(windows)]
        let mut entry = if ext == "lnk" {
            match crate::win::resolve_lnk(&path.to_string_lossy()) {
                Some(info) => {
                    let target = expand_env(&info.target);
                    if !is_app_target(&target)
                        || yyb::is_utility_shortcut(&target, &info.arguments)
                        || is_builtin_noise(&info.name, &target, &info.arguments)
                        || should_exclude(&info.name, &target, &cfg.exclude_keywords)
                    {
                        continue;
                    }
                    let is_store = yyb::is_launcher_target(&target)
                        && info.arguments.to_lowercase().contains("androwsstore.exe");
                    let cat = if is_store {
                        Category::App
                    } else if info.arguments.to_lowercase().contains("-applaunch") {
                        Category::Game
                    } else {
                        guess_category(
                            &info.name,
                            &format!("{} {}", target, info.arguments),
                            force_game,
                        )
                    };
                    let entry_source = if is_store { yyb::SOURCE } else { source };
                    let mut e = AppEntry::new(info.name, target, cat, entry_source);
                    e.arguments = info.arguments;
                    e.work_dir = expand_env(&info.work_dir);
                    e.icon_path = if info.icon_path.is_empty() {
                        e.target.clone()
                    } else {
                        expand_env(&info.icon_path)
                    };
                    e.icon_index = info.icon_index;
                    e.description = if is_store {
                        "应用宝电脑版 · 管理手机应用与游戏".to_string()
                    } else {
                        info.description
                    };
                    e
                }
                None => continue,
            }
        } else {
            let file_name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            if !has_pe_header(path) || is_helper_executable(&file_name) {
                continue;
            }
            let p = path.to_string_lossy().to_string();
            if is_builtin_noise(&stem, &p, "") {
                continue;
            }
            let cat = guess_category(&stem, &p, force_game);
            AppEntry::new(stem, p, cat, source)
        };

        #[cfg(not(windows))]
        let mut entry = {
            let p = path.to_string_lossy().to_string();
            AppEntry::new(stem.clone(), p, guess_category(&stem, &p, force_game), source)
        };

        if !entry.exists() {
            continue;
        }
        let target_key = format!(
            "{}|{}",
            entry.target.to_lowercase(),
            entry.arguments.to_lowercase()
        );
        if seen_targets.contains(&target_key) || seen_ids.contains(&entry.id) {
            continue;
        }
        if let Some((count, last, fav)) = stats.get(&entry.id) {
            entry.launch_count = *count;
            entry.last_launched = *last;
            entry.favorite = *fav;
        }
        entry.rebuild_index();
        seen_ids.insert(entry.id.clone());
        seen_targets.insert(target_key);
        entries.push(entry);
    }
}

/// 把腾讯应用宝数据库中的已安装 APK 应用并入扫描结果。
/// 已有同名应用宝快捷方式时只升级来源、图标和描述，不重复创建条目。
fn augment_tencent_yyb(
    entries: &mut Vec<AppEntry>,
    stats: &HashMap<String, (u32, Option<i64>, bool)>,
    seen_ids: &mut HashSet<String>,
    seen_targets: &mut HashSet<String>,
) {
    let apps = yyb::discover();
    for app in apps {
        let canonical_args = app.arguments.trim().to_string();

        if let Some(existing) = entries.iter_mut().find(|e| {
            e.source != "manual"
                && yyb::package_from_args(&e.arguments).as_deref()
                    == Some(app.package.as_str())
        }) {
            let target = app.launcher.to_string_lossy().to_string();
            existing.target = target.clone();
            existing.arguments = canonical_args;
            existing.source = yyb::SOURCE.to_string();
            existing.category = guess_category(
                &existing.name,
                &format!("{} 应用宝 手机应用 {}", app.package, target),
                false,
            );
            existing.description = yyb::version_text(&app.version);
            if let Some(icon) = &app.icon_path {
                existing.icon_path = icon.to_string_lossy().to_string();
                existing.icon_index = 0;
            }
            existing.rebuild_index();
            continue;
        }

        let target = app.launcher.to_string_lossy().to_string();
        let category = guess_category(
            &app.name,
            &format!("{} 应用宝 手机应用 {}", app.package, target),
            false,
        );
        let mut entry = AppEntry::new(app.name.clone(), target.clone(), category, yyb::SOURCE);
        entry.arguments = canonical_args;
        entry.description = yyb::version_text(&app.version);
        entry.icon_path = app
            .icon_path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| target.clone());
        entry.icon_index = 0;
        entry.rebuild_index();

        let target_key = format!(
            "{}|{}",
            entry.target.to_lowercase(),
            entry.arguments.to_lowercase()
        );
        if seen_ids.contains(&entry.id) || seen_targets.contains(&target_key) {
            continue;
        }
        if let Some((count, last, fav)) = stats.get(&entry.id) {
            entry.launch_count = *count;
            entry.last_launched = *last;
            entry.favorite = *fav;
        }
        seen_ids.insert(entry.id.clone());
        seen_targets.insert(target_key);
        entries.push(entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn filters_developer_samples_and_helper_entries() {
        assert!(is_builtin_noise(
            "Windows PowerShell ISE 5.1",
            r"C:\Windows\System32\WindowsPowerShell\v1.0\PowerShell_ISE.exe",
            ""
        ));
        assert!(is_builtin_noise(
            "x64 Native Tools Command Prompt for VS 2022",
            r"C:\Windows\System32\cmd.exe",
            "/k vcvars64.bat"
        ));
        assert!(is_builtin_noise(
            "Windows Software Development Kit",
            r"C:\Windows\explorer.exe",
            r#""C:\Program Files (x86)\Windows Kits\10\""#
        ));
        assert!(is_builtin_noise(
            "火绒日志",
            r"D:\Huorong\Sysdiag\bin\HipsLog.exe",
            "log0"
        ));
        assert!(is_builtin_noise(
            "Logitech G HUB",
            r"C:\Program Files\LGHUB\system_tray\lghub_system_tray.exe",
            ""
        ));
        assert!(is_builtin_noise(
            "Some Helper",
            r"C:\Program Files\Demo\unins000.exe",
            ""
        ));
    }

    #[test]
    fn keeps_real_desktop_and_home_apps() {
        assert!(!is_builtin_noise(
            "Microsoft Edge",
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            "--source-shortcut-location=start-menu"
        ));
        assert!(!is_builtin_noise(
            "网易云音乐",
            r"D:\Netease\CloudMusic\cloudmusic.exe",
            ""
        ));
        assert!(!is_builtin_noise(
            "PotPlayer 64 bit",
            r"D:\DAUM\PotPlayer\PotPlayerMini64.exe",
            ""
        ));
        assert!(!is_builtin_noise(
            "Steam",
            r"D:\Steam\Steam.exe",
            ""
        ));
    }

    #[test]
    fn hides_desk_menu_itself_from_the_launcher_list() {
        let standard = AppEntry::new(
            "Desk Menu".to_string(),
            r"D:\Desk Menu\desk-menu.exe".to_string(),
            Category::App,
            "start_menu",
        );
        assert!(is_self_entry(&standard, None));

        let dir =
            std::env::temp_dir().join(format!("desk-menu-self-filter-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let current = dir.join("renamed-current.exe");
        let other = dir.join("other-app.exe");
        fs::write(&current, b"MZ").unwrap();
        fs::write(&other, b"MZ").unwrap();
        let alias = AppEntry::new(
            "Renamed".to_string(),
            current.to_string_lossy().to_string(),
            Category::App,
            "custom",
        );
        let unrelated = AppEntry::new(
            "Other".to_string(),
            other.to_string_lossy().to_string(),
            Category::App,
            "custom",
        );
        assert!(is_self_entry(&alias, Some(&current)));
        assert!(!is_self_entry(&unrelated, Some(&current)));
        let _ = fs::remove_dir_all(&dir);
    }
}
