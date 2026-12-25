use pinyin::ToPinyin;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Category {
    Game,
    #[default]
    App,
    Tool,
    Media,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Game => "游戏",
            Category::App => "软件",
            Category::Tool => "工具",
            Category::Media => "影音",
        }
    }

    pub fn color(self) -> egui::Color32 {
        match self {
            Category::Game => egui::Color32::from_rgb(157, 88, 103),
            Category::App => egui::Color32::from_rgb(63, 112, 145),
            Category::Tool => egui::Color32::from_rgb(151, 108, 42),
            Category::Media => egui::Color32::from_rgb(150, 84, 128),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub target: String,
    #[serde(default)]
    pub arguments: String,
    #[serde(default)]
    pub work_dir: String,
    #[serde(default)]
    pub icon_path: String,
    #[serde(default)]
    pub icon_index: i32,
    #[serde(default)]
    pub category: Category,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub launch_count: u32,
    #[serde(default)]
    pub last_launched: Option<i64>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub pinyin: String,
    #[serde(default)]
    pub initials: String,
}

impl AppEntry {
    pub fn new(name: String, target: String, category: Category, source: &str) -> Self {
        let mut e = Self {
            id: String::new(),
            name: name.trim().to_string(),
            target: target.clone(),
            arguments: String::new(),
            work_dir: String::new(),
            icon_path: target.clone(),
            icon_index: 0,
            category,
            source: source.to_string(),
            favorite: false,
            launch_count: 0,
            last_launched: None,
            description: String::new(),
            pinyin: String::new(),
            initials: String::new(),
        };
        e.rebuild_id();
        e.rebuild_index();
        e
    }

    pub fn rebuild_id(&mut self) {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut h = DefaultHasher::new();
        self.target.to_lowercase().hash(&mut h);
        self.name.to_lowercase().hash(&mut h);
        self.id = format!("{:016x}", h.finish());
    }

    pub fn rebuild_index(&mut self) {
        let mut py = String::new();
        let mut initials = String::new();
        for c in self.name.chars() {
            if let Some(p) = c.to_pinyin() {
                let plain = p.plain();
                py.push_str(&plain.to_lowercase());
                if let Some(first) = plain.chars().next() {
                    initials.push(first.to_ascii_lowercase());
                }
            } else if c.is_ascii_alphanumeric() {
                let c = c.to_ascii_lowercase();
                py.push(c);
                initials.push(c);
            }
        }
        self.pinyin = py;
        self.initials = initials;
    }

    pub fn icon_key(&self) -> String {
        format!("{}#{}", self.icon_path.to_lowercase(), self.icon_index)
    }

    pub fn exists(&self) -> bool {
        PathBuf::from(&self.target).exists()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_scan_dirs")]
    pub scan_dirs: Vec<String>,
    #[serde(default = "default_excludes")]
    pub exclude_keywords: Vec<String>,
    #[serde(default)]
    pub always_on_top: bool,
    #[serde(default)]
    pub start_maximized: bool,
    #[serde(default)]
    pub accent_index: usize,
    #[serde(default = "default_card_width")]
    pub card_width: f32,
    /// 默认宽度迁移标记；升级后仅将仍为旧默认值的配置迁到 150 px。
    #[serde(default)]
    pub card_width_revision: u8,
    #[serde(default = "default_true")]
    pub show_description: bool,
    #[serde(default)]
    pub minimize_on_launch: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_true")]
    pub auto_start: bool,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default = "default_true")]
    pub hotkey_enabled: bool,
    /// 上一次运行的版本；用于升级后首次启动展示更新日志。
    #[serde(default)]
    pub last_run_version: Option<String>,
}

fn default_true() -> bool {
    true
}
fn default_card_width() -> f32 {
    150.0
}
fn default_hotkey() -> String {
    "Ctrl+Alt+Space".to_string()
}
fn default_scan_dirs() -> Vec<String> {
    Vec::new()
}
fn default_excludes() -> Vec<String> {
    vec![
        "卸载".into(),
        "uninstall".into(),
        "帮助".into(),
        "help".into(),
        "使用说明".into(),
        "readme".into(),
        "更新日志".into(),
        "changelog".into(),
        "官网".into(),
        "联机".into(),
        "修复".into(),
        "repair".into(),
        "教程".into(),
        "documentation".into(),
        "虚幻引擎".into(),
        "crash report".into(),
        "directx".into(),
        "administrative tools".into(),
        "appverif".into(),
        "debuggable package".into(),
        "developer command".into(),
        "developer powershell".into(),
    ]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            scan_dirs: default_scan_dirs(),
            exclude_keywords: default_excludes(),
            always_on_top: false,
            start_maximized: false,
            accent_index: 0,
            card_width: default_card_width(),
            card_width_revision: 0,
            show_description: default_true(),
            minimize_on_launch: false,
            auto_check_updates: true,
            auto_start: true,
            hotkey: default_hotkey(),
            hotkey_enabled: true,
            last_run_version: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    All,
    Game,
    App,
    Tool,
    Media,
    Yyb,
    Favorite,
    Recent,
    Settings,
}

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Tab::All => "全部应用",
            Tab::Game => "游戏休闲",
            Tab::App => "日常软件",
            Tab::Tool => "实用工具",
            Tab::Media => "影音娱乐",
            Tab::Yyb => "腾讯应用宝",
            Tab::Favorite => "我的收藏",
            Tab::Recent => "最近使用",
            Tab::Settings => "设置",
        }
    }

}

pub fn data_dir() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let dir = base.join("DeskMenu");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn cache_path() -> PathBuf {
    data_dir().join("cache.json")
}

pub fn load_config() -> Config {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(cfg: &Config) {
    if let Ok(s) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(config_path(), s);
    }
}

pub fn load_cache() -> Vec<AppEntry> {
    std::fs::read_to_string(cache_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_cache(entries: &[AppEntry]) {
    if let Ok(s) = serde_json::to_string_pretty(entries) {
        let _ = std::fs::write(cache_path(), s);
    }
}

/// 自动归类：根据名称与路径判断游戏/工具/影音/软件
pub fn guess_category(name: &str, path: &str, is_game_dir: bool) -> Category {
    let text = format!("{} {}", name, path).to_lowercase();
    if is_game_dir {
        return Category::Game;
    }
    const GAME_WORDS: &[&str] = &[
        "steam", "epic games", "wegame", "battlenet", "origin", "ubisoft", "gog galaxy",
        "games", "游戏", "英雄联盟", "lol", "无畏契约", "瓦罗兰特", "valorant", "cs2",
        "counter-strike", "永劫无间", "原神", "genshin", "王者荣耀", "和平精英", "地下城",
        "dnf", "穿越火线", "cf ", "逆战", "绝地求生", "pubg", "炉石传说", "我的世界",
        "minecraft", "彩虹六号", "赛博朋克", "艾尔登法环", "黑神话", "鸣潮", "崩坏",
        "星穹铁道", "三角洲行动", "暗区突围", "梦幻西游", "大话西游", "剑网",
        "魔兽世界", "魔兽争霸", "星际争霸", "生化危机", "刺客信条", "gta", "荒野大镖客",
        "赛车道", "尘埃", "fifa", "nba2k", "只狼", "老头环", "双人成行", "胡闹厨房",
        "starcraft", "diablo", "暗黑破坏神", "战锤", "rimworld", "环世界", "泰拉瑞亚",
        "terraria", "星露谷", "stardew", "求生之路", "l4d", "rust", "方舟", "ark",
        "使命召唤", "cod", "战地", "守望先锋", "overwatch", "apex", "堡垒之夜",
        "fortnite", "洛克王国", "runescape", "梦三国", "三国杀", "棋牌", "douyin game",
    ];
    const MEDIA_WORDS: &[&str] = &[
        "音乐", "音乐", "music", "播放器", "player", "video", "影音", "视频", "剪映",
        "capcut", "premiere", "photoshop", "ps ", "lightroom", "达芬奇", "davinci",
        "spotify", "网易云", "汽水音乐", "qq音乐", "酷狗", "bilibili", "哔哩哔哩",
        "potplayer", "vlc", "obs", "直播", "录屏", "屏幕录制", "audacity", "剪映专业版",
    ];
    const TOOL_WORDS: &[&str] = &[
        "压缩", "winrar", "7-zip", "bandzip", "驱动", "driver", "清理", "clean",
        "优化大师", "终端", "terminal", "powershell", "cmd", "截图", "pixpin",
        "snipaste", "输入法", "搜狗", "百度网盘", "百度云", "onedrive", "迅雷",
        "uTools", "utools", "Everything", "everything", "notepad", "记事本", "计算器",
        "calculator", "画板", "paint", "设置", "settings", "文件资源管理器",
        "explorer", "任务管理器", "taskmgr", "注册表", "浏览器", "chrome", "edge",
        "firefox", "vscode", "visual studio", "git", "docker", "xmind", "typora",
        "office", "word", "excel", "ppt", "wps", "pdf", "微信", "wechat", "qq",
        "钉钉", "腾讯会议", "telegram", "discord", "teamviewer", "toDesk", "todesk",
        "向日葵", "sunlogin", "修改器", "ce ", "cheat engine", "加速", "加速器",
    ];

    if GAME_WORDS.iter().any(|w| text.contains(w)) {
        return Category::Game;
    }
    if MEDIA_WORDS.iter().any(|w| text.contains(w)) {
        return Category::Media;
    }
    if TOOL_WORDS.iter().any(|w| text.contains(w)) {
        return Category::Tool;
    }
    Category::App
}

/// 模糊搜索打分：0 表示不匹配，分数越高越靠前
pub fn match_score(entry: &AppEntry, query: &str) -> u32 {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return 1;
    }
    let name = entry.name.to_lowercase();
    let py = entry.pinyin.to_lowercase();
    let initials = entry.initials.to_lowercase();
    let target = entry.target.to_lowercase();
    // 来源不在卡片上显示，但仍可被搜索到：输入“应用宝”能找到它里面的 APK 应用。
    let source_keywords = if entry.source == "tencent_yyb"
        && entry.arguments.contains("--launch-pkg-name")
    {
        "腾讯应用宝 应用宝 手机应用 apk"
    } else {
        ""
    };

    let mut total = 0u32;
    for token in q.split_whitespace() {
        let s = if token.is_empty() {
            continue;
        } else if name == token {
            1000
        } else if name.starts_with(token) {
            850
        } else if name.contains(token) {
            650
        } else if py.starts_with(token) {
            580
        } else if initials.starts_with(token) {
            550
        } else if py.contains(token) {
            480
        } else if initials.contains(token) {
            450
        } else if subsequence(&name, token) {
            280
        } else if source_keywords.contains(token) {
            150
        } else if target.contains(token) {
            160
        } else if entry.description.to_lowercase().contains(token) {
            100
        } else {
            return 0;
        };
        total += s;
    }
    total
}

fn subsequence(haystack: &str, needle: &str) -> bool {
    let mut it = haystack.chars();
    for nc in needle.chars() {
        if !it.by_ref().any(|c| c == nc) {
            return false;
        }
    }
    true
}

/// 展开 Windows 环境变量路径，如 %ProgramFiles%\...
pub fn expand_env(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let mut out = s.to_string();
    for _ in 0..8 {
        let Some(start) = out.find('%') else { break };
        let Some(rel_end) = out[start + 1..].find('%') else { break };
        let end = start + 1 + rel_end;
        let var = &out[start + 1..end];
        if var.is_empty() {
            break;
        }
        match std::env::var(var) {
            Ok(val) => out.replace_range(start..=end, &val),
            Err(_) => break,
        }
    }
    out
}

pub fn should_exclude(name: &str, path: &str, excludes: &[String]) -> bool {
    let text = format!("{} {}", name, path).to_lowercase();
    excludes
        .iter()
        .any(|k| !k.trim().is_empty() && text.contains(&k.trim().to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_defaults_to_auto_start_enabled() {
        let config: Config = serde_json::from_str("{}").unwrap();
        assert!(config.auto_start);
        assert!(config.auto_check_updates);
        assert_eq!(config.card_width, 150.0);
        assert_eq!(config.hotkey, "Ctrl+Alt+Space");
        assert!(config.hotkey_enabled);
    }
}
