use crate::icons::Icon;
use crate::model::{
    load_cache, match_score, save_cache, save_config, AppEntry, Category, Config, Tab,
};
use crate::scanner::{IconOutcome, ScanOutcome};
use crate::theme::{self, with_alpha};
use crate::update::{self, UpdateEvent, UpdatePhase};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, TextureHandle, Vec2};
#[cfg(windows)]
use raw_window_handle::HasWindowHandle;
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

const SEARCH_ID: &str = "desk_menu_search";
const SIDEBAR_W: f32 = 204.0;
const CONTENT_PAD_X: f32 = 20.0;
const CARD_GAP_MIN: f32 = 14.0;
const CARD_STRETCH_MAX: f32 = 36.0;
const CARD_H: f32 = 198.0;
const SEARCH_MAX_W: f32 = 1080.0;
const HEADER_ACTIONS_W: f32 = 312.0;
const SEARCH_H: f32 = 36.0;

pub struct MenuApp {
    config: Config,
    entries: Vec<AppEntry>,
    query: String,
    tab: Tab,
    selected: usize,
    icons: HashMap<String, TextureHandle>,
    scan_tx: Sender<ScanOutcome>,
    scan_rx: Receiver<ScanOutcome>,
    icon_tx: Sender<IconOutcome>,
    icon_rx: Receiver<IconOutcome>,
    status: String,
    scanning: bool,
    last_scan: Option<i64>,
    toast: Option<(String, Instant)>,
    icon_load_until: Option<Instant>,
    pending_minimize: bool,
    new_name: String,
    new_path: String,
    new_category: Category,
    new_dir: String,
    exclude_text: String,
    fullscreen: bool,
    focus_search: bool,
    maximized: bool,
    borderless_ready: bool,
    update_tx: Sender<UpdateEvent>,
    update_rx: Receiver<UpdateEvent>,
    update_state: UpdatePhase,
    update_busy: bool,
    update_dismissed: bool,
    show_update_dialog: bool,
    show_changelog: bool,
    changelog_loading: bool,
    changelog_notes: Option<update::ReleaseNotes>,
    changelog_error: Option<String>,
    show_add_dialog: bool,
    add_dialog_error: String,
    #[cfg(windows)]
    tray: Option<crate::tray::TrayState>,
    #[cfg(windows)]
    hotkey_manager: Option<crate::hotkey::HotkeyManager>,
    hotkey_recording: bool,
    hotkey_error: Option<String>,
    scroll_to_selected: bool,
    allow_exit: bool,
}

impl MenuApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let had_prior_state =
            crate::model::config_path().exists() || crate::model::cache_path().exists();
        let mut config = crate::model::load_config();
        let current_version = env!("CARGO_PKG_VERSION");
        let previous_version = config.last_run_version.clone();
        let card_width_migration = config.card_width_revision < 1;
        if card_width_migration {
            if (config.card_width - 168.0).abs() < 0.01 {
                config.card_width = 150.0;
            }
            config.card_width_revision = 1;
        }
        let show_changelog = previous_version.as_deref() != Some(current_version)
            && (previous_version.is_some() || had_prior_state);
        config.last_run_version = Some(current_version.to_string());
        if previous_version.as_deref() != Some(current_version) || card_width_migration {
            save_config(&config);
        }
        let start_maximized = config.start_maximized;
        let cache = load_cache();
        let (scan_tx, scan_rx) = mpsc::channel();
        let (icon_tx, icon_rx) = mpsc::channel();
        let (update_tx, update_rx) = mpsc::channel();
        let auto_check_updates = config.auto_check_updates;
        let mut app = Self {
            config,
            entries: cache.clone(),
            query: String::new(),
            tab: Tab::All,
            selected: 0,
            icons: HashMap::new(),
            scan_tx,
            scan_rx,
            icon_tx,
            icon_rx,
            status: "正在扫描应用…".to_string(),
            scanning: false,
            last_scan: None,
            toast: None,
            icon_load_until: None,
            pending_minimize: false,
            new_name: String::new(),
            new_path: String::new(),
            new_category: Category::Game,
            new_dir: String::new(),
            exclude_text: String::new(),
            fullscreen: false,
            focus_search: false,
            maximized: start_maximized,
            borderless_ready: false,
            update_tx,
            update_rx,
            update_state: UpdatePhase::Idle,
            update_busy: false,
            update_dismissed: false,
            show_update_dialog: false,
            show_changelog: false,
            changelog_loading: false,
            changelog_notes: None,
            changelog_error: None,
            show_add_dialog: false,
            add_dialog_error: String::new(),
            #[cfg(windows)]
            tray: None,
            #[cfg(windows)]
            hotkey_manager: None,
            hotkey_recording: false,
            hotkey_error: None,
            scroll_to_selected: false,
            allow_exit: false,
        };
        app.exclude_text = app.config.exclude_keywords.join(", ");
        cc.egui_ctx.request_repaint();
        #[cfg(windows)]
        {
            if let Err(message) = crate::autostart::apply(app.config.auto_start) {
                app.show_toast(format!("开机自启设置失败：{message}"));
            }
            match crate::tray::TrayState::new(&cc.egui_ctx) {
                Ok(tray) => app.tray = Some(tray),
                Err(message) => {
                    app.show_toast(format!("托盘图标创建失败：{message}"));
                    cc.egui_ctx
                        .send_viewport_cmd(egui::ViewportCommand::Visible(true));
                }
            }
            if std::env::args().any(|arg| arg == "--startup") && app.tray.is_some() {
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
            app.apply_hotkey(&cc.egui_ctx);
        }
        app.start_scan();
        if auto_check_updates {
            app.start_update_check();
        }
        if show_changelog {
            app.open_changelog();
        }
        app
    }

    fn start_scan(&mut self) {
        self.scanning = true;
        self.status = "正在扫描开始菜单、桌面与自定义目录…".to_string();
        let cfg = self.config.clone();
        let cached = self.entries.clone();
        let tx = self.scan_tx.clone();
        let itx = self.icon_tx.clone();
        std::thread::spawn(move || {
            crate::scanner::run_scan(cfg, cached, tx, itx);
        });
    }

    #[cfg(windows)]
    fn apply_hotkey(&mut self, ctx: &egui::Context) {
        self.hotkey_manager = None;
        self.hotkey_error = None;
        if !self.config.hotkey_enabled {
            return;
        }
        let Some(window) = self.tray.as_ref().map(|tray| tray.window_slot()) else {
            self.hotkey_error = Some("系统托盘不可用，无法注册全局快捷键".to_string());
            return;
        };
        match crate::hotkey::parse(&self.config.hotkey) {
            Ok(spec) => {
                if self.config.hotkey != spec.canonical {
                    self.config.hotkey = spec.canonical.clone();
                    save_config(&self.config);
                }
                if let Err(message) =
                    crate::hotkey::HotkeyManager::start(spec, window, ctx.clone())
                        .map(|manager| self.hotkey_manager = Some(manager))
                {
                    self.hotkey_error = Some(message);
                }
            }
            Err(message) => self.hotkey_error = Some(message),
        }
    }

    fn begin_hotkey_recording(&mut self) {
        // 录制期间暂停旧的全局快捷键，避免按下现有组合时窗口被隐藏。
        #[cfg(windows)]
        {
            self.hotkey_manager = None;
        }
        self.hotkey_recording = true;
        self.hotkey_error = None;
        self.show_toast("请按下新的全局快捷键，按 Esc 取消");
    }

    fn cancel_hotkey_recording(&mut self, ctx: &egui::Context) {
        if !self.hotkey_recording {
            return;
        }
        self.hotkey_recording = false;
        #[cfg(windows)]
        self.apply_hotkey(ctx);
        self.show_toast("已取消快捷键录制");
    }

    fn handle_hotkey_recording(&mut self, ctx: &egui::Context) {
        if !self.hotkey_recording {
            return;
        }
        let mut cancel = false;
        let mut pressed = None;
        let modifiers = ctx.input(|input| {
            if input.key_pressed(egui::Key::Escape) {
                cancel = true;
            } else {
                for &key in egui::Key::ALL {
                    if crate::hotkey::key_token(key).is_some() && input.key_pressed(key) {
                        pressed = Some(key);
                        break;
                    }
                }
            }
            input.modifiers
        });
        if cancel {
            self.cancel_hotkey_recording(ctx);
            return;
        }
        let Some(key) = pressed else {
            return;
        };
        let Some(candidate) = crate::hotkey::format_from_egui(&modifiers, key) else {
            self.show_toast("全局快捷键至少需要 Ctrl、Alt 或 Shift 中的一个");
            return;
        };
        let previous = self.config.hotkey.clone();
        self.config.hotkey = candidate;
        save_config(&self.config);
        #[cfg(windows)]
        {
            self.apply_hotkey(ctx);
            if let Some(message) = self.hotkey_error.clone() {
                self.config.hotkey = previous;
                save_config(&self.config);
                self.apply_hotkey(ctx);
                self.hotkey_recording = false;
                self.show_toast(format!("{message}；已保留原快捷键"));
            } else {
                self.hotkey_recording = false;
                self.show_toast(format!("全局快捷键已更新为 {}", self.config.hotkey));
            }
        }
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        #[cfg(windows)]
        if self.tray.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            return;
        }
        self.allow_exit = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn handle_close_request(&mut self, ctx: &egui::Context) {
        if !ctx.input(|input| input.viewport().close_requested()) {
            return;
        }
        #[cfg(windows)]
        if !self.allow_exit && self.tray.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }
    }

    fn start_update_check(&mut self) {
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        self.update_dismissed = false;
        self.update_state = UpdatePhase::Checking;
        update::spawn_update_job(self.update_tx.clone());
    }

    fn start_update_download(&mut self) {
        if self.update_busy {
            return;
        }
        let UpdatePhase::Available { release, route } = self.update_state.clone() else {
            return;
        };
        self.update_busy = true;
        self.show_update_dialog = true;
        self.update_state = UpdatePhase::Downloading {
            release: release.clone(),
            route,
            downloaded: 0,
        };
        update::spawn_download_job(release, self.update_tx.clone());
    }

    fn install_ready_update(&mut self, ctx: &egui::Context, path: &std::path::Path) {
        match update::launch_installer(path) {
            Ok(()) => {
                self.allow_exit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(message) => {
                self.update_state = UpdatePhase::Failed(format!("启动更新失败：{message}"));
                self.show_toast(format!("启动更新失败：{message}"));
            }
        }
    }

    fn poll_updates(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.update_rx.try_recv() {
            match event {
                UpdateEvent::Checking => {
                    self.update_busy = true;
                    self.update_state = UpdatePhase::Checking;
                }
                UpdateEvent::UpToDate => {
                    self.update_busy = false;
                    self.update_state = UpdatePhase::UpToDate;
                }
                UpdateEvent::Available { release, route } => {
                    self.update_busy = false;
                    self.update_state = UpdatePhase::Available { release, route };
                }
                UpdateEvent::Progress {
                    release,
                    route,
                    downloaded,
                } => {
                    self.update_busy = true;
                    self.update_state = UpdatePhase::Downloading {
                        release,
                        route,
                        downloaded,
                    };
                }
                UpdateEvent::Ready {
                    release,
                    path,
                    route,
                } => {
                    self.update_busy = false;
                    self.update_dismissed = false;
                    let version = release.version.clone();
                    self.update_state = UpdatePhase::Ready {
                        release,
                        path,
                        route,
                    };
                    self.show_toast(format!("发现新版本 v{version}，已准备好更新"));
                }
                UpdateEvent::Failed(message) => {
                    self.update_busy = false;
                    self.update_state = UpdatePhase::Failed(message);
                }
                UpdateEvent::ReleaseNotes { tag, result } => {
                    let expected_tag = format!("v{}", update::current_version_text());
                    if tag.eq_ignore_ascii_case(&expected_tag) {
                        self.changelog_loading = false;
                        match result {
                            Ok(notes) => {
                                self.changelog_notes = Some(notes);
                                self.changelog_error = None;
                            }
                            Err(message) => {
                                self.changelog_error = Some(message);
                            }
                        }
                    }
                }
            }
            ctx.request_repaint();
        }
    }

    fn poll_background(&mut self, ctx: &egui::Context) {
        while let Ok(outcome) = self.scan_rx.try_recv() {
            self.scanning = false;
            self.entries = outcome.entries;
            self.last_scan = Some(chrono::Utc::now().timestamp());
            self.status = outcome.message.clone();
            self.icon_load_until = Some(Instant::now() + std::time::Duration::from_secs(6));
            save_cache(&self.entries);
            ctx.request_repaint();
        }
        let mut got_icon = false;
        while let Ok(icon) = self.icon_rx.try_recv() {
            if icon.width > 0 && icon.height > 0 && icon.rgba.len() == icon.width * icon.height * 4 {
                let img = egui::ColorImage::from_rgba_unmultiplied(
                    [icon.width, icon.height],
                    &icon.rgba,
                );
                self.icons.insert(
                    icon.key.clone(),
                    ctx.load_texture(icon.key, img, egui::TextureOptions::LINEAR),
                );
                got_icon = true;
            }
        }
        if got_icon {
            self.icon_load_until = Some(Instant::now() + std::time::Duration::from_secs(2));
            ctx.request_repaint();
        }
    }

    fn tab_counts(&self) -> [usize; 8] {
        let mut c = [0usize; 8];
        for e in &self.entries {
            c[0] += 1;
            match e.category {
                Category::Game => c[1] += 1,
                Category::App => c[2] += 1,
                Category::Tool => c[3] += 1,
                Category::Media => c[4] += 1,
            }
            if e.source == crate::yyb::SOURCE
                && crate::yyb::package_from_args(&e.arguments).is_some()
            {
                c[5] += 1;
            }
            if e.favorite {
                c[6] += 1;
            }
            if e.last_launched.is_some() {
                c[7] += 1;
            }
        }
        c
    }

    fn tab_allows(&self, e: &AppEntry) -> bool {
        match self.tab {
            Tab::All | Tab::Settings => true,
            Tab::Game => e.category == Category::Game,
            Tab::App => e.category == Category::App,
            Tab::Tool => e.category == Category::Tool,
            Tab::Media => e.category == Category::Media,
            Tab::Yyb => {
                e.source == crate::yyb::SOURCE
                    && crate::yyb::package_from_args(&e.arguments).is_some()
            }
            Tab::Favorite => e.favorite,
            Tab::Recent => e.last_launched.is_some(),
        }
    }

    fn filtered(&self) -> Vec<(usize, u32)> {
        let mut out: Vec<(usize, u32)> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| self.tab_allows(e))
            .filter_map(|(i, e)| {
                let s = match_score(e, &self.query);
                if s > 0 {
                    Some((i, s))
                } else {
                    None
                }
            })
            .collect();

        if self.query.trim().is_empty() {
            out.sort_by(|(ai, _), (bi, _)| {
                let a = &self.entries[*ai];
                let b = &self.entries[*bi];
                if self.tab == Tab::Recent {
                    b.last_launched
                        .unwrap_or(0)
                        .cmp(&a.last_launched.unwrap_or(0))
                        .then(b.launch_count.cmp(&a.launch_count))
                } else {
                    b.favorite
                        .cmp(&a.favorite)
                        .then(b.launch_count.cmp(&a.launch_count))
                        .then(b.last_launched.unwrap_or(0).cmp(&a.last_launched.unwrap_or(0)))
                        .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                }
            });
        } else {
            out.sort_by(|(ai, sa), (bi, sb)| {
                sb.cmp(sa)
                    .then_with(|| self.entries[*ai].name.to_lowercase().cmp(&self.entries[*bi].name.to_lowercase()))
            });
        }
        out
    }

    fn launch(&mut self, idx: usize) {
        let Some(entry) = self.entries.get(idx).cloned() else {
            return;
        };
        #[cfg(windows)]
        {
            match crate::win::launch(&entry) {
                Ok(()) => {
                    let now = chrono::Utc::now().timestamp();
                    if let Some(e) = self.entries.get_mut(idx) {
                        e.launch_count += 1;
                        e.last_launched = Some(now);
                    }
                    save_cache(&self.entries);
                    if self.config.minimize_on_launch {
                        self.pending_minimize = true;
                    }
                    self.show_toast(format!("已启动：{}", entry.name));
                }
                Err(err) => {
                    self.show_toast(format!("启动失败：{} ({})", entry.name, err));
                }
            }
        }
        #[cfg(not(windows))]
        self.show_toast(format!("当前平台不支持启动：{}", entry.name));
    }

    fn open_directory(&mut self, idx: usize) {
        let Some(entry) = self.entries.get(idx).cloned() else {
            return;
        };
        #[cfg(windows)]
        match crate::win::reveal_in_explorer(&entry.target) {
            Ok(()) => self.show_toast(format!("已打开所在目录：{}", entry.name)),
            Err(err) => self.show_toast(format!("打开目录失败：{} ({})", entry.name, err)),
        }
        #[cfg(not(windows))]
        self.show_toast(format!("当前平台不支持打开目录：{}", entry.name));
    }

    fn open_add_dialog(&mut self) {
        self.show_add_dialog = true;
        self.add_dialog_error.clear();
        self.new_name.clear();
        self.new_path.clear();
        self.new_category = Category::App;
    }

    fn open_changelog(&mut self) {
        self.show_changelog = true;
        self.changelog_loading = true;
        self.changelog_error = None;
        self.changelog_notes = None;
        let tag = format!("v{}", update::current_version_text());
        update::spawn_release_notes(tag, self.update_tx.clone());
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        self.status = msg.clone();
        self.toast = Some((msg, Instant::now() + std::time::Duration::from_secs(3)));
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.show_add_dialog
            || self.show_changelog
            || self.show_update_dialog
            || self.hotkey_recording
        {
            return;
        }
        let (ctrl_k, esc, f5, f11, enter, left, right, up, down, tab) = ctx.input(|i| {
            (
                i.modifiers.ctrl && i.key_pressed(egui::Key::K),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::F5),
                i.key_pressed(egui::Key::F11),
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::Tab),
            )
        });

        if ctrl_k {
            self.tab = Tab::All;
            self.focus_search = true;
        }
        if f5 {
            self.start_scan();
        }
        if f11 {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if esc {
            if !self.query.is_empty() {
                self.query.clear();
                self.focus_search = true;
            } else {
                self.tab = Tab::All;
            }
        }
        if self.tab == Tab::Settings {
            return;
        }
        let list = self.filtered();
        if list.is_empty() {
            return;
        }
        let cols = self.column_count(ctx);
        let previous_selection = self.selected;
        if enter {
            if self.selected < list.len() {
                self.launch(list[self.selected].0);
            }
        } else if tab {
            self.selected = (self.selected + 1) % list.len();
        } else if down {
            self.selected = (self.selected + cols).min(list.len() - 1);
        } else if up {
            self.selected = self.selected.saturating_sub(cols);
        } else if right {
            self.selected = (self.selected + 1).min(list.len() - 1);
        } else if left {
            self.selected = self.selected.saturating_sub(1);
        }
        if self.selected != previous_selection {
            self.scroll_to_selected = true;
        }
    }

    fn column_count(&self, ctx: &egui::Context) -> usize {
        let avail = (ctx.screen_rect().width() - SIDEBAR_W - CONTENT_PAD_X * 2.0).max(1.0);
        let card_w = self.config.card_width.clamp(130.0, 240.0);
        ((avail + CARD_GAP_MIN) / (card_w + CARD_GAP_MIN))
            .floor()
            .max(1.0) as usize
    }

    fn render_header(&mut self, ctx: &egui::Context) {
        const HEADER_H: f32 = 64.0;
        let a = theme::accent(self.config.accent_index);
        let a2 = theme::accent_secondary(self.config.accent_index);
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::default()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(egui::Margin::ZERO),
            )
            .exact_height(HEADER_H)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                {
                    let p = ui.painter();
                    p.rect_filled(rect, 0.0, with_alpha(theme::PANEL, 248));
                    theme::gradient_h(
                        p,
                        Rect::from_min_max(
                            Pos2::new(rect.min.x, rect.max.y - 1.5),
                            Pos2::new(rect.max.x, rect.max.y),
                        ),
                        a,
                        a2,
                        0.0,
                    );
                    // 品牌区与主区域共用的纵向分界线：让顶部栏与下方侧栏形成同一条网格轴线。
                    let split_x = rect.min.x + SIDEBAR_W;
                    p.line_segment(
                        [
                            Pos2::new(split_x, rect.min.y + 16.0),
                            Pos2::new(split_x, rect.max.y - 16.0),
                        ],
                        Stroke::new(1.0_f32, with_alpha(theme::BORDER, 230)),
                    );
                }

                // 标题栏拖拽与双击最大化（底层交互，上层控件自动优先）
                let title_resp = ui.interact(
                    rect,
                    ui.make_persistent_id("desk_menu_titlebar"),
                    egui::Sense::click_and_drag(),
                );
                if title_resp.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if title_resp.double_clicked() {
                    self.maximized = !self.maximized;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(self.maximized));
                }

                // 左右分别留出与品牌区、主内容区一致的边距，搜索框在其可用区域内伸缩并居中。
                let inner = Rect::from_min_max(
                    Pos2::new(rect.min.x + 18.0, rect.min.y),
                    Pos2::new(rect.max.x - CONTENT_PAD_X, rect.max.y),
                );
                let query_empty = self.query.is_empty();
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                        // 品牌区：显式占位，避免徽标与标题文字相互重叠
                        let (brand_rect, _) = ui.allocate_exact_size(
                            Vec2::new(188.0, HEADER_H),
                            egui::Sense::hover(),
                        );
                        let logo_rect = Rect::from_min_size(
                            brand_rect.min + Vec2::new(0.0, 14.0),
                            Vec2::splat(36.0),
                        );
                        {
                            let p = ui.painter();
                            theme::glow_rect(p, logo_rect, 10.0, a, 2);
                            theme::round_rect(
                                p,
                                logo_rect,
                                10.0,
                                with_alpha(a, 32),
                                Stroke::new(1.0_f32, with_alpha(a, 150)),
                            );
                            crate::icons::draw(p, Icon::Home, logo_rect.shrink(9.0), a, 1.8);
                            p.text(
                                brand_rect.min + Vec2::new(46.0, 16.0),
                                egui::Align2::LEFT_TOP,
                                "DESK MENU",
                                FontId::proportional(17.0),
                                theme::TEXT,
                            );
                            p.text(
                                brand_rect.min + Vec2::new(46.0, 37.0),
                                egui::Align2::LEFT_TOP,
                                "HOME · APP LAUNCHER",
                                FontId::proportional(9.0),
                                a,
                            );
                        }
                        ui.add_space(18.0);

                        // 搜索框：在品牌区与右侧操作区之间伸展；超宽窗口中达到上限后居中，
                        // 避免右侧出现一大段被“甩”出去的空白。
                        let search_region_w = (ui.available_width() - HEADER_ACTIONS_W).max(180.0);
                        let search_w = search_region_w.min(SEARCH_MAX_W);
                        let search_extra = (search_region_w - search_w).max(0.0);
                        let search_left_gap = (search_extra * 0.5).floor();
                        ui.add_space(search_left_gap);
                        ui.allocate_ui_with_layout(
                            Vec2::new(search_w, HEADER_H),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                let focused = ui.ctx().memory(|m| {
                                    m.has_focus(egui::Id::new(SEARCH_ID))
                                });
                                let mut clear_query = false;

                                // 搜索栏本身固定为 36px 高的单行圆角条：
                                // 图标、输入区、快捷键/清空按钮都在同一条水平中线上，
                                // 不再依赖 Frame 的内部高度，因此输入文字前后高度都不会跳动。
                                let (bar_rect, bar_resp) = ui.allocate_exact_size(
                                    Vec2::new(search_w, SEARCH_H),
                                    egui::Sense::click(),
                                );
                                let bar_hovered = bar_resp.hovered();
                                theme::glow_rect(
                                    ui.painter(),
                                    bar_rect,
                                    10.0,
                                    theme::SHADOW,
                                    1,
                                );
                                let stroke = if focused {
                                    Stroke::new(1.3_f32, with_alpha(a, 230))
                                } else if bar_hovered {
                                    Stroke::new(1.0_f32, with_alpha(a, 155))
                                } else {
                                    Stroke::new(1.0_f32, with_alpha(a, 95))
                                };
                                theme::round_rect(ui.painter(), bar_rect, 10.0, theme::INPUT, stroke);

                                let icon_rect = Rect::from_center_size(
                                    Pos2::new(bar_rect.min.x + 24.0, bar_rect.center().y),
                                    Vec2::splat(16.0),
                                );
                                crate::icons::draw(
                                    ui.painter(),
                                    Icon::Search,
                                    icon_rect,
                                    if focused { a } else { theme::TEXT_MUTED },
                                    1.6,
                                );

                                let text_left = bar_rect.min.x + 42.0;
                                let right_reserve = if query_empty { 80.0 } else { 38.0 };
                                let text_right = bar_rect.max.x - right_reserve;
                                let text_w = (text_right - text_left).max(20.0);
                                let text_rect = Rect::from_center_size(
                                    Pos2::new(
                                        (text_left + text_right) * 0.5,
                                        bar_rect.center().y,
                                    ),
                                    Vec2::new(text_w, 24.0),
                                );
                                let tb = egui::TextEdit::singleline(&mut self.query)
                                    .id(egui::Id::new(SEARCH_ID))
                                    .hint_text("搜索应用、软件，或输入拼音首字母…")
                                    .font(FontId::proportional(13.5))
                                    .frame(false)
                                    .vertical_align(egui::Align::Center);
                                let text_resp = ui
                                    .scope_builder(
                                        egui::UiBuilder::new()
                                            .max_rect(text_rect)
                                            .layout(egui::Layout::left_to_right(
                                                egui::Align::Center,
                                            )),
                                        |ui| ui.add_sized([text_w, 24.0], tb),
                                    )
                                    .inner;

                                if query_empty {
                                    let kr = Rect::from_center_size(
                                        Pos2::new(bar_rect.max.x - 36.0, bar_rect.center().y),
                                        Vec2::new(48.0, 20.0),
                                    );
                                    theme::round_rect(
                                        ui.painter(),
                                        kr,
                                        6.0,
                                        theme::PANEL_ALT,
                                        Stroke::new(1.0_f32, with_alpha(theme::BORDER, 220)),
                                    );
                                    ui.painter().text(
                                        kr.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "Ctrl K",
                                        FontId::proportional(9.8),
                                        theme::TEXT_MUTED,
                                    );
                                } else {
                                    let clear_rect = Rect::from_center_size(
                                        Pos2::new(bar_rect.max.x - 22.0, bar_rect.center().y),
                                        Vec2::splat(26.0),
                                    );
                                    let clear_resp = ui
                                        .interact(
                                            clear_rect,
                                            ui.make_persistent_id("desk_menu_search_clear"),
                                            egui::Sense::click(),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if clear_resp.hovered() {
                                        theme::round_rect(
                                            ui.painter(),
                                            clear_rect,
                                            7.0,
                                            with_alpha(a, 16),
                                            Stroke::NONE,
                                        );
                                    }
                                    crate::icons::draw(
                                        ui.painter(),
                                        Icon::Close,
                                        clear_rect.shrink(6.5),
                                        if clear_resp.hovered() {
                                            a
                                        } else {
                                            theme::TEXT_MUTED
                                        },
                                        1.6,
                                    );
                                    if clear_resp.clicked() {
                                        clear_query = true;
                                    }
                                }

                                if clear_query {
                                    self.query.clear();
                                    ui.ctx().memory_mut(|m| m.request_focus(egui::Id::new(SEARCH_ID)));
                                } else if text_resp.clicked() || bar_resp.clicked() || self.focus_search {
                                    self.focus_search = false;
                                    ui.ctx().memory_mut(|m| m.request_focus(egui::Id::new(SEARCH_ID)));
                                }
                            },
                        );
                        ui.add_space(search_extra - search_left_gap);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
                            if theme::icon_button(ui, Icon::Close, "隐藏到系统托盘", false, a, true).clicked() {
                                self.hide_to_tray(ctx);
                            }
                            let max_icon = if self.maximized { Icon::Restore } else { Icon::Maximize };
                            if theme::icon_button(
                                ui,
                                max_icon,
                                if self.maximized { "还原窗口" } else { "最大化" },
                                false,
                                a,
                                false,
                            )
                            .clicked()
                            {
                                self.maximized = !self.maximized;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(self.maximized));
                            }
                            if theme::icon_button(ui, Icon::Minimize, "最小化", false, a, false).clicked() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                            }
                            ui.add_space(8.0);
                            if theme::icon_button(
                                ui,
                                Icon::Pin,
                                "窗口置顶",
                                self.config.always_on_top,
                                a,
                                false,
                            )
                            .clicked()
                            {
                                self.config.always_on_top = !self.config.always_on_top;
                                save_config(&self.config);
                                ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                                    if self.config.always_on_top {
                                        egui::WindowLevel::AlwaysOnTop
                                    } else {
                                        egui::WindowLevel::Normal
                                    },
                                ));
                            }
                            if theme::icon_button(ui, Icon::Refresh, "重新扫描 (F5)", false, a, false)
                                .clicked()
                            {
                                self.start_scan();
                            }
                            ui.add_space(12.0);
                            let now = chrono::Local::now();
                            let (clock_rect, _) = ui.allocate_exact_size(
                                Vec2::new(96.0, HEADER_H),
                                egui::Sense::hover(),
                            );
                            {
                                let p = ui.painter();
                                p.text(
                                    clock_rect.min + Vec2::new(0.0, 15.0),
                                    egui::Align2::LEFT_TOP,
                                    now.format("%H:%M").to_string(),
                                    FontId::proportional(16.0),
                                    theme::TEXT,
                                );
                                p.text(
                                    clock_rect.min + Vec2::new(0.0, 37.0),
                                    egui::Align2::LEFT_TOP,
                                    now.format("%Y-%m-%d %a").to_string(),
                                    FontId::proportional(10.0),
                                    theme::TEXT_MUTED,
                                );
                                let sep_x = clock_rect.min.x - 12.0;
                                p.line_segment(
                                    [
                                        Pos2::new(sep_x, rect.min.y + 16.0),
                                        Pos2::new(sep_x, rect.max.y - 16.0),
                                    ],
                                    Stroke::new(1.0_f32, with_alpha(theme::BORDER, 210)),
                                );
                            }
                            ui.add_space(24.0);
                        });
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let a = theme::accent(self.config.accent_index);
        let a2 = theme::accent_secondary(self.config.accent_index);
        let counts = self.tab_counts();
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(SIDEBAR_W)
            .frame(
                egui::Frame::default()
                    .fill(with_alpha(theme::PANEL, 250))
                    .stroke(Stroke::new(1.0_f32, with_alpha(theme::BORDER, 235)))
                    .inner_margin(egui::Margin::symmetric(12, 14)),
            )
            .show(ctx, |ui| {
                let compact_sidebar = ui.available_height() < 540.0;
                let tab_gap = if compact_sidebar { 2.0 } else { 4.0 };
                let section_gap = if compact_sidebar { 10.0 } else { 14.0 };
                let row_h = if compact_sidebar { 36.0 } else { 38.0 };
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.label(
                    RichText::new("分类导航")
                        .font(FontId::proportional(11.0))
                        .color(theme::TEXT_MUTED)
                        .strong(),
                );
                ui.add_space(10.0);

                let tabs = [
                    (Tab::All, counts[0]),
                    (Tab::Yyb, counts[5]),
                    (Tab::Game, counts[1]),
                    (Tab::App, counts[2]),
                    (Tab::Tool, counts[3]),
                    (Tab::Media, counts[4]),
                    (Tab::Favorite, counts[6]),
                    (Tab::Recent, counts[7]),
                ];
                for (tab, count) in tabs {
                    let active = self.tab == tab;
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), row_h),
                        egui::Sense::click(),
                    );
                    let hovered = resp.hovered();
                    let fill = if active {
                        with_alpha(a, 30)
                    } else if hovered {
                        with_alpha(a, 16)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if active {
                        Stroke::new(1.0_f32, with_alpha(a, 140))
                    } else if hovered {
                        Stroke::new(1.0_f32, with_alpha(a, 65))
                    } else {
                        Stroke::NONE
                    };
                    theme::round_rect(ui.painter(), rect, 9.0, fill, stroke);
                    if active {
                        let bar = Rect::from_min_max(
                            Pos2::new(rect.min.x, rect.center().y - 11.0),
                            Pos2::new(rect.min.x + 3.0, rect.center().y + 11.0),
                        );
                        theme::gradient_h(ui.painter(), bar, a, a2, 1.5);
                    }
                    let icon_color = if active {
                        a
                    } else if hovered {
                        theme::TEXT
                    } else {
                        theme::TEXT_MUTED
                    };
                    crate::icons::draw(
                        ui.painter(),
                        Icon::for_tab(tab),
                        Rect::from_min_size(
                            Pos2::new(rect.min.x + 12.0, rect.center().y - 9.5),
                            Vec2::splat(18.0),
                        ),
                        icon_color,
                        1.55,
                    );
                    ui.painter().text(
                        Pos2::new(rect.min.x + 39.0, rect.center().y - 9.5),
                        egui::Align2::LEFT_TOP,
                        tab.label(),
                        FontId::proportional(13.3),
                        if active {
                            theme::TEXT
                        } else if hovered {
                            theme::TEXT
                        } else {
                            theme::TEXT_DIM
                        },
                    );
                    let cnt_rect = Rect::from_min_size(
                        Pos2::new(rect.max.x - 42.0, rect.center().y - 9.0),
                        Vec2::new(32.0, 18.0),
                    );
                    theme::round_rect(
                        ui.painter(),
                        cnt_rect,
                        9.0,
                        if active {
                            a
                        } else {
                            with_alpha(theme::TEXT_MUTED, 24)
                        },
                        Stroke::NONE,
                    );
                    ui.painter().text(
                        cnt_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        count.to_string(),
                        FontId::proportional(10.5),
                        if active { theme::ON_ACCENT } else { theme::TEXT_MUTED },
                    );
                    if resp.clicked() {
                        self.tab = tab;
                        self.selected = 0;
                    }
                    ui.add_space(tab_gap);
                }

                ui.add_space(section_gap);
                let line = ui.cursor().min;
                ui.painter().line_segment(
                    [line, Pos2::new(line.x + ui.available_width(), line.y)],
                    Stroke::new(1.0_f32, with_alpha(theme::BORDER, 200)),
                );
                ui.add_space(section_gap);
                ui.label(
                    RichText::new("系统")
                        .font(FontId::proportional(11.0))
                        .color(theme::TEXT_MUTED)
                        .strong(),
                );
                ui.add_space(10.0);

                let settings_active = self.tab == Tab::Settings;
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), row_h),
                    egui::Sense::click(),
                );
                let hovered = resp.hovered();
                theme::round_rect(
                    ui.painter(),
                    rect,
                    9.0,
                    if settings_active {
                        with_alpha(a, 30)
                    } else if hovered {
                        with_alpha(a, 16)
                    } else {
                        Color32::TRANSPARENT
                    },
                    if settings_active {
                        Stroke::new(1.0_f32, with_alpha(a, 140))
                    } else if hovered {
                        Stroke::new(1.0_f32, with_alpha(a, 65))
                    } else {
                        Stroke::NONE
                    },
                );
                if settings_active {
                    let bar = Rect::from_min_max(
                        Pos2::new(rect.min.x, rect.center().y - 11.0),
                        Pos2::new(rect.min.x + 3.0, rect.center().y + 11.0),
                    );
                    theme::gradient_h(ui.painter(), bar, a, a2, 1.5);
                }
                crate::icons::draw(
                    ui.painter(),
                    Icon::Settings,
                    Rect::from_min_size(
                        Pos2::new(rect.min.x + 12.0, rect.center().y - 9.5),
                        Vec2::splat(18.0),
                    ),
                    if settings_active { a } else { theme::TEXT_MUTED },
                    1.55,
                );
                ui.painter().text(
                    Pos2::new(rect.min.x + 39.0, rect.center().y - 9.5),
                    egui::Align2::LEFT_TOP,
                    "设置与目录",
                    FontId::proportional(13.3),
                    if settings_active {
                        theme::TEXT
                    } else {
                        theme::TEXT_DIM
                    },
                );
                if resp.clicked() {
                    self.tab = Tab::Settings;
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing =
                        egui::vec2(0.0, if compact_sidebar { 5.0 } else { 7.0 });
                    self.render_version_update_row(ui);
                    ui.label(
                        RichText::new("Ctrl+K 搜索  ·  Enter 启动")
                            .font(FontId::proportional(10.0))
                            .color(theme::TEXT_MUTED),
                    );
                    render_f5_hint_row(ui);
                    ui.add_space(10.0);
                    if let Some(ts) = self.last_scan.as_ref().filter(|_| !compact_sidebar) {
                        let t = chrono::DateTime::from_timestamp(*ts, 0)
                            .map(|d| d.with_timezone(&chrono::Local).format("%H:%M:%S").to_string())
                            .unwrap_or_default();
                        ui.label(
                            RichText::new(format!("上次扫描 {}", t))
                                .font(FontId::proportional(10.0))
                                .color(theme::TEXT_MUTED),
                        );
                    }
                    ui.label(
                        RichText::new(format!("共 {} 个应用", self.entries.len()))
                        .font(FontId::proportional(11.5))
                            .strong()
                            .color(theme::TEXT_DIM),
                    );
                });
            });
    }

    fn render_main(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(theme::BG))
            .show(ctx, |ui| {
                // 背景先铺满整个主区域（包括左右留白与滚动条区域），再在内部缩进排版内容。
                theme::paint_backdrop(ui, theme::accent(self.config.accent_index), theme::accent_secondary(self.config.accent_index));
                let full_rect = ui.max_rect();
                let content_rect = Rect::from_min_max(
                    Pos2::new(full_rect.min.x + CONTENT_PAD_X, full_rect.min.y),
                    Pos2::new(full_rect.max.x - CONTENT_PAD_X, full_rect.max.y),
                );
                let mut scroll_top: Option<f32> = None;
                let list = self.filtered();
                ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                    if self.tab == Tab::Settings {
                        self.render_settings(ui);
                        return;
                    }
                let a = theme::accent(self.config.accent_index);
                let a2 = theme::accent_secondary(self.config.accent_index);
                let hint_text = "点击卡片即可启动";
                let hint_font = FontId::proportional(11.2);
                let hint_w = if list.is_empty() {
                    0.0
                } else {
                    ui.painter()
                        .layout_no_wrap(hint_text.to_owned(), hint_font.clone(), theme::TEXT_MUTED)
                        .size()
                        .x
                };
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 0.0);
                    // 先占用装饰条的位置，再排标题，避免装饰条压到侧栏边界或文字。
                    let (bar, _) =
                        ui.allocate_exact_size(Vec2::new(4.0, 24.0), egui::Sense::hover());
                    theme::gradient_h(ui.painter(), bar, a, a2, 2.0);
                    ui.label(
                        RichText::new(self.tab.label())
                            .font(FontId::proportional(22.0))
                            .strong()
                            .color(theme::TEXT),
                    );
                    theme::badge(ui, &list.len().to_string(), a);
                    if !self.query.trim().is_empty() {
                        let result_font = FontId::proportional(12.2);
                        let result_text = format!("“{}” 的搜索结果", self.query.trim());
                        let reserved = 116.0
                            + 16.0
                            + if list.is_empty() {
                                0.0
                            } else {
                                12.0 + hint_w + 12.0
                            };
                        let max_text_w = (ui.available_width() - reserved).max(0.0);
                        let shown = fit_text(ui, &result_text, result_font.clone(), max_text_w);
                        if !shown.is_empty() {
                            ui.label(
                                RichText::new(shown)
                                    .font(result_font)
                                    .color(theme::TEXT_DIM),
                            );
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(12.0, 0.0);
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(116.0, 32.0), egui::Sense::click());
                        let hovered = resp.hovered();
                        let fill = if hovered { theme::accent_hover(a) } else { a };
                        theme::round_rect(
                            ui.painter(),
                            rect,
                            9.0,
                            fill,
                            Stroke::new(1.0_f32, with_alpha(a, 225)),
                        );
                        let label_font = FontId::proportional(12.5);
                        let label_w = ui
                            .painter()
                            .layout_no_wrap("添加应用".to_string(), label_font.clone(), theme::ON_ACCENT)
                            .size()
                            .x;
                        let icon_size = 12.0;
                        let icon_gap = 8.0;
                        let content_w = icon_size + icon_gap + label_w;
                        let content_x = rect.center().x - content_w * 0.5;
                        crate::icons::draw(
                            ui.painter(),
                            Icon::Plus,
                            Rect::from_center_size(
                                Pos2::new(content_x + icon_size * 0.5, rect.center().y - 0.5),
                                Vec2::splat(icon_size),
                            ),
                            theme::ON_ACCENT,
                            1.8,
                        );
                        ui.painter().text(
                            Pos2::new(content_x + icon_size + icon_gap, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            "添加应用",
                            label_font,
                            theme::ON_ACCENT,
                        );
                        if resp.clicked() {
                            self.open_add_dialog();
                        }
                        if !list.is_empty() {
                            ui.label(
                                RichText::new(hint_text)
                                    .font(hint_font)
                                    .color(theme::TEXT_MUTED),
                            );
                        }
                    });
                });
                ui.add_space(14.0);

                if self.selected >= list.len() {
                    self.selected = 0;
                }
                scroll_top = Some(ui.cursor().top());
                if list.is_empty() {
                    self.render_empty(ui);
                }
                });

                let Some(scroll_top) = scroll_top else {
                    return;
                };
                if list.is_empty() {
                    return;
                }
                let a = theme::accent(self.config.accent_index);
                let base_card_w = self.config.card_width.clamp(130.0, 240.0);
                let cols = self.column_count(ctx);
                let scroll_rect = Rect::from_min_max(
                    Pos2::new(full_rect.min.x, scroll_top),
                    full_rect.max,
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("main_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let inner_w = (ui.available_width() - CONTENT_PAD_X * 2.0).max(1.0);
                            let (card_w, inset) = grid_metrics(inner_w, cols, base_card_w);
                            for (row_i, row) in list.chunks(cols).enumerate() {
                                let contains_selection = self.selected >= row_i * cols
                                    && self.selected < (row_i + 1) * cols;
                                let row_response = ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = CARD_GAP_MIN;
                                    ui.add_space(CONTENT_PAD_X);
                                    if inset > 0.5 {
                                        ui.add_space(inset);
                                    }
                                    for (col_i, (idx, _score)) in row.iter().enumerate() {
                                        let pos = row_i * cols + col_i;
                                        let selected = pos == self.selected;
                                        self.render_card(ui, *idx, selected, card_w, CARD_H, a);
                                    }
                                });
                                if contains_selection && self.scroll_to_selected {
                                    ui.scroll_to_rect(row_response.response.rect, Some(egui::Align::Center));
                                    self.scroll_to_selected = false;
                                }
                                ui.add_space(CARD_GAP_MIN);
                            }
                            ui.add_space(20.0);
                        });
                });
            });
    }

    fn render_card(&mut self, ui: &mut egui::Ui, idx: usize, selected: bool, w: f32, h: f32, a: Color32) {
        let entry = self.entries[idx].clone();
        let cat = entry.category;
        let cat_color = cat.color();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::click());
        let hovered = resp.hovered() || selected;
        let fill = if selected {
            theme::CARD_ACTIVE
        } else if resp.hovered() {
            theme::CARD_HOVER
        } else {
            theme::CARD
        };
        let stroke = if selected {
            Stroke::new(1.6_f32, a)
        } else if resp.hovered() {
            Stroke::new(1.1_f32, with_alpha(a, 165))
        } else {
            Stroke::new(1.0_f32, theme::BORDER)
        };
        let p = ui.painter();
        // 奶油色卡片用柔和的暖棕投影建立层次，悬停时投影稍深。
        theme::glow_rect(
            p,
            rect,
            14.0,
            theme::mix(theme::SHADOW, cat_color, 0.18),
            if hovered { 3 } else { 1 },
        );
        theme::round_rect(p, rect, 14.0, fill, stroke);
        if resp.hovered() {
            // 悬停时先处理整卡交互，再在底部独立操作区给出启动提示。
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        // 顶部柔和分类色条
        let accent_bar = Rect::from_min_max(
            rect.min + Vec2::new(14.0, 0.5),
            Pos2::new(rect.max.x - 14.0, rect.min.y + 2.5),
        );
        theme::gradient_h(p, accent_bar, cat_color, a, 1.0);

        // 图标玻璃背板
        let plate_size = 80.0;
        let plate = Rect::from_min_size(
            rect.min + Vec2::new((w - plate_size) / 2.0, 16.0),
            Vec2::splat(plate_size),
        );
        theme::round_rect(p, plate, 18.0, with_alpha(cat_color, 30), Stroke::NONE);
        theme::round_rect(p, plate.shrink(6.0), 14.0, with_alpha(a, 16), Stroke::NONE);
        theme::round_rect(
            p,
            plate,
            18.0,
            Color32::TRANSPARENT,
            Stroke::new(1.0_f32, with_alpha(cat_color, if hovered { 180 } else { 110 })),
        );

        let icon_size = 52.0;
        let icon_rect = Rect::from_min_size(
            plate.center() - Vec2::splat(icon_size / 2.0),
            Vec2::splat(icon_size),
        );
        let key = entry.icon_key();
        if let Some(tex) = self.icons.get(&key) {
            p.image(
                tex.id(),
                icon_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            crate::icons::draw(
                p,
                category_icon(cat),
                plate.shrink(25.0),
                with_alpha(cat_color, 185),
                1.4,
            );
            let ch = entry.name.chars().next().unwrap_or('?').to_string();
            p.text(
                plate.center() + Vec2::new(0.0, 24.0),
                egui::Align2::CENTER_CENTER,
                ch,
                FontId::proportional(10.0),
                cat_color,
            );
        }

        // 底部操作区：与正文之间用细分隔线隔开，启动提示与星标各占一侧，互不遮挡。
        let footer_y = rect.max.y - 30.0;
        p.line_segment(
            [
                Pos2::new(rect.min.x + 12.0, footer_y),
                Pos2::new(rect.max.x - 12.0, footer_y),
            ],
            Stroke::new(1.0_f32, with_alpha(theme::BORDER, 185)),
        );

        let footer_center_y = footer_y + 15.0;
        if resp.hovered() {
            crate::icons::draw(
                p,
                Icon::Play,
                Rect::from_min_size(
                    Pos2::new(rect.min.x + 12.0, footer_center_y - 6.0),
                    Vec2::splat(12.0),
                ),
                a,
                1.2,
            );
            p.text(
                Pos2::new(rect.min.x + 30.0, footer_center_y),
                egui::Align2::LEFT_CENTER,
                "启动",
                FontId::proportional(11.0),
                a,
            );
        }

        // 收藏星标
        let star_rect = Rect::from_center_size(
            Pos2::new(rect.max.x - 22.0, footer_center_y),
            Vec2::splat(22.0),
        );
        let star_id = ui.make_persistent_id(("star", entry.id.clone()));
        let star_resp = ui.interact(star_rect, star_id, egui::Sense::click());
        if entry.favorite || star_resp.hovered() {
            theme::round_rect(
                p,
                star_rect,
                7.0,
                with_alpha(theme::STAR, 24),
                Stroke::new(
                    1.0_f32,
                    with_alpha(theme::STAR, if entry.favorite { 100 } else { 65 }),
                ),
            );
        }
        let star_color = if entry.favorite {
            theme::STAR
        } else if star_resp.hovered() {
            theme::STAR
        } else {
            with_alpha(theme::TEXT_MUTED, 180)
        };
        crate::icons::draw(
            p,
            if entry.favorite { Icon::StarFilled } else { Icon::Star },
            star_rect.shrink(3.0),
            star_color,
            1.55,
        );
        let star_resp = star_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if star_resp.clicked() {
            if let Some(e) = self.entries.get_mut(idx) {
                e.favorite = !e.favorite;
            }
            save_cache(&self.entries);
        }

        // 名称
        let name_font = FontId::proportional(14.0);
        let name = fit_text(ui, &entry.name, name_font.clone(), w - 24.0);
        p.text(
            Pos2::new(rect.center().x, rect.min.y + 101.0),
            egui::Align2::CENTER_TOP,
            name,
            name_font,
            theme::TEXT,
        );

        // 分类徽章
        let badge_rect = Rect::from_min_size(
            rect.min + Vec2::new(12.0, 125.0),
            Vec2::new(36.0, 19.0),
        );
        theme::round_rect(
            p,
            badge_rect,
            6.0,
            with_alpha(cat_color, 32),
            Stroke::new(1.0_f32, with_alpha(cat_color, 120)),
        );
        p.text(
            badge_rect.center(),
            egui::Align2::CENTER_CENTER,
            cat.label(),
            FontId::proportional(10.3),
            cat_color,
        );

        // 不再展示“开始菜单 / 桌面快捷方式 / 应用宝”等来源；只保留实际使用次数。
        if entry.launch_count > 0 {
            let info_font = FontId::proportional(10.2);
            let info = format!("已启动 {} 次", entry.launch_count);
            let info = fit_text(ui, &info, info_font.clone(), w - 68.0);
            p.text(
                Pos2::new(rect.min.x + 56.0, badge_rect.center().y),
                egui::Align2::LEFT_CENTER,
                info,
                info_font,
                theme::TEXT_MUTED,
            );
        }

        // 副标题：路径或描述
        if self.config.show_description {
            let sub = if !entry.description.is_empty() {
                entry.description.clone()
            } else {
                entry.target.clone()
            };
            let sub_font = FontId::proportional(10.2);
            let sub = fit_text(ui, &sub, sub_font.clone(), w - 24.0);
            p.text(
                Pos2::new(rect.min.x + 12.0, rect.min.y + 149.0),
                egui::Align2::LEFT_TOP,
                sub,
                sub_font,
                theme::TEXT_MUTED,
            );
        }

        // 右键菜单：启动 / 打开目录。整张卡片与收藏星标区域都可触发。
        let mut menu_action: Option<CardMenuAction> = None;
        resp.context_menu(|ui| card_context_menu(ui, a, &mut menu_action));
        star_resp.context_menu(|ui| card_context_menu(ui, a, &mut menu_action));
        match menu_action {
            Some(CardMenuAction::Launch) => self.launch(idx),
            Some(CardMenuAction::OpenDirectory) => self.open_directory(idx),
            None => {}
        }

        if resp.clicked() && !star_resp.clicked() {
            self.launch(idx);
        }
    }

    fn render_empty(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(120.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(54.0, 54.0), egui::Sense::hover());
            crate::icons::draw(
                ui.painter(),
                Icon::Search,
                rect,
                with_alpha(theme::accent(self.config.accent_index), 210),
                2.0,
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new(if self.query.trim().is_empty() {
                    "这里还没有应用"
                } else {
                    "没有找到匹配的应用"
                })
                .font(FontId::proportional(18.0))
                .color(theme::TEXT),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("试试其他关键词或拼音首字母，也可以在设置中添加扫描目录")
                    .font(FontId::proportional(12.0))
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(16.0);
            if theme::subtle_button(ui, "重新扫描").clicked() {
                self.start_scan();
            }
        });
    }

    fn render_footer(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("footer")
            .frame(
                egui::Frame::default()
                    .fill(with_alpha(theme::PANEL, 250))
                    .stroke(Stroke::new(1.0_f32, with_alpha(theme::BORDER, 235)))
                    .inner_margin(egui::Margin::symmetric(CONTENT_PAD_X as i8, 7)),
            )
            .exact_height(32.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let a = theme::accent(self.config.accent_index);
                    let dot = Rect::from_min_size(ui.cursor().min + Vec2::new(0.0, 6.0), Vec2::splat(6.0));
                    ui.painter().circle_filled(dot.center(), 7.0, with_alpha(a, 45));
                    ui.painter().circle_filled(dot.center(), 3.0, a);
                    ui.add_space(10.0);
                    let text = if self.scanning {
                        "正在扫描…".to_string()
                    } else if let Some((msg, until)) = &self.toast {
                        if Instant::now() < *until {
                            msg.clone()
                        } else {
                            self.status.clone()
                        }
                    } else {
                        self.status.clone()
                    };
                    let hint_font = FontId::proportional(10.5);
                    let hint_w = ui
                        .painter()
                        .layout_no_wrap(
                            "方向键 选择  ·  Enter 启动  ·  Ctrl+K 搜索  ·  F5 刷新  ·  F11 全屏"
                                .to_owned(),
                            hint_font.clone(),
                            theme::TEXT_MUTED,
                        )
                        .size()
                        .x;
                    let max_status_w = (ui.available_width() - hint_w - 28.0).max(80.0);
                    let status_font = FontId::proportional(11.2);
                    let text = fit_text(ui, &text, status_font.clone(), max_status_w);
                    ui.label(RichText::new(text).font(status_font).color(theme::TEXT_DIM));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("方向键 选择  ·  Enter 启动  ·  Ctrl+K 搜索  ·  F5 刷新  ·  F11 全屏")
                                .font(hint_font)
                                .color(theme::TEXT_MUTED),
                        );
                    });
                });
            });
    }

    fn render_settings(&mut self, ui: &mut egui::Ui) {
        let a = theme::accent(self.config.accent_index);
        let a2 = theme::accent_secondary(self.config.accent_index);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 0.0);
            let (bar, _) = ui.allocate_exact_size(Vec2::new(4.0, 24.0), egui::Sense::hover());
            theme::gradient_h(ui.painter(), bar, a, a2, 2.0);
            ui.label(
                RichText::new("设置")
                    .font(FontId::proportional(22.0))
                    .strong()
                    .color(theme::TEXT),
            );
            ui.label(
                RichText::new("自定义外观、扫描目录与应用条目")
                    .font(FontId::proportional(12.2))
                    .color(theme::TEXT_MUTED),
            );
        });
        ui.add_space(10.0);

        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // 设置卡片与主界面网格同宽：不再把内容锁在左侧，右侧也不留下生硬的空白。
                let panel_w = ui.available_width();
                ui.scope(|ui| {
                    ui.set_width(panel_w);
                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);

                    section(
                        ui,
                        "启动与托盘",
                        "开机自启与后台驻留设置",
                        a,
                        |ui| self.render_startup_settings(ui, a),
                    );
                    ui.add_space(10.0);

                    section(
                        ui,
                        "快捷键",
                        "全局唤出与隐藏 · 按一次打开，再按一次隐藏",
                        a,
                        |ui| self.render_hotkey_settings(ui, a),
                    );
                    ui.add_space(10.0);

                    section(
                        ui,
                        "外观风格",
                        "主题色、卡片密度与显示选项",
                        a,
                        |ui| self.render_appearance_settings(ui, a),
                    );
                    ui.add_space(10.0);

                    section(
                        ui,
                        "自定义扫描目录",
                        "添加游戏安装盘或软件目录，自动纳入扫描",
                        a,
                        |ui| self.render_directory_settings(ui, a),
                    );
                    ui.add_space(10.0);

                    section(
                        ui,
                        "手动添加应用",
                        "直接指定名称、路径与分类",
                        a,
                        |ui| self.render_manual_add_settings(ui, a),
                    );
                    ui.add_space(10.0);

                    section(
                        ui,
                        "排除关键词",
                        "逗号分隔，命中的条目不会出现在列表中",
                        a,
                        |ui| self.render_exclude_settings(ui, a),
                    );
                    ui.add_space(10.0);

                    section(
                        ui,
                        "数据管理",
                        "重新扫描、查看本地配置或清理启动记录",
                        a,
                        |ui| self.render_data_settings(ui, a),
                    );
                    ui.add_space(10.0);

                    section(
                        ui,
                        "软件更新",
                        "检查新版本 · 应用内下载进度 · GitHub Release 更新日志",
                        a,
                        |ui| self.render_update_settings(ui, a),
                    );
                    ui.add_space(20.0);
                });
            });
    }

    fn render_startup_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        let enabled = self.config.auto_start;
        ui.horizontal(|ui| {
            if theme::toggle_chip(ui, enabled, "开机自动启动", a).clicked() {
                let desired = !enabled;
                match crate::autostart::apply(desired) {
                    Ok(()) => {
                        self.config.auto_start = desired;
                        save_config(&self.config);
                        self.show_toast(if desired {
                            "已开启开机自动启动"
                        } else {
                            "已关闭开机自动启动"
                        });
                    }
                    Err(message) => {
                        self.show_toast(format!("开机自启设置失败：{message}"));
                    }
                }
            }
            ui.label(
                RichText::new("登录 Windows 后在系统托盘自动运行，默认开启")
                    .font(FontId::proportional(11.5))
                    .color(theme::TEXT_MUTED),
            );
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new("关闭主窗口时隐藏到系统托盘；左键点击托盘图标恢复窗口，右键菜单可退出。")
                .font(FontId::proportional(11.5))
                .color(theme::TEXT_MUTED),
        );
    }

    fn render_hotkey_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        let enabled = self.config.hotkey_enabled;
        let recording = self.hotkey_recording;
        let mut toggle = false;
        let mut begin = false;
        let mut cancel = false;
        let mut reset = false;

        ui.horizontal(|ui| {
            if theme::toggle_chip(ui, enabled, "启用全局快捷键", a).clicked() {
                toggle = true;
            }
            ui.label(
                RichText::new("在其他窗口或托盘后台时也可以唤出 Desk Menu")
                    .font(FontId::proportional(11.5))
                    .color(theme::TEXT_MUTED),
            );
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            field_label(ui, "显示 / 隐藏", 84.0);
            let label = if recording {
                "请按下 Ctrl / Alt / Shift + 按键…"
            } else {
                self.config.hotkey.as_str()
            };
            let width = if recording { 278.0 } else { 188.0 };
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(width, 34.0), egui::Sense::click());
            let hovered = !recording && resp.hovered();
            theme::round_rect(
                ui.painter(),
                rect,
                8.0,
                theme::INPUT,
                Stroke::new(
                    if recording { 1.5_f32 } else { 1.0_f32 },
                    with_alpha(a, if recording || hovered { 190 } else { 85 }),
                ),
            );
            ui.painter().text(
                Pos2::new(rect.min.x + 12.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                FontId::proportional(12.5),
                if recording { a } else { theme::TEXT },
            );
            if !recording && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                begin = true;
            }
            if recording {
                if theme::action_button(ui, "取消录制", 88.0, a, false).clicked() {
                    cancel = true;
                }
            } else {
                if theme::action_button(ui, "修改快捷键", 104.0, a, false).clicked() {
                    begin = true;
                }
                if self.config.hotkey != "Ctrl+Alt+Space"
                    && theme::action_button(ui, "恢复默认", 88.0, a, false).clicked()
                {
                    reset = true;
                }
            }
        });
        ui.add_space(8.0);
        if let Some(message) = &self.hotkey_error {
            ui.label(
                RichText::new(format!("快捷键未生效：{message}"))
                    .font(FontId::proportional(11.5))
                    .color(theme::DANGER),
            );
        } else if recording {
            ui.label(
                RichText::new("正在录制：按下组合键后立即生效，按 Esc 取消。")
                    .font(FontId::proportional(11.5))
                    .color(a),
            );
        } else if enabled {
            ui.label(
                RichText::new(format!("全局快捷键 {} 已生效", self.config.hotkey))
                    .font(FontId::proportional(11.5))
                    .color(theme::TEXT_MUTED),
            );
        } else {
            ui.label(
                RichText::new("全局快捷键已关闭")
                    .font(FontId::proportional(11.5))
                    .color(theme::TEXT_MUTED),
            );
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("支持字母、数字、F1–F12、空格、Enter、方向键等；至少包含一个 Ctrl、Alt 或 Shift。")
                .font(FontId::proportional(11.0))
                .color(theme::TEXT_MUTED),
        );

        let ctx = ui.ctx().clone();
        if begin {
            self.begin_hotkey_recording();
        } else if cancel {
            self.cancel_hotkey_recording(&ctx);
        } else if reset {
            let previous = self.config.hotkey.clone();
            self.config.hotkey = "Ctrl+Alt+Space".to_string();
            save_config(&self.config);
            #[cfg(windows)]
            {
                self.apply_hotkey(&ctx);
                if self.hotkey_error.is_some() {
                    self.config.hotkey = previous;
                    save_config(&self.config);
                    self.apply_hotkey(&ctx);
                    if let Some(message) = self.hotkey_error.clone() {
                        self.show_toast(format!("{message}；已保留原快捷键"));
                    }
                } else {
                    self.show_toast("已恢复默认快捷键 Ctrl+Alt+Space");
                }
            }
        } else if toggle {
            self.hotkey_recording = false;
            self.config.hotkey_enabled = !enabled;
            save_config(&self.config);
            #[cfg(windows)]
            {
                self.apply_hotkey(&ctx);
                if self.config.hotkey_enabled && self.hotkey_error.is_some() {
                    self.show_toast("快捷键注册失败，请更换组合键");
                } else {
                    self.show_toast(if self.config.hotkey_enabled {
                        "已开启全局快捷键"
                    } else {
                        "已关闭全局快捷键"
                    });
                }
            }
        }
    }

    fn render_appearance_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);

        ui.horizontal(|ui| {
            field_label(ui, "主题色", 72.0);
            for (i, (name, c1, c2)) in theme::ACCENTS.iter().enumerate() {
                let active = self.config.accent_index == i;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(82.0, 32.0), egui::Sense::click());
                let hovered = resp.hovered();
                let p = ui.painter();
                if active {
                    theme::glow_rect(p, rect, 10.0, *c1, 2);
                }
                let stroke = if active {
                    Stroke::new(1.6_f32, *c1)
                } else if hovered {
                    Stroke::new(1.2_f32, with_alpha(*c1, 155))
                } else {
                    Stroke::new(1.0_f32, theme::BORDER)
                };
                theme::round_rect(
                    p,
                    rect,
                    10.0,
                    if active {
                        with_alpha(*c1, 26)
                    } else if hovered {
                        with_alpha(*c1, 13)
                    } else {
                        theme::CARD
                    },
                    stroke,
                );
                let dot_center = Pos2::new(rect.min.x + 18.0, rect.center().y);
                p.circle_filled(dot_center, 6.5, *c1);
                p.circle_filled(
                    dot_center + Vec2::new(-2.0, -2.0),
                    2.1,
                    with_alpha(*c2, 215),
                );
                p.text(
                    Pos2::new(rect.min.x + 31.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    *name,
                    FontId::proportional(11.5),
                    if active { *c1 } else { theme::TEXT_DIM },
                );
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() && !active {
                    self.config.accent_index = i;
                    save_config(&self.config);
                }
            }
        });

        ui.add_space(10.0);
        divider(ui);
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            field_label(ui, "卡片宽度", 72.0);
            let changed = ui
                .scope(|ui| {
                    let visuals = ui.visuals_mut();
                    visuals.widgets.inactive.bg_fill = theme::TRACK;
                    visuals.widgets.inactive.fg_stroke = Stroke::new(1.8_f32, a);
                    visuals.selection.bg_fill = a;
                    ui.spacing_mut().slider_width = 210.0;
                    ui.add(
                        egui::Slider::new(&mut self.config.card_width, 130.0..=240.0)
                            .show_value(false)
                            .step_by(1.0)
                            .trailing_fill(true),
                    )
                })
                .inner
                .changed();
            if changed {
                save_config(&self.config);
            }
            let (value_rect, _) =
                ui.allocate_exact_size(Vec2::new(48.0, 24.0), egui::Sense::hover());
            theme::round_rect(
                ui.painter(),
                value_rect,
                6.0,
                theme::INPUT,
                Stroke::new(1.0_f32, theme::BORDER),
            );
            ui.painter().text(
                value_rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("{:.0} px", self.config.card_width),
                FontId::proportional(10.5),
                theme::TEXT_DIM,
            );
            ui.add_space(6.0);
            if theme::toggle_chip(ui, self.config.show_description, "显示路径 / 描述", a).clicked() {
                self.config.show_description = !self.config.show_description;
                save_config(&self.config);
            }
        });

        ui.add_space(10.0);
        divider(ui);
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(72.0, 32.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |_ui| {},
            );
            if theme::toggle_chip(ui, self.config.always_on_top, "窗口始终置顶", a).clicked() {
                self.config.always_on_top = !self.config.always_on_top;
                save_config(&self.config);
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                        if self.config.always_on_top {
                            egui::WindowLevel::AlwaysOnTop
                        } else {
                            egui::WindowLevel::Normal
                        },
                    ));
            }
            if theme::toggle_chip(ui, self.config.start_maximized, "启动时最大化", a).clicked() {
                self.config.start_maximized = !self.config.start_maximized;
                save_config(&self.config);
            }
            if theme::toggle_chip(
                ui,
                self.config.minimize_on_launch,
                "启动应用后最小化菜单",
                a,
            )
            .on_hover_text("启动应用后自动收起菜单，可从任务栏恢复")
            .clicked()
            {
                self.config.minimize_on_launch = !self.config.minimize_on_launch;
                save_config(&self.config);
            }
        });
    }

    fn render_directory_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        let dirs = self.config.scan_dirs.clone();
        if dirs.is_empty() {
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.0, with_alpha(a, 210));
                ui.label(
                    RichText::new("尚未添加自定义目录，默认会扫描开始菜单与桌面")
                        .font(FontId::proportional(11.8))
                        .color(theme::TEXT_MUTED),
                );
            });
            ui.add_space(10.0);
        } else {
            let mut remove_index = None;
            for (i, dir) in dirs.iter().enumerate() {
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 34.0),
                    egui::Sense::hover(),
                );
                let p = ui.painter();
                theme::round_rect(
                    p,
                    rect,
                    8.0,
                    theme::INPUT,
                    Stroke::new(1.0_f32, theme::BORDER),
                );
                let font = FontId::proportional(11.8);
                let path = fit_text(ui, dir, font.clone(), rect.width() - 86.0);
                p.text(
                    Pos2::new(rect.min.x + 12.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    path,
                    font,
                    theme::TEXT,
                );
                let delete_rect = Rect::from_min_max(
                    Pos2::new(rect.max.x - 60.0, rect.min.y + 5.0),
                    Pos2::new(rect.max.x - 8.0, rect.max.y - 5.0),
                );
                let delete_resp = ui
                    .interact(
                        delete_rect,
                        ui.make_persistent_id(("remove_scan_dir", i)),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let delete_hover = delete_resp.hovered();
                theme::round_rect(
                    p,
                    delete_rect,
                    6.0,
                    if delete_hover {
                        theme::DANGER
                    } else {
                        with_alpha(theme::DANGER, 22)
                    },
                    Stroke::new(
                        1.0_f32,
                        with_alpha(theme::DANGER, if delete_hover { 230 } else { 105 }),
                    ),
                );
                p.text(
                    delete_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "删除",
                    FontId::proportional(11.0),
                    if delete_hover { theme::ON_ACCENT } else { theme::DANGER },
                );
                if delete_resp.clicked() {
                    remove_index = Some(i);
                }
                ui.add_space(6.0);
            }
            if let Some(i) = remove_index {
                self.config.scan_dirs.remove(i);
                save_config(&self.config);
                self.show_toast("已移除扫描目录，按 F5 或重新扫描后生效");
            }
            ui.add_space(2.0);
        }

        ui.horizontal(|ui| {
            field_label(ui, "目录路径", 60.0);
            let input_w = (ui.available_width() - 64.0 - 80.0 - 24.0).max(150.0);
            theme::text_input(
                ui,
                egui::Id::new("settings_new_dir"),
                &mut self.new_dir,
                "输入完整目录路径，例如 D:\\Games",
                input_w,
                a,
            );
            if theme::action_button(ui, "浏览…", 64.0, a, false).clicked() {
                #[cfg(windows)]
                if let Some(p) = crate::win::pick_folder() {
                    self.new_dir = p;
                }
            }
            if theme::action_button(ui, "添加目录", 80.0, a, true).clicked() {
                let p = self.new_dir.trim().to_string();
                if p.is_empty() {
                    self.show_toast("请输入要扫描的目录路径");
                } else if self.config.scan_dirs.contains(&p) {
                    self.show_toast("该目录已在扫描列表中");
                } else {
                    self.config.scan_dirs.push(p);
                    save_config(&self.config);
                    self.new_dir.clear();
                    self.show_toast("已添加扫描目录，正在重新扫描…");
                    self.start_scan();
                }
            }
        });
    }

    fn render_manual_add_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        ui.horizontal(|ui| {
            field_label(ui, "应用名称", 60.0);
            let name_w = (ui.available_width() - 8.0 - 52.0 - 8.0 - 96.0 - 8.0).max(150.0);
            theme::text_input(
                ui,
                egui::Id::new("settings_new_name"),
                &mut self.new_name,
                "例如：我的阅读",
                name_w,
                a,
            );
            field_label(ui, "应用分类", 52.0);
            ui.scope(|ui| {
                ui.spacing_mut().interact_size = Vec2::new(96.0, 32.0);
                egui::ComboBox::from_id_salt("add_category")
                    .width(96.0)
                    .selected_text(self.new_category.label())
                    .show_ui(ui, |ui| {
                        for c in [
                            Category::Game,
                            Category::App,
                            Category::Tool,
                            Category::Media,
                        ] {
                            ui.selectable_value(&mut self.new_category, c, c.label());
                        }
                    });
            });
        });

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            field_label(ui, "应用路径", 60.0);
            let path_w = (ui.available_width() - 64.0 - 88.0 - 24.0).max(150.0);
            theme::text_input(
                ui,
                egui::Id::new("settings_new_path"),
                &mut self.new_path,
                "选择 .exe / .lnk，或输入完整路径",
                path_w,
                a,
            );
            if theme::action_button(ui, "浏览…", 64.0, a, false).clicked() {
                #[cfg(windows)]
                if let Some(p) = crate::win::pick_file() {
                    self.new_path = p.clone();
                    if self.new_name.is_empty() {
                        self.new_name = std::path::Path::new(&p)
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default();
                    }
                }
            }
            if theme::action_button(ui, "添加应用", 88.0, a, true).clicked() {
                let path = self.new_path.trim().to_string();
                let name = if self.new_name.trim().is_empty() {
                    std::path::Path::new(&path)
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default()
                } else {
                    self.new_name.trim().to_string()
                };
                if !path.is_empty()
                    && std::path::Path::new(&path).exists()
                    && !name.is_empty()
                {
                    let mut e = AppEntry::new(name, path, self.new_category, "manual");
                    e.rebuild_id();
                    self.entries.push(e);
                    save_cache(&self.entries);
                    self.new_name.clear();
                    self.new_path.clear();
                    self.show_toast("已添加应用条目");
                } else {
                    self.show_toast("请填写有效的应用名称与路径");
                }
            }
        });
    }

    fn render_exclude_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        let width = ui.available_width();
        let changed = theme::multiline_input(
            ui,
            egui::Id::new("settings_exclude_keywords"),
            &mut self.exclude_text,
            "例如：卸载, 帮助, 更新日志",
            width,
            a,
        )
        .changed();
        if changed {
            self.config.exclude_keywords = self
                .exclude_text
                .split([',', '，', '\n'])
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            save_config(&self.config);
        }
    }

    fn render_data_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        ui.horizontal(|ui| {
            if theme::primary_button(ui, "立即重新扫描", a).clicked() {
                self.start_scan();
                self.tab = Tab::All;
            }
            if theme::action_button(ui, "打开配置文件夹", 138.0, a, false).clicked() {
                #[cfg(windows)]
                {
                    let _ = std::process::Command::new("explorer")
                        .arg(crate::model::data_dir());
                }
            }
            if theme::action_button(ui, "清空使用记录", 120.0, a, false).clicked() {
                for e in &mut self.entries {
                    e.launch_count = 0;
                    e.last_launched = None;
                }
                save_cache(&self.entries);
                self.show_toast("已清空启动次数与最近使用记录");
            }
            let note = "配置与缓存位于 %APPDATA%\\DeskMenu";
            let note_font = FontId::proportional(10.5);
            let note_w = ui
                .painter()
                .layout_no_wrap(note.to_owned(), note_font.clone(), theme::TEXT_MUTED)
                .size()
                .x;
            if ui.available_width() > note_w + 16.0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(note)
                            .font(note_font)
                            .color(theme::TEXT_MUTED),
                    );
                });
            }
        });
    }

    fn render_version_update_row(&mut self, ui: &mut egui::Ui) {
        let a = theme::accent(self.config.accent_index);
        let version = format!("v{}", env!("CARGO_PKG_VERSION"));
        let version_font = FontId::proportional(10.0);
        let (row, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), egui::Sense::hover());
        let p = ui.painter();
        p.text(
            Pos2::new(row.min.x, row.center().y),
            egui::Align2::LEFT_CENTER,
            version,
            version_font,
            theme::TEXT_MUTED,
        );

        let center_y = row.center().y;
        let mut start_download = false;
        let mut show_progress = false;
        let mut start_install: Option<std::path::PathBuf> = None;
        match self.update_state.clone() {
            UpdatePhase::Available { release, .. } => {
                let rect = Rect::from_min_size(
                    Pos2::new(row.max.x - 76.0, center_y - 11.0),
                    Vec2::new(76.0, 22.0),
                );
                let resp = ui
                    .interact(
                        rect,
                        ui.make_persistent_id("sidebar_download_update"),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(format!("在应用内下载新版本 v{}", release.version));
                let hovered = resp.hovered();
                theme::round_rect(
                    p,
                    rect,
                    8.0,
                    if hovered {
                        with_alpha(a, 32)
                    } else {
                        with_alpha(a, 18)
                    },
                    Stroke::new(
                        1.0_f32,
                        with_alpha(a, if hovered { 145 } else { 88 }),
                    ),
                );
                crate::icons::draw(
                    p,
                    Icon::Download,
                    Rect::from_center_size(
                        Pos2::new(rect.min.x + 16.5, rect.center().y - 0.5),
                        Vec2::splat(12.0),
                    ),
                    a,
                    1.55,
                );
                p.text(
                    Pos2::new(rect.min.x + 27.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "新版本",
                    FontId::proportional(11.0),
                    a,
                );
                if resp.clicked() {
                    start_download = true;
                }
            }
            UpdatePhase::Downloading {
                release,
                downloaded,
                ..
            } => {
                let rect = Rect::from_min_size(
                    Pos2::new(row.max.x - 110.0, center_y - 11.0),
                    Vec2::new(110.0, 22.0),
                );
                let resp = ui
                    .interact(
                        rect,
                        ui.make_persistent_id("sidebar_update_progress"),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("打开下载进度");
                let ratio = if release.asset_size > 0 {
                    (downloaded as f32 / release.asset_size as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                theme::round_rect(
                    p,
                    rect,
                    8.0,
                    theme::PANEL_ALT,
                    Stroke::new(1.0_f32, with_alpha(a, 70)),
                );
                if ratio > 0.0 {
                    let fill_w = (rect.width() * ratio).max(16.0).min(rect.width());
                    theme::round_rect(
                        p,
                        Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height())),
                        8.0,
                        with_alpha(a, 30),
                        Stroke::NONE,
                    );
                }
                p.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("下载中 {}%", (ratio * 100.0).round() as u32),
                    FontId::proportional(10.5),
                    a,
                );
                if resp.clicked() {
                    show_progress = true;
                }
            }
            UpdatePhase::Ready { release, path, .. } => {
                let rect = Rect::from_min_size(
                    Pos2::new(row.max.x - 92.0, center_y - 11.0),
                    Vec2::new(92.0, 22.0),
                );
                let resp = ui
                    .interact(
                        rect,
                        ui.make_persistent_id("sidebar_install_update"),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(format!("重启并更新到 v{}", release.version));
                let hovered = resp.hovered();
                theme::round_rect(
                    p,
                    rect,
                    8.0,
                    if hovered { theme::accent_hover(a) } else { a },
                    Stroke::new(1.0_f32, with_alpha(a, 225)),
                );
                crate::icons::draw(
                    p,
                    Icon::Refresh,
                    Rect::from_center_size(
                        Pos2::new(rect.min.x + 18.0, rect.center().y - 0.5),
                        Vec2::splat(12.0),
                    ),
                    theme::ON_ACCENT,
                    1.5,
                );
                p.text(
                    Pos2::new(rect.min.x + 28.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "重启更新",
                    FontId::proportional(11.0),
                    theme::ON_ACCENT,
                );
                if resp.clicked() {
                    start_install = Some(path);
                }
            }
            _ => {}
        }

        if start_download {
            self.start_update_download();
        } else if show_progress {
            self.show_update_dialog = true;
        } else if let Some(path) = start_install {
            let ctx = ui.ctx().clone();
            self.install_ready_update(&ctx, &path);
        }
    }

    fn render_update_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_update_dialog {
            return;
        }
        let state = self.update_state.clone();
        if !matches!(
            state,
            UpdatePhase::Downloading { .. } | UpdatePhase::Ready { .. } | UpdatePhase::Failed(_)
        ) {
            self.show_update_dialog = false;
            return;
        }
        let a = theme::accent(self.config.accent_index);
        let mut close = false;
        let mut install_path: Option<std::path::PathBuf> = None;
        let response = egui::Modal::new(egui::Id::new("desk_menu_update_dialog"))
            .backdrop_color(with_alpha(Color32::from_rgb(35, 28, 24), 105))
            .frame(
                egui::Frame::default()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0_f32, with_alpha(a, 115)))
                    .corner_radius(16.0)
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                let header = |ui: &mut egui::Ui, title: &str, subtitle: &str| {
                    let mut header_close = false;
                    ui.horizontal(|ui| {
                        let (tile, _) =
                            ui.allocate_exact_size(Vec2::splat(42.0), egui::Sense::hover());
                        theme::round_rect(
                            ui.painter(),
                            tile,
                            12.0,
                            with_alpha(a, 22),
                            Stroke::NONE,
                        );
                        crate::icons::draw(
                            ui.painter(),
                            Icon::Download,
                            Rect::from_center_size(
                                Pos2::new(tile.center().x, tile.center().y - 0.5),
                                Vec2::splat(20.0),
                            ),
                            a,
                            1.8,
                        );
                        ui.add_space(8.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(title)
                                    .font(FontId::proportional(16.5))
                                    .strong()
                                    .color(theme::TEXT),
                            );
                            ui.label(
                                RichText::new(subtitle)
                                    .font(FontId::proportional(11.3))
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if theme::icon_button(ui, Icon::Close, "关闭", false, a, false)
                                    .clicked()
                                {
                                    header_close = true;
                                }
                            },
                        );
                    });
                    header_close
                };

                match &state {
                    UpdatePhase::Downloading {
                        release,
                        route,
                        downloaded,
                    } => {
                        if header(
                            ui,
                            &format!("正在下载 v{}", release.version),
                            &format!(
                                "Desk Menu 安装程序 · {:.1} MB",
                                release.asset_size as f64 / 1_048_576.0
                            ),
                        ) {
                            close = true;
                        }
                        ui.add_space(20.0);
                        let ratio = if release.asset_size > 0 {
                            (*downloaded as f32 / release.asset_size as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let (bar, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 12.0),
                            egui::Sense::hover(),
                        );
                        theme::round_rect(
                            ui.painter(),
                            bar,
                            6.0,
                            with_alpha(a, 24),
                            Stroke::NONE,
                        );
                        if ratio > 0.0 {
                            let fill_w = (bar.width() * ratio).max(8.0).min(bar.width());
                            theme::round_rect(
                                ui.painter(),
                                Rect::from_min_size(bar.min, Vec2::new(fill_w, bar.height())),
                                6.0,
                                a,
                                Stroke::NONE,
                            );
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:.0}%", ratio * 100.0))
                                    .font(FontId::proportional(24.0))
                                    .strong()
                                    .color(a),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{:.1} / {:.1} MB",
                                            *downloaded as f64 / 1_048_576.0,
                                            release.asset_size as f64 / 1_048_576.0
                                        ))
                                        .font(FontId::proportional(11.0))
                                        .color(theme::TEXT_MUTED),
                                    );
                                },
                            );
                        });
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(format!("下载线路：{route}"))
                                .font(FontId::proportional(11.2))
                                .color(theme::TEXT_DIM),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("下载将在后台继续；完成并通过 SHA-256 校验后可重启更新。")
                                .font(FontId::proportional(11.0))
                                .color(theme::TEXT_MUTED),
                        );
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::action_button(ui, "隐藏", 72.0, a, false).clicked() {
                                        close = true;
                                    }
                                },
                            );
                        });
                    }
                    UpdatePhase::Ready {
                        release,
                        path,
                        route,
                    } => {
                        if header(
                            ui,
                            &format!("v{} 下载完成", release.version),
                            "安装程序已通过 SHA-256 完整性校验",
                        ) {
                            close = true;
                        }
                        ui.add_space(20.0);
                        let (bar, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 12.0),
                            egui::Sense::hover(),
                        );
                        theme::round_rect(ui.painter(), bar, 6.0, a, Stroke::NONE);
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("100%")
                                    .font(FontId::proportional(24.0))
                                    .strong()
                                    .color(a),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new("校验通过")
                                            .font(FontId::proportional(11.0))
                                            .strong()
                                            .color(a),
                                    );
                                },
                            );
                        });
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(format!("下载线路：{route}"))
                                .font(FontId::proportional(11.2))
                                .color(theme::TEXT_DIM),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("点击“重启更新”后，应用会关闭并静默完成安装，随后自动重新打开。")
                                .font(FontId::proportional(11.0))
                                .color(theme::TEXT_MUTED),
                        );
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                                    if theme::action_button(ui, "重启更新", 104.0, a, true)
                                        .clicked()
                                    {
                                        install_path = Some(path.clone());
                                    }
                                    if theme::action_button(ui, "稍后", 64.0, a, false).clicked() {
                                        close = true;
                                    }
                                },
                            );
                        });
                    }
                    UpdatePhase::Failed(message) => {
                        if header(ui, "更新未完成", "下载或启动安装程序时遇到问题") {
                            close = true;
                        }
                        ui.add_space(18.0);
                        ui.label(
                            RichText::new(message)
                                .font(FontId::proportional(12.0))
                                .color(theme::DANGER),
                        );
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::action_button(ui, "关闭", 72.0, a, false).clicked() {
                                        close = true;
                                    }
                                },
                            );
                        });
                    }
                    _ => {}
                }
            });
        if response.backdrop_response.clicked()
            || ctx.input(|input| input.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        if let Some(path) = install_path {
            self.install_ready_update(ctx, &path);
        } else if close {
            self.show_update_dialog = false;
            if matches!(self.update_state, UpdatePhase::Ready { .. }) {
                self.update_dismissed = true;
            }
        }
    }

    fn render_changelog(&mut self, ctx: &egui::Context) {
        if !self.show_changelog {
            return;
        }
        let a = theme::accent(self.config.accent_index);
        let notes = self.changelog_notes.clone();
        let mut close = false;
        let mut retry = false;
        let response = egui::Modal::new(egui::Id::new("desk_menu_changelog"))
            .backdrop_color(with_alpha(Color32::from_rgb(35, 28, 24), 105))
            .frame(
                egui::Frame::default()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0_f32, with_alpha(a, 115)))
                    .corner_radius(16.0)
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(ctx, |ui| {
                ui.set_width(520.0);
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.horizontal(|ui| {
                    let (tile, _) =
                        ui.allocate_exact_size(Vec2::splat(42.0), egui::Sense::hover());
                    theme::round_rect(
                        ui.painter(),
                        tile,
                        12.0,
                        with_alpha(a, 22),
                        Stroke::NONE,
                    );
                    crate::icons::draw(
                        ui.painter(),
                        Icon::StarFilled,
                        Rect::from_center_size(
                            Pos2::new(tile.center().x, tile.center().y - 0.5),
                            Vec2::splat(20.0),
                        ),
                        a,
                        1.2,
                    );
                    ui.add_space(8.0);
                    let title = match notes.as_ref() {
                        Some(notes) if !notes.name.trim().is_empty() => {
                            notes.name.trim().to_string()
                        }
                        Some(notes) => format!("Desk Menu {} 更新日志", notes.tag),
                        None => format!(
                            "Desk Menu v{} 更新日志",
                            update::current_version_text()
                        ),
                    };
                    let title_galley = ui.painter().layout_no_wrap(
                        title,
                        FontId::proportional(17.0),
                        theme::TEXT,
                    );
                    let title_size = title_galley.size();
                    let (title_rect, _) = ui.allocate_exact_size(
                        Vec2::new(title_size.x, tile.height()),
                        egui::Sense::hover(),
                    );
                    ui.painter().galley(
                        Pos2::new(
                            title_rect.min.x,
                            title_rect.center().y - title_size.y * 0.5 + 0.8,
                        ),
                        title_galley,
                        theme::TEXT,
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, Icon::Close, "关闭", false, a, false).clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(14.0);
                let line = ui.cursor().min;
                ui.painter().line_segment(
                    [line, Pos2::new(line.x + ui.available_width(), line.y)],
                    Stroke::new(1.0_f32, with_alpha(theme::BORDER, 210)),
                );
                ui.add_space(14.0);

                if self.changelog_loading {
                    ui.vertical_centered(|ui| {
                        ui.add_space(36.0);
                        ui.add(egui::Spinner::new().size(24.0).color(a));
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("正在读取更新日志…")
                                .font(FontId::proportional(12.0))
                                .color(theme::TEXT_MUTED),
                        );
                        ui.add_space(36.0);
                    });
                } else if let Some(message) = &self.changelog_error {
                    ui.label(
                        RichText::new("暂时无法读取更新日志")
                            .font(FontId::proportional(14.0))
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(message)
                                .font(FontId::proportional(11.5))
                                .color(theme::TEXT_MUTED),
                        )
                        .wrap(),
                    );
                    ui.add_space(22.0);
                } else if let Some(notes) = &notes {
                    egui::ScrollArea::vertical()
                        .id_salt("desk_menu_changelog_scroll")
                        .max_height(350.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            render_release_notes_body(ui, &notes.body, a);
                        });
                }

                ui.add_space(16.0);
                let line = ui.cursor().min;
                ui.painter().line_segment(
                    [line, Pos2::new(line.x + ui.available_width(), line.y)],
                    Stroke::new(1.0_f32, with_alpha(theme::BORDER, 210)),
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if let Some(notes) = &notes {
                        ui.hyperlink_to(
                            RichText::new("查看此版本")
                                .font(FontId::proportional(11.5))
                                .color(a),
                            &notes.html_url,
                        );
                    } else if self.changelog_error.is_some() {
                        let tag = format!("v{}", update::current_version_text());
                        ui.hyperlink_to(
                            RichText::new("查看此版本")
                                .font(FontId::proportional(11.5))
                                .color(a),
                            update::release_page_url(&tag),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                        if self.changelog_error.is_some() {
                            if theme::action_button(ui, "重试", 80.0, a, true).clicked() {
                                retry = true;
                            }
                            if theme::action_button(ui, "关闭", 72.0, a, false).clicked() {
                                close = true;
                            }
                        } else if theme::action_button(ui, "知道了", 92.0, a, true).clicked() {
                            close = true;
                        }
                    });
                });
            });

        if response.backdrop_response.clicked()
            || ctx.input(|input| input.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        if retry {
            self.open_changelog();
        } else if close {
            self.show_changelog = false;
        }
    }

    fn submit_add_dialog(&mut self) {
        self.add_dialog_error.clear();
        let path = self.new_path.trim().to_string();
        if path.is_empty() {
            self.add_dialog_error = "请选择或填写程序路径".to_string();
            return;
        }
        let file = std::path::Path::new(&path);
        if !file.is_file() {
            self.add_dialog_error = "找不到这个程序文件，请检查路径".to_string();
            return;
        }
        let name = if self.new_name.trim().is_empty() {
            file.file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default()
        } else {
            self.new_name.trim().to_string()
        };
        if name.is_empty() {
            self.add_dialog_error = "请填写应用名称".to_string();
            return;
        }
        if self
            .entries
            .iter()
            .any(|entry| entry.target.eq_ignore_ascii_case(&path))
        {
            self.add_dialog_error = "这个程序已经在应用列表中".to_string();
            return;
        }
        let mut entry = AppEntry::new(name.clone(), path, self.new_category, "manual");
        entry.rebuild_id();
        self.entries.push(entry);
        save_cache(&self.entries);
        self.new_name.clear();
        self.new_path.clear();
        self.show_add_dialog = false;
        self.query.clear();
        self.tab = Tab::All;
        self.focus_search = false;
        self.show_toast(format!("已添加应用：{name}"));
    }

    fn render_add_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_add_dialog {
            return;
        }
        let a = theme::accent(self.config.accent_index);
        let mut close = false;
        let mut submit = false;
        let mut browse = false;
        let response = egui::Modal::new(egui::Id::new("desk_menu_add_dialog"))
            .backdrop_color(with_alpha(Color32::from_rgb(35, 28, 24), 105))
            .frame(
                egui::Frame::default()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0_f32, with_alpha(a, 115)))
                    .corner_radius(16.0)
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ctx, |ui| {
                ui.set_width(440.0);
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.horizontal(|ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover());
                    theme::round_rect(
                        ui.painter(),
                        icon_rect,
                        10.0,
                        with_alpha(a, 22),
                        Stroke::NONE,
                    );
                    crate::icons::draw(
                        ui.painter(),
                        Icon::Plus,
                        Rect::from_center_size(
                            Pos2::new(icon_rect.center().x, icon_rect.center().y - 0.5),
                            Vec2::splat(16.0),
                        ),
                        a,
                        1.8,
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("添加应用")
                                .font(FontId::proportional(18.0))
                                .strong()
                                .color(theme::TEXT),
                        );
                        ui.label(
                            RichText::new("选择本机程序并添加到 Desk Menu")
                                .font(FontId::proportional(11.5))
                                .color(theme::TEXT_MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, Icon::Close, "关闭", false, a, false).clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(16.0);

                let caption = |text: &str| {
                    RichText::new(text)
                        .font(FontId::proportional(11.5))
                        .color(theme::TEXT_DIM)
                };
                ui.label(caption("应用名称"));
                ui.add_space(5.0);
                if theme::text_input(
                    ui,
                    egui::Id::new("dialog_new_name"),
                    &mut self.new_name,
                    "例如：我的阅读",
                    440.0,
                    a,
                )
                .changed()
                {
                    self.add_dialog_error.clear();
                }
                ui.add_space(12.0);
                ui.label(caption("应用分类"));
                ui.add_space(5.0);
                ui.scope(|ui| {
                    ui.spacing_mut().interact_size = Vec2::new(440.0, 32.0);
                    egui::ComboBox::from_id_salt("dialog_add_category")
                        .width(440.0)
                        .selected_text(self.new_category.label())
                        .show_ui(ui, |ui| {
                            for category in [
                                Category::Game,
                                Category::App,
                                Category::Tool,
                                Category::Media,
                            ] {
                                ui.selectable_value(&mut self.new_category, category, category.label());
                            }
                        });
                });
                ui.add_space(12.0);
                ui.label(caption("程序路径"));
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                    if theme::text_input(
                        ui,
                        egui::Id::new("dialog_new_path"),
                        &mut self.new_path,
                        "选择 .exe / .lnk，或输入完整路径",
                        372.0,
                        a,
                    )
                    .changed()
                    {
                        self.add_dialog_error.clear();
                    }
                    if theme::action_button(ui, "浏览…", 60.0, a, false).clicked() {
                        browse = true;
                    }
                });
                if !self.add_dialog_error.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&self.add_dialog_error)
                            .font(FontId::proportional(11.5))
                            .color(theme::DANGER),
                    );
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                        if theme::action_button(ui, "添加应用", 96.0, a, true).clicked() {
                            submit = true;
                        }
                        if theme::action_button(ui, "取消", 72.0, a, false).clicked() {
                            close = true;
                        }
                    });
                });
            });

        if response.backdrop_response.clicked()
            || ctx.input(|input| input.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        if browse {
            #[cfg(windows)]
            if let Some(path) = crate::win::pick_file() {
                self.new_path = path.clone();
                if self.new_name.trim().is_empty() {
                    self.new_name = std::path::Path::new(&path)
                        .file_stem()
                        .map(|stem| stem.to_string_lossy().to_string())
                        .unwrap_or_default();
                }
                self.add_dialog_error.clear();
            }
        }
        if submit {
            self.submit_add_dialog();
        } else if close {
            self.show_add_dialog = false;
            self.add_dialog_error.clear();
        }
    }

    fn update_status(&self, a: Color32) -> (String, Color32) {
        let current = update::current_version_text();
        match &self.update_state {
            UpdatePhase::Idle => (
                format!("当前版本 v{current} · 可手动检查 GitHub 新版本"),
                theme::TEXT_MUTED,
            ),
            UpdatePhase::Checking => ("正在检查新版本…".to_string(), a),
            UpdatePhase::UpToDate => (format!("已是最新版本 v{current}"), a),
            UpdatePhase::Available { release, .. } => (
                format!(
                    "发现新版本 v{} · 点击左下角版本旁的下载按钮获取",
                    release.version
                ),
                a,
            ),
            UpdatePhase::Downloading {
                release,
                route,
                downloaded,
            } => {
                let percent = if release.asset_size > 0 {
                    downloaded.saturating_mul(100) / release.asset_size
                } else {
                    0
                };
                (
                    format!(
                        "正在下载 v{} · {}% · 线路：{route}",
                        release.version, percent
                    ),
                    a,
                )
            }
            UpdatePhase::Ready { release, route, .. } => (
                format!(
                    "v{} 已下载并通过 SHA-256 校验 · 线路：{route}",
                    release.version
                ),
                a,
            ),
            UpdatePhase::Failed(message) => (format!("更新检查失败：{message}"), theme::DANGER),
        }
    }

    fn render_update_settings(&mut self, ui: &mut egui::Ui, a: Color32) {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        let (status, tone) = self.update_status(a);
        let ready_path = match &self.update_state {
            UpdatePhase::Ready { path, .. } => Some(path.clone()),
            _ => None,
        };
        let busy = self.update_busy;
        let available = matches!(self.update_state, UpdatePhase::Available { .. });
        let mut install = false;
        let mut download = false;
        let mut recheck = false;
        let mut view_changelog = false;

        ui.horizontal(|ui| {
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
            ui.painter().circle_filled(dot.center(), 4.0, tone);
            let button_w = if ready_path.is_some() || available {
                118.0
            } else if busy {
                0.0
            } else {
                96.0
            };
            let max_w = (ui.available_width() - button_w - 20.0).max(100.0);
            let font = FontId::proportional(12.2);
            let shown = fit_text(ui, &status, font.clone(), max_w);
            ui.label(RichText::new(shown).font(font).color(theme::TEXT_DIM));
            if ready_path.is_some() {
                if ui
                    .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        theme::action_button(ui, "重启并更新", 118.0, a, true)
                    })
                    .inner
                    .clicked()
                {
                    install = true;
                }
            } else if available {
                if ui
                    .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        theme::action_button(ui, "下载新版本", 118.0, a, true)
                    })
                    .inner
                    .clicked()
                {
                    download = true;
                }
            } else if !busy
                && ui
                    .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        theme::action_button(ui, "检查更新", 96.0, a, false)
                    })
                    .inner
                    .clicked()
            {
                recheck = true;
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::toggle_chip(
                ui,
                self.config.auto_check_updates,
                "启动时自动检查更新",
                a,
            )
            .clicked()
            {
                self.config.auto_check_updates = !self.config.auto_check_updates;
                save_config(&self.config);
            }
            ui.label(
                RichText::new("gh-proxy → ghproxy.net → GitHub 直连 → ghfast")
                    .font(FontId::proportional(10.5))
                    .color(theme::TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::action_button(ui, "查看更新日志", 112.0, a, false).clicked() {
                    view_changelog = true;
                }
            });
        });

        if install {
            if let Some(path) = ready_path.as_deref() {
                self.install_ready_update(ui.ctx(), path);
            }
        } else if download {
            self.start_update_download();
        } else if recheck {
            self.start_update_check();
        }
        if view_changelog {
            self.open_changelog();
        }
    }

    fn render_update_banner(&mut self, ctx: &egui::Context) {
        let UpdatePhase::Ready {
            release,
            path,
            route,
        } = self.update_state.clone()
        else {
            return;
        };
        if self.update_dismissed || self.show_update_dialog {
            return;
        }
        let a = theme::accent(self.config.accent_index);
        let mut install = false;
        let mut dismiss = false;
        egui::Area::new(egui::Id::new("desk_menu_update_banner"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-20.0, -44.0))
            .show(ctx, |ui| {
                egui::Frame::default()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0_f32, with_alpha(a, 145)))
                    .corner_radius(14.0)
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(360.0);
                        ui.horizontal(|ui| {
                            let (icon_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(38.0), egui::Sense::hover());
                            theme::round_rect(
                                ui.painter(),
                                icon_rect,
                                10.0,
                                with_alpha(a, 22),
                                Stroke::NONE,
                            );
                            crate::icons::draw(
                                ui.painter(),
                                Icon::Download,
                                icon_rect.shrink(10.0),
                                a,
                                1.8,
                            );
                            ui.add_space(2.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!("v{} 已准备好更新", release.version))
                                        .font(FontId::proportional(15.0))
                                        .strong()
                                        .color(theme::TEXT),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "下载完成并通过 SHA-256 校验 · {route}"
                                    ))
                                    .font(FontId::proportional(10.8))
                                    .color(theme::TEXT_MUTED),
                                );
                            });
                        });
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if theme::action_button(ui, "重启更新", 96.0, a, true).clicked() {
                                install = true;
                            }
                            if theme::action_button(ui, "稍后", 64.0, a, false).clicked() {
                                dismiss = true;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "当前 v{}",
                                            update::current_version_text()
                                        ))
                                        .font(FontId::proportional(10.2))
                                        .color(theme::TEXT_MUTED),
                                    );
                                },
                            );
                        });
                    });
            });
        if install {
            self.install_ready_update(ctx, &path);
        } else if dismiss {
            self.update_dismissed = true;
        }
    }
}

fn clean_markdown_inline(text: &str) -> String {
    let mut output = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '[' {
            let mut label = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == ']' {
                    closed = true;
                    break;
                }
                label.push(next);
            }
            if closed && chars.peek() == Some(&'(') {
                chars.next();
                for next in chars.by_ref() {
                    if next == ')' {
                        break;
                    }
                }
                output.push_str(&label);
            } else {
                output.push('[');
                output.push_str(&label);
                if closed {
                    output.push(']');
                }
            }
        } else if ch != '*' && ch != '`' && ch != '_' {
            output.push(ch);
        }
    }
    output
}

fn is_version_heading(text: &str) -> bool {
    let text = text.trim();
    let text = text.strip_prefix("Desk Menu").unwrap_or(text).trim_start();
    text.trim_start_matches(['v', 'V'])
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_digit())
}

fn render_release_notes_body(ui: &mut egui::Ui, body: &str, a: Color32) {
    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() {
            ui.add_space(6.0);
            continue;
        }
        if line == "---" || line == "***" {
            ui.add_space(5.0);
            let line_pos = ui.cursor().min;
            ui.painter().line_segment(
                [line_pos, Pos2::new(line_pos.x + ui.available_width(), line_pos.y)],
                Stroke::new(1.0_f32, with_alpha(theme::BORDER, 190)),
            );
            ui.add_space(5.0);
            continue;
        }
        if let Some(text) = line.strip_prefix("### ") {
            ui.add_space(8.0);
            ui.label(
                RichText::new(clean_markdown_inline(text.trim()))
                    .font(FontId::proportional(14.0))
                    .strong()
                    .color(theme::TEXT),
            );
            ui.add_space(3.0);
            continue;
        }
        if let Some(text) = line.strip_prefix("## ").or_else(|| line.strip_prefix("# ")) {
            if is_version_heading(text) {
                continue;
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(clean_markdown_inline(text.trim()))
                    .font(FontId::proportional(15.0))
                    .strong()
                    .color(a),
            );
            ui.add_space(2.0);
            continue;
        }
        if let Some(text) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 0.0);
                ui.label(RichText::new("•").font(FontId::proportional(13.0)).color(a));
                ui.add(
                    egui::Label::new(
                        RichText::new(clean_markdown_inline(text))
                            .font(FontId::proportional(12.8))
                            .color(theme::TEXT_DIM),
                    )
                    .wrap(),
                );
            });
            ui.add_space(2.0);
            continue;
        }
        ui.add(
            egui::Label::new(
                RichText::new(clean_markdown_inline(line))
                    .font(FontId::proportional(12.8))
                    .color(theme::TEXT_DIM),
            )
            .wrap(),
        );
    }
}

fn render_f5_hint_row(ui: &mut egui::Ui) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 16.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            let font = FontId::proportional(10.0);
            ui.label(
                RichText::new("F5 刷新  ·")
                    .font(font.clone())
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(4.0);
            let (icon_rect, _) =
                ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
            crate::icons::draw(
                ui.painter(),
                Icon::StarFilled,
                icon_rect.shrink(0.5),
                theme::TEXT_MUTED,
                1.0,
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new("收藏")
                    .font(font)
                    .color(theme::TEXT_MUTED),
            );
        },
    );
}

fn section(
    ui: &mut egui::Ui,
    title: &str,
    hint: &str,
    a: Color32,
    add: impl FnOnce(&mut egui::Ui),
) {
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 14.0), egui::Sense::hover());
        theme::gradient_h(
            ui.painter(),
            bar,
            a,
            theme::mix(a, Color32::WHITE, 0.28),
            1.5,
        );
        ui.label(
            RichText::new(title)
                .font(FontId::proportional(13.5))
                .strong()
                .color(theme::TEXT),
        );
        if !hint.is_empty() {
            ui.label(
                RichText::new(hint)
                    .font(FontId::proportional(10.8))
                    .color(theme::TEXT_MUTED),
            );
        }
    });
    ui.add_space(7.0);
    egui::Frame::default()
        .fill(theme::PANEL_ALT)
        .stroke(Stroke::new(1.0_f32, with_alpha(theme::BORDER, 225)))
        .corner_radius(14.0)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width((width - 28.0).max(0.0));
            add(ui);
        });
}

fn field_label(ui: &mut egui::Ui, text: &str, width: f32) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 32.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.label(
                RichText::new(text)
                    .font(FontId::proportional(12.5))
                    .color(theme::TEXT_DIM),
            );
        },
    );
}

fn divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, with_alpha(theme::BORDER, 190));
}

#[derive(Clone, Copy)]
enum CardMenuAction {
    Launch,
    OpenDirectory,
}

fn card_context_menu(
    ui: &mut egui::Ui,
    accent: Color32,
    action: &mut Option<CardMenuAction>,
) {
    ui.set_min_width(184.0);
    ui.spacing_mut().item_spacing = egui::vec2(0.0, 3.0);
    if theme::menu_item(ui, Icon::Play, "启动", accent).clicked() {
        *action = Some(CardMenuAction::Launch);
        ui.close();
    }
    if theme::menu_item(ui, Icon::Folder, "打开目录", accent).clicked() {
        *action = Some(CardMenuAction::OpenDirectory);
        ui.close();
    }
}

fn category_icon(c: Category) -> Icon {
    match c {
        Category::Game => Icon::Gamepad,
        Category::App => Icon::App,
        Category::Tool => Icon::Tool,
        Category::Media => Icon::Media,
    }
}

/// 按字体实际测量结果截断文字，避免估算宽度造成的过早截断或越界。
fn fit_text(ui: &egui::Ui, text: &str, font: FontId, max_width: f32) -> String {
    if text.is_empty() {
        return String::new();
    }
    let measure = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    };
    if measure(text) <= max_width {
        return text.to_owned();
    }
    if measure("…") > max_width {
        return String::new();
    }
    let mut lo = 0usize;
    let mut hi = text.chars().count();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let prefix: String = text.chars().take(mid).collect();
        if measure(&format!("{prefix}…")) <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let prefix: String = text.chars().take(lo).collect();
    format!("{prefix}…")
}

/// 以设置的卡片宽度为基准，把行内余量温和地分给卡片本身（最多加宽 36px），
/// 保持固定列间距并让整行铺满可用宽度；达到加宽上限后再居中整行。
fn grid_metrics(available: f32, cols: usize, base_w: f32) -> (f32, f32) {
    let cols_f = cols.max(1) as f32;
    let fitted = (available - (cols_f - 1.0) * CARD_GAP_MIN) / cols_f;
    let width = fitted.min(base_w + CARD_STRETCH_MAX).max(1.0);
    let used = cols_f * width + (cols_f - 1.0) * CARD_GAP_MIN;
    let inset = ((available - used).max(0.0) * 0.5).floor();
    (width, inset)
}

impl eframe::App for MenuApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[cfg(windows)]
        if !self.borderless_ready {
            self.borderless_ready = true;
            if let Ok(handle) = frame.window_handle() {
                if let raw_window_handle::RawWindowHandle::Win32(win) = handle.as_raw() {
                    let hwnd = windows::Win32::Foundation::HWND(
                        win.hwnd.get() as *mut std::ffi::c_void,
                    );
                    crate::win::configure_borderless(hwnd);
                    if let Some(tray) = &self.tray {
                        tray.attach_window(win.hwnd.get() as isize);
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            self.borderless_ready = true;
        }
        // 后台扫描/图标加载期间保持重绘，确保窗口位于后台时也能及时处理结果
        if let Some(until) = self.icon_load_until {
            if Instant::now() > until {
                self.icon_load_until = None;
            }
        }
        if self.scanning
            || self.icon_load_until.is_some()
            || self.toast.is_some()
            || self.update_busy
            || self.changelog_loading
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }
        if self.pending_minimize {
            self.pending_minimize = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        theme::apply_theme(ctx, self.config.accent_index);
        self.poll_background(ctx);
        self.poll_updates(ctx);
        self.handle_close_request(ctx);
        let recording_this_frame = self.hotkey_recording;
        self.handle_hotkey_recording(ctx);
        if !recording_this_frame {
            self.handle_shortcuts(ctx);
        }
        self.render_header(ctx);
        self.render_sidebar(ctx);
        self.render_main(ctx);
        self.render_footer(ctx);
        self.render_update_banner(ctx);
        self.render_update_dialog(ctx);
        self.render_add_dialog(ctx);
        self.render_changelog(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn columns_for(available: f32, card_w: f32) -> usize {
        ((available + CARD_GAP_MIN) / (card_w + CARD_GAP_MIN))
            .floor()
            .max(1.0) as usize
    }

    #[test]
    fn grid_never_exceeds_width_at_common_window_sizes() {
        for available in [716.0, 856.0, 896.0, 1116.0, 1356.0, 3196.0] {
            let card_w = 168.0;
            let cols = columns_for(available, card_w);
            let (width, inset) = grid_metrics(available, cols, card_w);
            let used = cols as f32 * width + (cols as f32 - 1.0) * CARD_GAP_MIN + 2.0 * inset;
            assert!(used <= available + 0.01, "overflow at {available}px");
            assert!(width >= card_w - 0.01);
            assert!(width <= card_w + CARD_STRETCH_MAX + 0.01);
            if inset > 0.0 {
                assert!((width - (card_w + CARD_STRETCH_MAX)).abs() < 0.01);
            }
        }
    }

    #[test]
    fn minimum_width_keeps_four_cards_in_one_row() {
        assert_eq!(columns_for(960.0 - SIDEBAR_W - CONTENT_PAD_X * 2.0, 168.0), 4);
        let (width, inset) = grid_metrics(716.0, 4, 168.0);
        assert!((width - 168.5).abs() < 0.01);
        assert_eq!(inset, 0.0);
    }
}
