use crate::model::AppEntry;
use std::ffi::c_void;
use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetBitmapBits, GetDIBits, GetObjectW, HGDIOBJ,
    BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
use windows::Win32::UI::Shell::{
    ExtractIconExW, FileOpenDialog, ShellExecuteW, SHGetFileInfoW, SHGetImageList, IFileOpenDialog,
    IShellItem, IShellLinkW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_SYSICONINDEX,
    SHIL_EXTRALARGE, SIGDN_FILESYSPATH, SLGP_RAWPATH, ShellLink, FOS_FILEMUSTEXIST,
    FOS_PICKFOLDERS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetIconInfo, GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_STYLE, HICON,
    ICONINFO, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_SHOWNORMAL, WS_CAPTION,
    WS_THICKFRAME,
};

pub struct LnkInfo {
    pub name: String,
    pub target: String,
    pub arguments: String,
    pub work_dir: String,
    pub icon_path: String,
    pub icon_index: i32,
    pub description: String,
}

pub struct IconImage {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

pub fn init_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_to_string(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0;
    unsafe {
        while *p.add(len) != 0 {
            len += 1;
            if len > 32768 {
                break;
            }
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

fn pwstr_to_string(p: PWSTR) -> String {
    wide_to_string(p.0)
}

fn buf_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

/// 解析 Windows .lnk 快捷方式
pub fn resolve_lnk(path: &str) -> Option<LnkInfo> {
    let name = std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let path_wide = to_wide(path);

    unsafe {
        let link: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let persist: IPersistFile = link.cast().ok()?;
        persist
            .Load(PCWSTR::from_raw(path_wide.as_ptr()), STGM_READ)
            .ok()?;

        let mut target_buf = [0u16; 32768];
        let mut find_data = WIN32_FIND_DATAW::default();
        link.GetPath(&mut target_buf, &mut find_data, SLGP_RAWPATH.0 as u32)
            .ok()?;
        let target = buf_to_string(&target_buf);
        if target.is_empty() {
            return None;
        }

        let mut args_buf = [0u16; 4096];
        let _ = link.GetArguments(&mut args_buf);
        let mut dir_buf = [0u16; 4096];
        let _ = link.GetWorkingDirectory(&mut dir_buf);
        let mut icon_buf = [0u16; 4096];
        let mut icon_index = 0i32;
        let _ = link.GetIconLocation(&mut icon_buf, &mut icon_index);
        let mut desc_buf = [0u16; 1024];
        let _ = link.GetDescription(&mut desc_buf);

        Some(LnkInfo {
            name,
            target,
            arguments: buf_to_string(&args_buf),
            work_dir: buf_to_string(&dir_buf),
            icon_path: buf_to_string(&icon_buf),
            icon_index,
            description: buf_to_string(&desc_buf),
        })
    }
}

/// 无边框窗口：移除系统标题栏，保留可拖拽缩放的隐形边框，并启用 Win11 圆角
pub fn configure_borderless(hwnd: HWND) {
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let new_style = (style & !WS_CAPTION.0) | WS_THICKFRAME.0;
        SetWindowLongW(hwnd, GWL_STYLE, new_style as i32);
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
        );
        let pref = DWMWCP_ROUND.0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &pref as *const i32 as *const c_void,
            4,
        );
    }
}

/// 提取文件/快捷方式的图标像素（RGBA），优先 48px 超清系统图标
pub fn extract_icon(path: &str, index: i32, _size: u32) -> Option<IconImage> {
    let path_wide = to_wide(path);
    let pc_path = PCWSTR::from_raw(path_wide.as_ptr());
    unsafe {
        // 带索引的 DLL / ICO 图标使用 ExtractIconExW
        if index != 0 || path.to_lowercase().ends_with(".ico") {
            let mut large = HICON(std::ptr::null_mut());
            let count = ExtractIconExW(pc_path, index, Some(&mut large), None, 1);
            if count > 0 && !large.0.is_null() {
                let img = hicon_to_rgba(large);
                let _ = DestroyIcon(large);
                if img.is_some() {
                    return img;
                }
            }
        }

        // 优先通过系统图像列表提取 48x48 超清图标
        let mut info = SHFILEINFOW::default();
        let res = SHGetFileInfoW(
            pc_path,
            Default::default(),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX,
        );
        if res != 0 {
            if let Ok(list) = SHGetImageList::<IImageList>(SHIL_EXTRALARGE as i32) {
                if let Ok(hicon) = list.GetIcon(info.iIcon, ILD_TRANSPARENT.0) {
                    let img = hicon_to_rgba(hicon);
                    let _ = DestroyIcon(hicon);
                    if img.is_some() {
                        return img;
                    }
                }
            }
        }

        // 回退到 32px 大图标
        let mut info = SHFILEINFOW::default();
        let res = SHGetFileInfoW(
            pc_path,
            Default::default(),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res == 0 || info.hIcon.0.is_null() {
            return None;
        }
        let img = hicon_to_rgba(info.hIcon);
        let _ = DestroyIcon(info.hIcon);
        img
    }
}

unsafe fn hicon_to_rgba(hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> Option<IconImage> {
    let mut ii = ICONINFO::default();
    GetIconInfo(hicon, &mut ii).ok()?;
    let hbm_color = ii.hbmColor;
    let hbm_mask = ii.hbmMask;

    let mut bm = BITMAP::default();
    if GetObjectW(
        HGDIOBJ(hbm_color.0),
        std::mem::size_of::<BITMAP>() as i32,
        Some(&mut bm as *mut BITMAP as *mut c_void),
    ) == 0
    {
        let _ = DeleteObject(HGDIOBJ(hbm_color.0));
        let _ = DeleteObject(HGDIOBJ(hbm_mask.0));
        return None;
    }
    let w = bm.bmWidth as usize;
    let h = bm.bmHeight as usize;
    if w == 0 || h == 0 || w > 512 || h > 512 {
        let _ = DeleteObject(HGDIOBJ(hbm_color.0));
        let _ = DeleteObject(HGDIOBJ(hbm_mask.0));
        return None;
    }

    let hdc = CreateCompatibleDC(None);
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w as i32;
    bmi.bmiHeader.biHeight = -(h as i32); // top-down
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB.0;

    let mut bgra = vec![0u8; w * h * 4];
    let lines = GetDIBits(
        hdc,
        hbm_color,
        0,
        h as u32,
        Some(bgra.as_mut_ptr() as *mut c_void),
        &mut bmi,
        DIB_RGB_COLORS,
    );

    let mut rgba = vec![0u8; w * h * 4];
    let mut alpha_present = false;
    if lines == h as i32 {
        for i in 0..(w * h) {
            let b = bgra[i * 4];
            let g = bgra[i * 4 + 1];
            let r = bgra[i * 4 + 2];
            let a = bgra[i * 4 + 3];
            rgba[i * 4] = r;
            rgba[i * 4 + 1] = g;
            rgba[i * 4 + 2] = b;
            rgba[i * 4 + 3] = a;
            if a != 0 {
                alpha_present = true;
            }
        }
    }

    // 若颜色位图没有 alpha 通道，用 AND mask 恢复透明区域
    if !alpha_present && !hbm_mask.0.is_null() {
        let stride = ((w + 31) / 32) * 4;
        let mut mask = vec![0u8; stride * h];
        if GetBitmapBits(hbm_mask, mask.len() as i32, mask.as_mut_ptr() as *mut c_void) > 0 {
            for y in 0..h {
                for x in 0..w {
                    let bit = (mask[y * stride + x / 8] >> (7 - (x % 8))) & 1;
                    rgba[(y * w + x) * 4 + 3] = if bit == 0 { 255 } else { 0 };
                }
            }
        }
    }

    let _ = DeleteDC(hdc);
    let _ = DeleteObject(HGDIOBJ(hbm_color.0));
    let _ = DeleteObject(HGDIOBJ(hbm_mask.0));

    Some(IconImage {
        width: w,
        height: h,
        rgba,
    })
}

/// 通过 ShellExecute 启动程序（支持 .exe / .lnk / 文件路径 / URL）
pub fn launch(entry: &AppEntry) -> Result<(), String> {
    let op = to_wide("open");
    let file = to_wide(&entry.target);
    let args = to_wide(&entry.arguments);
    let dir = to_wide(&entry.work_dir);
    let args_ptr = if entry.arguments.is_empty() {
        PCWSTR::null()
    } else {
        PCWSTR::from_raw(args.as_ptr())
    };
    let dir_ptr = if entry.work_dir.is_empty() {
        PCWSTR::null()
    } else {
        PCWSTR::from_raw(dir.as_ptr())
    };

    let res = unsafe {
        ShellExecuteW(
            None,
            PCWSTR::from_raw(op.as_ptr()),
            PCWSTR::from_raw(file.as_ptr()),
            args_ptr,
            dir_ptr,
            SW_SHOWNORMAL,
        )
    };
    let code = res.0 as isize;
    if code > 32 {
        Ok(())
    } else {
        Err(format!("系统错误码 {}", code))
    }
}

/// 打开目标文件所在目录，并尽量在资源管理器中选中该文件。
pub fn reveal_in_explorer(target: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    let path = std::path::Path::new(target);
    if !path.exists() {
        return Err("目标文件已不存在".to_string());
    }
    let mut command = std::process::Command::new("explorer.exe");
    if path.is_file() {
        // explorer 的 /select, 参数需要用原始命令行形式保留路径两侧的引号。
        let cleaned = target.replace('"', "");
        command.raw_arg(format!("/select,\"{cleaned}\""));
    } else {
        command.arg(path);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("无法打开资源管理器：{err}"))
}

pub fn pick_folder() -> Option<String> {
    init_com();
    unsafe {
        let dlg: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dlg.SetOptions(FOS_PICKFOLDERS | FOS_FILEMUSTEXIST).ok()?;
        dlg.Show(None).ok()?;
        let item: IShellItem = dlg.GetResult().ok()?;
        let path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = pwstr_to_string(path);
        CoTaskMemFree(Some(path.0 as *const c_void));
        Some(s)
    }
}

pub fn pick_file() -> Option<String> {
    init_com();
    unsafe {
        let dlg: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dlg.SetOptions(FOS_FILEMUSTEXIST).ok()?;
        dlg.Show(None).ok()?;
        let item: IShellItem = dlg.GetResult().ok()?;
        let path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = pwstr_to_string(path);
        CoTaskMemFree(Some(path.0 as *const c_void));
        Some(s)
    }
}
