//! Windows 原生窗口的少量补充控制。
//!
//! 目前只有一件事：让**原生标题栏**跟随应用的深色/浅色主题。
//!
//! 为什么需要自己动手：egui 的 `Options::sync_window_theme` 会发出
//! `ViewportCommand::SetTheme`，但 eframe 0.38 的 native 后端只实现了
//! `ViewportCommand::CancelClose` —— `SetTheme` 被直接丢弃。
//! 结果是：应用内部是深色，系统标题栏还是浅色，标题文字是黑色的，
//! 在深色标题栏上根本看不清。
//!
//! 这里直接调 DWM 的 `DWMWA_USE_IMMERSIVE_DARK_MODE`，让标题栏真正进入深色。
//!
//! 拿窗口句柄的办法：按进程 ID 枚举顶层窗口。
//! `FindWindowW` 按标题找不可靠 —— 同标题的其它窗口会撞车。

use eframe::egui;

/// 应用窗口标题。与 `main.rs` 里 `ViewportBuilder::with_title` 保持一致。
const WINDOW_TITLE: &str = "央视工具箱";

/// 主题切换时调用：把原生标题栏刷成对应的明暗。
///
/// `dark` 为真时启用 immersive dark mode，标题文字会变成浅色。
///
/// 返回是否真的应用上了。找不到窗口时返回 false，调用方应在下一帧重试。
pub fn sync_title_bar_theme(dark: bool) -> bool {
    apply_dark_mode_to_our_window(dark)
}

/// 本帧应当使用哪种标题栏样式：跟随 egui 当前的主题偏好。
///
/// `ThemePreference::System` 时按系统的深浅色走。
pub fn desired_dark_mode(ctx: &egui::Context) -> bool {
    let pref = ctx.options(|o| o.theme_preference);
    match pref {
        egui::ThemePreference::Dark => true,
        egui::ThemePreference::Light => false,
        // 跟随系统：取当前主题对应的配色里的 dark_mode
        egui::ThemePreference::System => {
            ctx.style_of(ctx.theme()).visuals.dark_mode
        }
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, TRUE};
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    };

    /// Win10 20H1 之前的沉浸式深色属性编号。
    /// windows-sys 0.61 只导出了 20，这个自己定义。
    const DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1: u32 = 19;

    /// 枚举时携带的上下文：本进程 pid + 找到的窗口。
    struct Search {
        pid: u32,
        found: Option<HWND>,
    }

    /// 找到本进程的主窗口句柄。
    ///
    /// 条件：属于当前进程、可见、标题匹配。找不到就返回 None（不致命）。
    fn find_main_window() -> Option<HWND> {
        let mut search = Search {
            pid: unsafe { GetCurrentProcessId() },
            found: None,
        };

        unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let search = &mut *(lparam as *mut Search);

            if IsWindowVisible(hwnd) == 0 {
                return TRUE;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != search.pid {
                return TRUE;
            }
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return TRUE;
            }
            let mut buf = vec![0u16; len as usize + 1];
            GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            if title == super::WINDOW_TITLE {
                search.found = Some(hwnd);
                return 0; // 停止枚举
            }
            TRUE
        }

        unsafe {
            EnumWindows(
                Some(callback),
                &mut search as *mut Search as LPARAM,
            );
        }
        search.found
    }

    /// 给窗口设置 immersive dark mode。
    ///
    /// Win10 20H1 之前用属性 19，之后用 20；两个都设一遍，失败的忽略。
    ///
    /// 返回是否真的应用了 —— 找不到窗口时返回 false，
    /// 调用方据此在下一帧重试（第一帧窗口可能还没建好）。
    pub(super) fn apply_dark_mode(dark: bool) -> bool {
        let Some(hwnd) = find_main_window() else {
            return false;
        };
        let value: i32 = if dark { 1 } else { 0 };
        unsafe {
            let ptr = &value as *const i32 as *const core::ffi::c_void;
            DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, ptr, 4);
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1,
                ptr,
                4,
            );
        }
        true
    }
}

#[cfg(target_os = "windows")]
fn apply_dark_mode_to_our_window(dark: bool) -> bool {
    imp::apply_dark_mode(dark)
}

#[cfg(not(target_os = "windows"))]
fn apply_dark_mode_to_our_window(_dark: bool) -> bool {
    true
}
