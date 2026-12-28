//! Optional Windows keyboard input, controlled by the GUI.

use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC,
};

pub const OS_INPUT_CONFIG_KEY: &str = "gui.enable_os_input";

static OS_INPUT_ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_os_input_enabled(enabled: bool) {
    OS_INPUT_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn os_input_enabled() -> bool {
    OS_INPUT_ENABLED.load(Ordering::Relaxed)
}

/// Sends one virtual-key down/up event through the Windows input queue.
pub fn send_key(vk: usize, down: bool) -> Result<(), String> {
    if !os_input_enabled() {
        return Err("OS input is disabled".to_string());
    }
    if vk > u8::MAX as usize {
        return Err("virtual key code out of range 0-255".to_string());
    }
    let scan_code = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) };
    if scan_code == 0 {
        return Err("could not map virtual key to scan code".to_string());
    }
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                // Scan-code input is closer to AutoHotkey's `{key down}`
                // behavior and lets normal applications maintain typematic
                // state between the down and up events.
                wVk: 0,
                wScan: scan_code as u16,
                dwFlags: KEYEVENTF_SCANCODE | if down { 0 } else { KEYEVENTF_KEYUP },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let sent = unsafe { SendInput(1, &input, core::mem::size_of::<INPUT>() as i32) };
    if sent == 1 {
        Ok(())
    } else {
        Err(format!("SendInput failed: {}", unsafe { GetLastError() }))
    }
}
