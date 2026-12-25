use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Arc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, IsIconic, IsWindowVisible, PostQuitMessage, SetForegroundWindow,
    ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW,
};

/// 系统托盘图标与菜单。必须在拥有窗口消息循环的线程上创建。
pub struct TrayState {
    _icon: TrayIcon,
    main_window: Arc<AtomicIsize>,
}

fn show_main_window(window: &AtomicIsize) {
    let raw = window.load(Ordering::Relaxed);
    if raw == 0 {
        return;
    }
    let hwnd = HWND(raw as *mut c_void);
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

/// 全局快捷键：前台显示时隐藏，否则恢复到前台。
pub fn toggle_main_window(window: &AtomicIsize) {
    let raw = window.load(Ordering::Relaxed);
    if raw == 0 {
        return;
    }
    let hwnd = HWND(raw as *mut c_void);
    unsafe {
        if IsWindowVisible(hwnd).as_bool()
            && !IsIconic(hwnd).as_bool()
            && GetForegroundWindow() == hwnd
        {
            let _ = ShowWindow(hwnd, SW_HIDE);
        } else {
            show_main_window(window);
        }
    }
}

impl TrayState {
    pub fn new(ctx: &egui::Context) -> Result<Self, String> {
        let open = MenuItem::with_id("desk-menu-tray-open", "打开 Desk Menu", true, None);
        let separator = PredefinedMenuItem::separator();
        let quit = MenuItem::with_id("desk-menu-tray-exit", "退出", true, None);
        let menu = Menu::new();
        menu.append_items(&[&open, &separator, &quit])
            .map_err(|err| format!("无法创建托盘菜单：{err}"))?;

        let icon_data = crate::icons::app_icon_data();
        let icon = tray_icon::Icon::from_rgba(icon_data.rgba, icon_data.width, icon_data.height)
            .map_err(|err| format!("无法创建托盘图标：{err}"))?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Desk Menu · 桌面启动中心")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|err| format!("无法创建系统托盘：{err}"))?;

        let main_window = Arc::new(AtomicIsize::new(0));
        let icon_window = main_window.clone();
        let icon_ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            let show = matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            );
            if show {
                show_main_window(&icon_window);
                icon_ctx.request_repaint();
            }
        }));

        let open_id = open.id().clone();
        let quit_id = quit.id().clone();
        let menu_window = main_window.clone();
        let menu_ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if event.id() == &open_id {
                show_main_window(&menu_window);
                menu_ctx.request_repaint();
            } else if event.id() == &quit_id {
                unsafe { PostQuitMessage(0) };
            }
        })));

        Ok(Self {
            _icon: tray,
            main_window,
        })
    }

    pub fn attach_window(&self, hwnd: isize) {
        self.main_window.store(hwnd, Ordering::Relaxed);
    }

    pub fn window_slot(&self) -> Arc<AtomicIsize> {
        self.main_window.clone()
    }
}
