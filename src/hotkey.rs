use eframe::egui;
use std::sync::atomic::AtomicIsize;
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PostThreadMessageW, MSG, WM_HOTKEY, WM_QUIT,
};

const HOTKEY_ID: i32 = 0x444D;

#[derive(Debug, Clone)]
pub struct HotkeySpec {
    pub modifiers: HOT_KEY_MODIFIERS,
    pub virtual_key: u32,
    pub canonical: String,
}

/// 解析配置中的组合键，例如 `Ctrl+Alt+Space`。全局快捷键至少需要一个修饰键。
pub fn parse(text: &str) -> Result<HotkeySpec, String> {
    let parts: Vec<&str> = text
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 2 {
        return Err("快捷键格式应为 Ctrl+Alt+Space".to_string());
    }
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut win = false;
    for token in &parts[..parts.len() - 1] {
        match token.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" => alt = true,
            "shift" => shift = true,
            "win" | "windows" | "super" => win = true,
            other => return Err(format!("无法识别的修饰键：{other}")),
        }
    }
    if !(ctrl || alt || shift || win) {
        return Err("全局快捷键至少需要 Ctrl、Alt、Shift 或 Win 中的一个".to_string());
    }
    let (virtual_key, key_label) =
        key_info(parts[parts.len() - 1]).ok_or_else(|| "不支持这个快捷键按键".to_string())?;
    let mut labels = Vec::new();
    let mut modifiers = 0u32;
    if ctrl {
        labels.push("Ctrl");
        modifiers |= MOD_CONTROL.0;
    }
    if alt {
        labels.push("Alt");
        modifiers |= MOD_ALT.0;
    }
    if shift {
        labels.push("Shift");
        modifiers |= MOD_SHIFT.0;
    }
    if win {
        labels.push("Win");
        modifiers |= MOD_WIN.0;
    }
    labels.push(&key_label);
    Ok(HotkeySpec {
        modifiers: HOT_KEY_MODIFIERS(modifiers),
        virtual_key,
        canonical: labels.join("+"),
    })
}

fn key_info(token: &str) -> Option<(u32, String)> {
    let upper = token.trim().to_ascii_uppercase();
    let named = match upper.as_str() {
        "SPACE" => Some((0x20, "Space")),
        "TAB" => Some((0x09, "Tab")),
        "ENTER" => Some((0x0D, "Enter")),
        "BACKSPACE" => Some((0x08, "Backspace")),
        "INSERT" => Some((0x2D, "Insert")),
        "DELETE" => Some((0x2E, "Delete")),
        "HOME" => Some((0x24, "Home")),
        "END" => Some((0x23, "End")),
        "PAGEUP" => Some((0x21, "PageUp")),
        "PAGEDOWN" => Some((0x22, "PageDown")),
        "LEFT" => Some((0x25, "Left")),
        "UP" => Some((0x26, "Up")),
        "RIGHT" => Some((0x27, "Right")),
        "DOWN" => Some((0x28, "Down")),
        _ => None,
    };
    if let Some((code, label)) = named {
        return Some((code, label.to_string()));
    }
    if let Some(number) = upper.strip_prefix('F') {
        if let Ok(index) = number.parse::<u32>() {
            if (1..=12).contains(&index) {
                return Some((0x70 + index - 1, format!("F{index}")));
            }
        }
    }
    if upper.len() == 1 {
        let byte = upper.as_bytes()[0];
        if byte.is_ascii_uppercase() || byte.is_ascii_digit() {
            return Some((byte as u32, upper));
        }
    }
    None
}

pub fn key_token(key: egui::Key) -> Option<&'static str> {
    use egui::Key;
    Some(match key {
        Key::A => "A",
        Key::B => "B",
        Key::C => "C",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::G => "G",
        Key::H => "H",
        Key::I => "I",
        Key::J => "J",
        Key::K => "K",
        Key::L => "L",
        Key::M => "M",
        Key::N => "N",
        Key::O => "O",
        Key::P => "P",
        Key::Q => "Q",
        Key::R => "R",
        Key::S => "S",
        Key::T => "T",
        Key::U => "U",
        Key::V => "V",
        Key::W => "W",
        Key::X => "X",
        Key::Y => "Y",
        Key::Z => "Z",
        Key::Num0 => "0",
        Key::Num1 => "1",
        Key::Num2 => "2",
        Key::Num3 => "3",
        Key::Num4 => "4",
        Key::Num5 => "5",
        Key::Num6 => "6",
        Key::Num7 => "7",
        Key::Num8 => "8",
        Key::Num9 => "9",
        Key::F1 => "F1",
        Key::F2 => "F2",
        Key::F3 => "F3",
        Key::F4 => "F4",
        Key::F5 => "F5",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::F9 => "F9",
        Key::F10 => "F10",
        Key::F11 => "F11",
        Key::F12 => "F12",
        Key::Space => "Space",
        Key::Tab => "Tab",
        Key::Enter => "Enter",
        Key::Backspace => "Backspace",
        Key::Insert => "Insert",
        Key::Delete => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "PageUp",
        Key::PageDown => "PageDown",
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        _ => return None,
    })
}

pub fn format_from_egui(modifiers: &egui::Modifiers, key: egui::Key) -> Option<String> {
    if !(modifiers.ctrl || modifiers.alt || modifiers.shift) {
        return None;
    }
    let token = key_token(key)?;
    let mut parts = Vec::new();
    if modifiers.ctrl {
        parts.push("Ctrl");
    }
    if modifiers.alt {
        parts.push("Alt");
    }
    if modifiers.shift {
        parts.push("Shift");
    }
    parts.push(token);
    Some(parts.join("+"))
}

/// 在独立消息线程上注册全局快捷键；按下时直接切换主窗口的显示状态。
pub struct HotkeyManager {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl HotkeyManager {
    pub fn start(
        spec: HotkeySpec,
        window: Arc<AtomicIsize>,
        ctx: egui::Context,
    ) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("desk-menu-global-hotkey".to_string())
            .spawn(move || {
                let registered = unsafe {
                    RegisterHotKey(
                        None,
                        HOTKEY_ID,
                        HOT_KEY_MODIFIERS(spec.modifiers.0 | MOD_NOREPEAT.0),
                        spec.virtual_key,
                    )
                };
                if let Err(err) = registered {
                    let _ = tx.send(Err(format!("无法注册快捷键 {}：{err}", spec.canonical)));
                    return;
                }
                let thread_id = unsafe { GetCurrentThreadId() };
                if tx.send(Ok(thread_id)).is_err() {
                    unsafe {
                        let _ = UnregisterHotKey(None, HOTKEY_ID);
                    }
                    return;
                }
                let mut msg = MSG::default();
                loop {
                    let result = unsafe { GetMessageW(&mut msg, None, 0, 0) };
                    if result.0 <= 0 {
                        break;
                    }
                    if msg.message == WM_HOTKEY && msg.wParam.0 == HOTKEY_ID as usize {
                        crate::tray::toggle_main_window(&window);
                        ctx.request_repaint();
                    }
                }
                unsafe {
                    let _ = UnregisterHotKey(None, HOTKEY_ID);
                }
            })
            .map_err(|err| format!("无法启动快捷键线程：{err}"))?;
        match rx.recv() {
            Ok(Ok(thread_id)) => Ok(Self {
                thread_id,
                thread: Some(handle),
            }),
            Ok(Err(err)) => {
                let _ = handle.join();
                Err(err)
            }
            Err(_) => Err("快捷键线程意外退出".to_string()),
        }
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        if let Some(handle) = self.thread.take() {
            let posted = unsafe {
                PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0))
            }
            .is_ok();
            if posted {
                let _ = handle.join();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalizes_global_hotkeys() {
        let spec = parse("alt + ctrl + d").unwrap();
        assert_eq!(spec.canonical, "Ctrl+Alt+D");
        assert_eq!(spec.virtual_key, 'D' as u32);
        assert_eq!(spec.modifiers.0, (MOD_CONTROL.0 | MOD_ALT.0));
        let function_key = parse("Ctrl+Shift+F12").unwrap();
        assert_eq!(function_key.canonical, "Ctrl+Shift+F12");
        assert_eq!(function_key.virtual_key, 0x7B);
        let space = parse("Ctrl+Alt+Space").unwrap();
        assert_eq!(space.canonical, "Ctrl+Alt+Space");
        assert_eq!(space.virtual_key, 0x20);
    }

    #[test]
    fn rejects_global_hotkeys_without_modifiers() {
        assert!(parse("D").is_err());
        assert!(parse("Ctrl").is_err());
        assert!(parse("Ctrl+Unknown").is_err());
        assert_eq!(
            format_from_egui(
                &egui::Modifiers {
                    ctrl: true,
                    alt: true,
                    ..Default::default()
                },
                egui::Key::Space
            )
            .as_deref(),
            Some("Ctrl+Alt+Space")
        );
        assert!(format_from_egui(&egui::Modifiers::NONE, egui::Key::Space).is_none());
    }
}
