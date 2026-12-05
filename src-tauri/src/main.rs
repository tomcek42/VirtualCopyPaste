#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::thread;
use std::time::Duration;
use tauri::{Manager, Emitter};
use tauri::tray::{TrayIconBuilder, MouseButton, MouseButtonState, TrayIconEvent};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri_plugin_store::StoreExt;
use tauri_plugin_updater::UpdaterExt;

#[cfg(windows)]
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};

#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, KEYEVENTF_SCANCODE,
    VIRTUAL_KEY, VK_MENU, VK_TAB, VK_SHIFT, VK_CONTROL, VK_LMENU, VK_RMENU, VK_RETURN, VK_HOME,
    VK_SPACE,
    VkKeyScanW, MapVirtualKeyW, MAP_VIRTUAL_KEY_TYPE, ToUnicodeEx, GetKeyboardLayout,
};


#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowsHookExW, UnhookWindowsHookEx, CallNextHookEx,
    PeekMessageW, GetMessageW, PostThreadMessageW, TranslateMessage, DispatchMessageW,
    GetForegroundWindow, GetWindowThreadProcessId, GetClassNameW, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT, WH_MOUSE_LL, WH_KEYBOARD_LL, PM_REMOVE, WM_QUIT,
};

#[cfg(windows)]
use windows::Win32::System::Threading::GetCurrentThreadId;

#[cfg(windows)]
use windows::Win32::Foundation::{WPARAM, LPARAM, LRESULT};

#[cfg(windows)]
static CLICK_COUNT: AtomicU32 = AtomicU32::new(0);

/// Set by the Esc hook while typing; checked between characters.
#[cfg(windows)]
static CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Set by the hooks on any physical click or key press while typing; the typing loop pauses.
#[cfg(windows)]
static CLICK_PAUSE: AtomicBool = AtomicBool::new(false);

/// True while the typing loop is paused; only then does a physical Enter mean "resume".
#[cfg(windows)]
static PAUSED: AtomicBool = AtomicBool::new(false);

/// Set by the keyboard hook on a physical Enter while paused.
#[cfg(windows)]
static RESUME_REQUESTED: AtomicBool = AtomicBool::new(false);

/// HWND of the typing target; 0 = no gate. The keyboard hook drops our own keydowns
/// whenever another window is in front or a click is pending. The loop only checks
/// between characters, so without this gate the key already in flight when the user
/// Alt+Tabs or clicks lands in the wrong window (in VCP it overwrites the text box).
#[cfg(windows)]
static GATE_TARGET: AtomicIsize = AtomicIsize::new(0);

/// Set by the hook when it dropped a non-modifier keydown of ours; the loop then types
/// that character again after resuming instead of losing it.
#[cfg(windows)]
static KEY_DROPPED: AtomicBool = AtomicBool::new(false);

/// Diagnostic key log (issue #3): every keyboard event *without* our tag is recorded with
/// vkCode, scanCode, flags (LLKHF_INJECTED 0x10) and dwExtraInfo, to tell physical keys from
/// keys synthesized by Windows or a remote client. Only in `-dev` versions, never in releases.
/// The hook only appends to memory (try_lock, never blocks); the hook thread writes the file
/// `%TEMP%\vcp-keylog.txt` after unhooking.
#[cfg(windows)]
const KEYLOG_ON: bool = {
    let v = env!("CARGO_PKG_VERSION").as_bytes();
    let mut i = 0;
    let mut dev = false;
    while i < v.len() { if v[i] == b'-' { dev = true; } i += 1; }
    dev
};
#[cfg(windows)]
static KEYLOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Dev diagnostics: one line into the keylog (pause loop, not the hook - may block briefly).
#[cfg(windows)]
fn keylog_note(msg: String) {
    if !KEYLOG_ON { return; }
    if let Ok(mut l) = KEYLOG.lock() { l.push(msg); }
}

/// Dev diagnostics: "0x<hwnd>(<class>)" for a window.
#[cfg(windows)]
fn hwnd_desc(h: windows::Win32::Foundation::HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    format!("0x{:X}({})", h.0 as isize, String::from_utf16_lossy(&buf[..n]))
}

#[cfg(windows)]
fn keylog_flush() {
    let lines = match KEYLOG.lock() { Ok(mut l) => std::mem::take(&mut *l), Err(_) => return };
    if lines.is_empty() { return; }
    use std::io::Write;
    let path = std::env::temp_dir().join("vcp-keylog.txt");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "--- paste end, {} untagged events ---", lines.len());
        for l in lines { let _ = writeln!(f, "{}", l); }
    }
}

/// Marker in `dwExtraInfo` of every input we send ourselves. The hooks tell our own keys
/// and clicks apart by this tag, not by LLKHF_INJECTED/LLMHF_INJECTED: inside a Horizon VM
/// the agent injects *all* user input, so the injected flag is set on real Esc, Enter and
/// clicks too and the hooks would ignore the user entirely.
#[cfg(windows)]
const VCP_INPUT_TAG: usize = 0x5643_5000; // ASCII "VCP" + 00

/// How long typing waits for the target to come back to the front after losing focus.
#[cfg(windows)]
const FOCUS_PAUSE_TIMEOUT: Duration = Duration::from_secs(300);

/// Simulate ALT+TAB to switch to the next window.
#[cfg(windows)]
fn alt_tab() {
    let mut inputs: [INPUT; 4] = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VK_MENU, wScan: 0, dwFlags: KEYBD_EVENT_FLAGS(0), time: 0, dwExtraInfo: VCP_INPUT_TAG },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VK_TAB, wScan: 0, dwFlags: KEYBD_EVENT_FLAGS(0), time: 0, dwExtraInfo: VCP_INPUT_TAG },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VK_TAB, wScan: 0, dwFlags: KEYEVENTF_KEYUP, time: 0, dwExtraInfo: VCP_INPUT_TAG },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VK_MENU, wScan: 0, dwFlags: KEYEVENTF_KEYUP, time: 0, dwExtraInfo: VCP_INPUT_TAG },
            },
        },
    ];
    unsafe { SendInput(&mut inputs, std::mem::size_of::<INPUT>() as i32); }
}

/// Low-level mouse hook callback. Increments CLICK_COUNT when the left button goes down.
#[cfg(windows)]
unsafe extern "system" fn mouse_hook_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    // WM_LBUTTONDOWN = 0x0201
    if n_code >= 0 && w_param.0 == 0x0201 {
        CLICK_COUNT.fetch_add(1, Ordering::SeqCst);
    }
    CallNextHookEx(None, n_code, w_param, l_param)
}

/// Wait for the user to left-click `required_clicks` times anywhere on screen.
/// Installs a low-level mouse hook, pumps messages until enough clicks are
/// detected, then removes the hook. Times out after `timeout` duration.
/// The hook only observes clicks (CallNextHookEx) so they still reach the
/// target app — a genuine double-click selects a word naturally.
#[cfg(windows)]
fn wait_for_user_click(required_clicks: u32, timeout: Duration) -> Result<(), String> {
    let required = required_clicks.max(1);
    CLICK_COUNT.store(0, Ordering::SeqCst);

    let hook = unsafe {
        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), None, 0)
            .map_err(|e| format!("Failed to install mouse hook: {}", e))?
    };

    let start = std::time::Instant::now();
    let mut msg = unsafe { std::mem::zeroed() };

    while CLICK_COUNT.load(Ordering::SeqCst) < required {
        if start.elapsed() > timeout {
            unsafe { let _ = UnhookWindowsHookEx(hook); }
            return Err("Timeout waiting for click".to_string());
        }

        unsafe {
            if PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            } else {
                thread::sleep(Duration::from_millis(10));
            }
        }
    }

    unsafe { let _ = UnhookWindowsHookEx(hook); }
    Ok(())
}

/// Low-level keyboard hook callback. A physical Esc press requests cancellation and is
/// swallowed so it does not reach the target (Esc in `vi` or a shell would do damage).
/// Our own SendInput keys carry VCP_INPUT_TAG and are passed through untouched.
#[cfg(windows)]
unsafe extern "system" fn cancel_hook_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if KEYLOG_ON && n_code >= 0 {
        let kb = &*(l_param.0 as *const KBDLLHOOKSTRUCT);
        if kb.dwExtraInfo != VCP_INPUT_TAG {
            if let Ok(mut log) = KEYLOG.try_lock() {
                let msg = match w_param.0 { 0x0100 => "down", 0x0101 => "up", 0x0104 => "sysdown", 0x0105 => "sysup", _ => "?" };
                log.push(format!(
                    "t={} {:7} vk=0x{:02X} scan=0x{:03X} flags=0x{:02X} injected={} extra=0x{:X} paused={}",
                    kb.time, msg, kb.vkCode, kb.scanCode, kb.flags.0,
                    (kb.flags.0 & 0x10) != 0, kb.dwExtraInfo, PAUSED.load(Ordering::SeqCst)
                ));
            }
        }
    }
    // WM_KEYDOWN = 0x0100, WM_SYSKEYDOWN = 0x0104, VK_ESCAPE = 0x1B
    if n_code >= 0 && (w_param.0 == 0x0100 || w_param.0 == 0x0104) {
        let kb = &*(l_param.0 as *const KBDLLHOOKSTRUCT);
        // Our own keydown while the target is not in front (or a click is pending): drop it.
        // Keyups always pass, so no modifier is left held down.
        if kb.dwExtraInfo == VCP_INPUT_TAG {
            let target = GATE_TARGET.load(Ordering::SeqCst);
            if target != 0
                && (CLICK_PAUSE.load(Ordering::SeqCst) || GetForegroundWindow().0 as isize != target)
            {
                // Shift, Ctrl, Alt (generic, left, right) do not count as a lost character.
                if !matches!(kb.vkCode, 0x10 | 0x11 | 0x12 | 0xA0..=0xA5) {
                    KEY_DROPPED.store(true, Ordering::SeqCst);
                }
                return LRESULT(1);
            }
        }
        if kb.vkCode == 0x1B && kb.dwExtraInfo != VCP_INPUT_TAG {
            CANCEL_REQUESTED.store(true, Ordering::SeqCst);
            return LRESULT(1);
        }
        // VK_RETURN = 0x0D. Only while paused, and swallowed: the resume Enter must not
        // become a line break in the target.
        if kb.vkCode == 0x0D && kb.dwExtraInfo != VCP_INPUT_TAG && PAUSED.load(Ordering::SeqCst) {
            RESUME_REQUESTED.store(true, Ordering::SeqCst);
            return LRESULT(1);
        }
        // Any other physical key pauses at once. Alt is the first half of Alt+Tab; waiting
        // for the foreground switch (on Alt release) lets keys slip out. The pausing key is
        // swallowed so no stray character lands in the target - except Alt (VK_MENU 0x12,
        // VK_LMENU 0xA4, VK_RMENU 0xA5) and Tab (0x09) with Alt held (LLKHF_ALTDOWN 0x20),
        // or Alt+Tab would break. A bare Tab is swallowed: it would land as a tab character.
        // Untagged but injected (LLKHF_INJECTED 0x10): another program or Windows itself,
        // never a key the user pressed on this machine. Pass, never pause. Measured (keylogs
        // 2.11.1-dev, local and Horizon, issue #3): our own Shift and RMENU (AltGr) arrive
        // with dwExtraInfo 0x4321DCBA instead of our tag (some software re-injects
        // modifiers), plus the AltGr LCtrl (scancode 0x21D) and VK 0xFF - all injected=true,
        // while every physical key was injected=false. Esc/Enter above still accept any
        // untagged key. Limit: with VCP running *inside* a VM the agent injects real keys
        // too, so there a plain key press no longer pauses (focus loss and clicks still do).
        if (kb.flags.0 & 0x10) != 0 {
            return CallNextHookEx(None, n_code, w_param, l_param);
        }
        // Physical key. Shift/AltGr are swallowed too, or they would change the characters
        // we are typing.
        if kb.dwExtraInfo != VCP_INPUT_TAG && !PAUSED.load(Ordering::SeqCst) {
            CLICK_PAUSE.store(true, Ordering::SeqCst);
            let alt_tab = kb.vkCode == 0x09 && (kb.flags.0 & 0x20) != 0;
            if !alt_tab && !matches!(kb.vkCode, 0x12 | 0xA4 | 0xA5) {
                return LRESULT(1);
            }
        }
    }
    CallNextHookEx(None, n_code, w_param, l_param)
}

/// Low-level mouse hook callback while typing. Any physical button press pauses typing:
/// a click into the target's menu bar or a popup keeps the target in front (so the
/// focus check cannot see it) but swallows or misroutes the following keystrokes.
/// The click itself passes through; our own mouse events (VCP_INPUT_TAG) are ignored.
#[cfg(windows)]
unsafe extern "system" fn pause_mouse_hook_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    // WM_LBUTTONDOWN 0x0201, WM_RBUTTONDOWN 0x0204, WM_MBUTTONDOWN 0x0207, WM_XBUTTONDOWN 0x020B
    if n_code >= 0 && matches!(w_param.0, 0x0201 | 0x0204 | 0x0207 | 0x020B) {
        let ms = &*(l_param.0 as *const MSLLHOOKSTRUCT);
        if ms.dwExtraInfo != VCP_INPUT_TAG {
            CLICK_PAUSE.store(true, Ordering::SeqCst);
        }
    }
    CallNextHookEx(None, n_code, w_param, l_param)
}

/// Thread id of the hook thread (0 = none), for WM_REHOOK.
#[cfg(windows)]
static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);

/// Thread message (WM_APP + 1): re-install the keyboard hook. Low-level hooks run newest
/// first. An embedded RDP client (mstscax, e.g. in Remote Desktop Manager) installs its own
/// keyboard hook whenever it regains focus and swallows every key for the remote session,
/// so after Alt+Tab back our hook never saw the resume Enter (keylog 2.11.1-dev.4: no
/// Enter logged at all after the focus pause). Re-installing puts us in front again.
#[cfg(windows)]
const WM_REHOOK: u32 = 0x8001;

/// Esc-to-cancel hook, alive for the duration of one typing run.
///
/// The hook lives on its own thread with a blocking message loop. It must not live on the
/// typing thread: that thread sleeps between keys, and every key we inject passes through
/// the low-level hook too — an unpumped hook would stall each injected key until the
/// system hook timeout and eventually get the hook silently removed by Windows.
#[cfg(windows)]
struct CancelHook {
    thread_id: u32,
    handle: Option<thread::JoinHandle<()>>,
}

#[cfg(windows)]
impl CancelHook {
    fn install() -> Result<Self, String> {
        CANCEL_REQUESTED.store(false, Ordering::SeqCst);
        CLICK_PAUSE.store(false, Ordering::SeqCst);
        PAUSED.store(false, Ordering::SeqCst);
        RESUME_REQUESTED.store(false, Ordering::SeqCst);
        let (tx, rx) = std::sync::mpsc::channel::<Result<u32, String>>();
        let handle = thread::spawn(move || unsafe {
            let mut hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(cancel_hook_proc), None, 0) {
                Ok(h) => h,
                Err(e) => {
                    let _ = tx.send(Err(format!("Failed to install keyboard hook: {}", e)));
                    return;
                }
            };
            let mouse_hook = match SetWindowsHookExW(WH_MOUSE_LL, Some(pause_mouse_hook_proc), None, 0) {
                Ok(h) => h,
                Err(e) => {
                    let _ = UnhookWindowsHookEx(hook);
                    let _ = tx.send(Err(format!("Failed to install mouse hook: {}", e)));
                    return;
                }
            };
            let _ = tx.send(Ok(GetCurrentThreadId()));
            HOOK_THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
            let mut msg: windows::Win32::UI::WindowsAndMessaging::MSG = std::mem::zeroed();
            // GetMessageW returns 0 on WM_QUIT and -1 on error; stop on both.
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                // Re-install so our hook is first in the chain again (see WM_REHOOK).
                if msg.message == WM_REHOOK {
                    if let Ok(h) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(cancel_hook_proc), None, 0) {
                        let _ = UnhookWindowsHookEx(hook);
                        hook = h;
                    }
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            HOOK_THREAD.store(0, Ordering::SeqCst);
            let _ = UnhookWindowsHookEx(mouse_hook);
            let _ = UnhookWindowsHookEx(hook);
            if KEYLOG_ON { keylog_flush(); }
        });
        match rx.recv() {
            Ok(Ok(thread_id)) => Ok(CancelHook { thread_id, handle: Some(handle) }),
            Ok(Err(e)) => { let _ = handle.join(); Err(e) }
            Err(_) => Err("Keyboard hook thread exited unexpectedly".to_string()),
        }
    }
}

#[cfg(windows)]
impl Drop for CancelHook {
    fn drop(&mut self) {
        PAUSED.store(false, Ordering::SeqCst);
        GATE_TARGET.store(0, Ordering::SeqCst);
        unsafe { let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)); }
        if let Some(h) = self.handle.take() { let _ = h.join(); }
    }
}

/// How a newline is typed into the target: Enter, plus the optional auto-indent cleanup.
///
/// `settle_ms` is the pause after Enter that lets the target app actually process the
/// keystroke and insert its auto-indent before anything else is sent. It is derived from
/// the configured typing delay instead of a fixed constant — a slow target (deep VDI, busy
/// editor) is exactly the case where a hardcoded value is too short and the follow-up keys
/// still land on the *previous* line.
#[derive(Clone, Copy)]
struct EnterOpts {
    /// Drop leading whitespace the target inserted automatically after Enter, so the
    /// indentation carried by the pasted text is not added on top of it.
    clear_indent: bool,
    /// Pause after Enter before the indent cleanup runs (ms).
    settle_ms: u64,
}

impl EnterOpts {
    /// Derive the post-Enter settle time from the configured per-character typing delay.
    /// Scales with how slow the user has told us the target is, with a sane floor/ceiling.
    fn from_typing_delay(clear_indent: bool, typing_delay_ms: u64) -> Self {
        let settle_ms = (typing_delay_ms.saturating_mul(4)).clamp(60, 500);
        EnterOpts { clear_indent, settle_ms }
    }
}

/// Simulate pressing the Enter key, optionally clearing auto-indent on the new line.
///
/// Cleanup is Shift+Home alone: it selects *backwards* from the cursor to the line start,
/// which can only ever cover whitespace the target just inserted. The selection is left
/// standing — the next typed character overwrites it, exactly as it would for a human.
/// No Delete is sent, because on a line that was never auto-indented the selection is
/// empty and Delete would eat the character after the cursor instead. Typing over an
/// empty selection is simply an insert, so the no-auto-indent case stays harmless.
#[cfg(windows)]
fn send_enter(opts: EnterOpts) {
    use windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY;

    let scan_ret = unsafe { MapVirtualKeyW(VK_RETURN.0 as u32, MAP_VIRTUAL_KEY_TYPE(0)) } as u16;

    // Enter down+up
    let mut enter_inputs: [INPUT; 2] = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VK_RETURN, wScan: scan_ret, dwFlags: KEYBD_EVENT_FLAGS(0), time: 0, dwExtraInfo: VCP_INPUT_TAG },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VK_RETURN, wScan: scan_ret, dwFlags: KEYEVENTF_KEYUP, time: 0, dwExtraInfo: VCP_INPUT_TAG },
            },
        },
    ];
    unsafe { SendInput(&mut enter_inputs, std::mem::size_of::<INPUT>() as i32); }

    // Always let the target process the newline before sending anything else, so the next
    // character can't race ahead of the line break.
    thread::sleep(Duration::from_millis(opts.settle_ms));

    if !opts.clear_indent {
        return;
    }

    let scan_home = unsafe { MapVirtualKeyW(VK_HOME.0 as u32, MAP_VIRTUAL_KEY_TYPE(0)) } as u16;
    let scan_shift = unsafe { MapVirtualKeyW(VK_SHIFT.0 as u32, MAP_VIRTUAL_KEY_TYPE(0)) } as u16;

    let ext = KEYEVENTF_EXTENDEDKEY;
    let ext_up = KEYBD_EVENT_FLAGS(KEYEVENTF_EXTENDEDKEY.0 | KEYEVENTF_KEYUP.0);

    // Shift+Home — select from the cursor back to the line start (the auto-indent).
    // Home needs KEYEVENTF_EXTENDEDKEY to avoid being read as a Numpad key.
    let mut select_inputs: [INPUT; 4] = [
        // Shift down
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_SHIFT, wScan: scan_shift, dwFlags: KEYBD_EVENT_FLAGS(0), time: 0, dwExtraInfo: VCP_INPUT_TAG } } },
        // Home down (extended, with Shift held = select to line start)
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_HOME, wScan: scan_home, dwFlags: ext, time: 0, dwExtraInfo: VCP_INPUT_TAG } } },
        // Home up (extended)
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_HOME, wScan: scan_home, dwFlags: ext_up, time: 0, dwExtraInfo: VCP_INPUT_TAG } } },
        // Shift up
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_SHIFT, wScan: scan_shift, dwFlags: KEYEVENTF_KEYUP, time: 0, dwExtraInfo: VCP_INPUT_TAG } } },
    ];
    unsafe { SendInput(&mut select_inputs, std::mem::size_of::<INPUT>() as i32); }

    // Let the selection register before the next character overwrites it — same race as
    // above, one step later.
    thread::sleep(Duration::from_millis(opts.settle_ms / 2));
}

/// Send a real Tab keypress.
///
/// Tab is a control character (U+0009). Injected with KEYEVENTF_UNICODE it arrives as a
/// WM_CHAR that edit controls, browsers and most editors silently drop - which is why
/// tab-based indentation vanished in unicode mode while the vkey path, which maps '\t' to
/// the physical Tab key, reproduced it correctly.
#[cfg(windows)]
fn send_tab() {
    let scan_tab = unsafe { MapVirtualKeyW(VK_TAB.0 as u32, MAP_VIRTUAL_KEY_TYPE(0)) } as u16;
    let mut inputs: [INPUT; 2] = [
        make_key_input(VK_TAB, scan_tab, KEYEVENTF_SCANCODE),
        make_key_input(VK_TAB, scan_tab, KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_KEYUP.0)),
    ];
    unsafe { SendInput(&mut inputs, std::mem::size_of::<INPUT>() as i32); }
}

/// Send a single Unicode character as a keypress via Windows SendInput.
#[cfg(windows)]
fn send_unicode_char(c: char, enter: EnterOpts) {
    // Newlines → send Enter keypress instead of Unicode control character
    if c == '\n' || c == '\r' {
        send_enter(enter);
        return;
    }
    // Tab -> real Tab keypress; as a Unicode control character the target drops it.
    if c == '\t' {
        send_tab();
        return;
    }
    let codes: Vec<u16> = c.encode_utf16(&mut [0u16; 2]).to_vec();
    for code in codes {
        let mut inputs: [INPUT; 2] = [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: code, dwFlags: KEYEVENTF_UNICODE, time: 0, dwExtraInfo: VCP_INPUT_TAG },
                },
            },
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: code, dwFlags: KEYBD_EVENT_FLAGS(KEYEVENTF_UNICODE.0 | KEYEVENTF_KEYUP.0), time: 0, dwExtraInfo: VCP_INPUT_TAG },
                },
            },
        ];
        unsafe { SendInput(&mut inputs, std::mem::size_of::<INPUT>() as i32); }
    }
}

/// EN-US keyboard layout mapping: returns (scancode, shift_state) for a character.
/// Uses hardcoded scancodes from the EN-US physical layout, bypassing MapVirtualKeyW
/// which would use the local (e.g. German) layout and produce wrong scancodes.
/// shift_state: bit 0 = Shift.
/// Returns None for characters not available on EN-US layout (e.g. ö, ä, ü, ß).
#[cfg(windows)]
fn enus_char_to_scancode(c: char) -> Option<(u16, u8)> {
    // Scancodes are hardware positions on a standard 101/102-key keyboard (Set 1).
    // These are layout-independent — the same physical key always has the same scancode.
    let (sc, shift): (u16, u8) = match c {
        // Row 1: number row (scancodes 0x02..0x0D)
        '1' => (0x02, 0), '!' => (0x02, 1),
        '2' => (0x03, 0), '@' => (0x03, 1),
        '3' => (0x04, 0), '#' => (0x04, 1),
        '4' => (0x05, 0), '$' => (0x05, 1),
        '5' => (0x06, 0), '%' => (0x06, 1),
        '6' => (0x07, 0), '^' => (0x07, 1),
        '7' => (0x08, 0), '&' => (0x08, 1),
        '8' => (0x09, 0), '*' => (0x09, 1),
        '9' => (0x0A, 0), '(' => (0x0A, 1),
        '0' => (0x0B, 0), ')' => (0x0B, 1),
        '-' => (0x0C, 0), '_' => (0x0C, 1),
        '=' => (0x0D, 0), '+' => (0x0D, 1),

        // Row 2: QWERTY row (scancodes 0x10..0x1B)
        'q' => (0x10, 0), 'Q' => (0x10, 1),
        'w' => (0x11, 0), 'W' => (0x11, 1),
        'e' => (0x12, 0), 'E' => (0x12, 1),
        'r' => (0x13, 0), 'R' => (0x13, 1),
        't' => (0x14, 0), 'T' => (0x14, 1),
        'y' => (0x15, 0), 'Y' => (0x15, 1),
        'u' => (0x16, 0), 'U' => (0x16, 1),
        'i' => (0x17, 0), 'I' => (0x17, 1),
        'o' => (0x18, 0), 'O' => (0x18, 1),
        'p' => (0x19, 0), 'P' => (0x19, 1),
        '[' => (0x1A, 0), '{' => (0x1A, 1),
        ']' => (0x1B, 0), '}' => (0x1B, 1),

        // Row 3: home row (scancodes 0x1E..0x28)
        'a' => (0x1E, 0), 'A' => (0x1E, 1),
        's' => (0x1F, 0), 'S' => (0x1F, 1),
        'd' => (0x20, 0), 'D' => (0x20, 1),
        'f' => (0x21, 0), 'F' => (0x21, 1),
        'g' => (0x22, 0), 'G' => (0x22, 1),
        'h' => (0x23, 0), 'H' => (0x23, 1),
        'j' => (0x24, 0), 'J' => (0x24, 1),
        'k' => (0x25, 0), 'K' => (0x25, 1),
        'l' => (0x26, 0), 'L' => (0x26, 1),
        ';' => (0x27, 0), ':' => (0x27, 1),
        '\'' => (0x28, 0), '"' => (0x28, 1),

        // Backtick/tilde (scancode 0x29)
        '`' => (0x29, 0), '~' => (0x29, 1),

        // Backslash/pipe (scancode 0x2B)
        '\\' => (0x2B, 0), '|' => (0x2B, 1),

        // Row 4: bottom row (scancodes 0x2C..0x35)
        'z' => (0x2C, 0), 'Z' => (0x2C, 1),
        'x' => (0x2D, 0), 'X' => (0x2D, 1),
        'c' => (0x2E, 0), 'C' => (0x2E, 1),
        'v' => (0x2F, 0), 'V' => (0x2F, 1),
        'b' => (0x30, 0), 'B' => (0x30, 1),
        'n' => (0x31, 0), 'N' => (0x31, 1),
        'm' => (0x32, 0), 'M' => (0x32, 1),
        ',' => (0x33, 0), '<' => (0x33, 1),
        '.' => (0x34, 0), '>' => (0x34, 1),
        '/' => (0x35, 0), '?' => (0x35, 1),

        // Special keys
        ' ' => (0x39, 0),   // Space
        '\t' => (0x0F, 0),  // Tab

        _ => return None,
    };
    Some((sc, shift))
}

/// Send a character targeting an EN-US keyboard layout on the remote side.
/// Uses hardcoded scancodes for the EN-US physical layout, completely bypassing
/// MapVirtualKeyW and VkKeyScanW, so the local system layout is irrelevant.
/// Falls back to Unicode mode for characters not on the EN-US layout (ö, ä, ü, ß, etc.).
#[cfg(windows)]
fn send_vkey_char_enus(c: char, key_delay_ms: u64, enter: EnterOpts) {
    if c == '\n' || c == '\r' {
        send_enter(enter);
        return;
    }

    let (scancode, shift_state) = match enus_char_to_scancode(c) {
        Some(m) => m,
        None => {
            send_unicode_char(c, enter);
            return;
        }
    };

    let needs_shift = (shift_state & 1) != 0;
    let intra_delay = Duration::from_millis(key_delay_ms);

    // Press Shift if needed
    if needs_shift {
        let scan_shift = 0x2Au16; // Left Shift scancode
        let mut input = [INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scan_shift,
                    dwFlags: KEYEVENTF_SCANCODE,
                    time: 0,
                    dwExtraInfo: VCP_INPUT_TAG,
                },
            },
        }];
        unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
        thread::sleep(intra_delay);
    }

    // Press and release the key using scancode only (no VK)
    let mut key_events: [INPUT; 2] = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scancode,
                    dwFlags: KEYEVENTF_SCANCODE,
                    time: 0,
                    dwExtraInfo: VCP_INPUT_TAG,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scancode,
                    dwFlags: KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_KEYUP.0),
                    time: 0,
                    dwExtraInfo: VCP_INPUT_TAG,
                },
            },
        },
    ];
    unsafe { SendInput(&mut key_events, std::mem::size_of::<INPUT>() as i32); }

    // Release Shift if it was pressed
    if needs_shift {
        thread::sleep(intra_delay);
        let scan_shift = 0x2Au16;
        let mut input = [INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scan_shift,
                    dwFlags: KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_KEYUP.0),
                    time: 0,
                    dwExtraInfo: VCP_INPUT_TAG,
                },
            },
        }];
        unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
    }
}


/// DE-DE (German T1) keyboard layout mapping: returns (scancode, shift_state) for a character.
///
/// Counterpart to `enus_char_to_scancode()` for targets whose console runs a German layout.
/// It exists because the generic `send_vkey_char()` path resolves characters through
/// `VkKeyScanW` against the *local* layout, and `VkKeyScanW` returning -1 falls back to
/// Unicode silently — which works locally and fails in a nested VDI session, the one
/// environment the Compatible mode exists for.
///
/// Scancodes are hardware positions on a 102-key keyboard (Set 1) and are therefore
/// layout-independent; the German assignment of those positions is hardcoded here.
///
/// shift_state: bit 0 = Shift, bit 1 = AltGr.
///
/// Returns None for characters the German layout cannot produce with a single key
/// (the caller then tries `dede_dead_compose()` and finally Unicode).
#[cfg(windows)]
fn dede_char_to_scancode(c: char) -> Option<(u16, u8)> {
    const S: u8 = 1; // Shift
    const G: u8 = 2; // AltGr

    let (sc, shift): (u16, u8) = match c {
        // Row 1: number row (scancodes 0x02..0x0D)
        '1' => (0x02, 0), '!' => (0x02, S),
        '2' => (0x03, 0), '"' => (0x03, S), '\u{b2}' => (0x03, G),
        '3' => (0x04, 0), '\u{a7}' => (0x04, S), '\u{b3}' => (0x04, G),
        '4' => (0x05, 0), '$' => (0x05, S),
        '5' => (0x06, 0), '%' => (0x06, S),
        '6' => (0x07, 0), '&' => (0x07, S),
        '7' => (0x08, 0), '/' => (0x08, S), '{' => (0x08, G),
        '8' => (0x09, 0), '(' => (0x09, S), '[' => (0x09, G),
        '9' => (0x0A, 0), ')' => (0x0A, S), ']' => (0x0A, G),
        '0' => (0x0B, 0), '=' => (0x0B, S), '}' => (0x0B, G),
        '\u{df}' => (0x0C, 0), '?' => (0x0C, S), '\\' => (0x0C, G),
        // 0x0D carries the two dead accents and is listed at the end of this match.

        // Row 2: QWERTZ row (scancodes 0x10..0x1B)
        'q' => (0x10, 0), 'Q' => (0x10, S), '@' => (0x10, G),
        'w' => (0x11, 0), 'W' => (0x11, S),
        'e' => (0x12, 0), 'E' => (0x12, S), '\u{20ac}' => (0x12, G),
        'r' => (0x13, 0), 'R' => (0x13, S),
        't' => (0x14, 0), 'T' => (0x14, S),
        'z' => (0x15, 0), 'Z' => (0x15, S),
        'u' => (0x16, 0), 'U' => (0x16, S),
        'i' => (0x17, 0), 'I' => (0x17, S),
        'o' => (0x18, 0), 'O' => (0x18, S),
        'p' => (0x19, 0), 'P' => (0x19, S),
        '\u{fc}' => (0x1A, 0), '\u{dc}' => (0x1A, S),
        '+' => (0x1B, 0), '*' => (0x1B, S), '~' => (0x1B, G),

        // Row 3: home row (scancodes 0x1E..0x2B)
        'a' => (0x1E, 0), 'A' => (0x1E, S),
        's' => (0x1F, 0), 'S' => (0x1F, S),
        'd' => (0x20, 0), 'D' => (0x20, S),
        'f' => (0x21, 0), 'F' => (0x21, S),
        'g' => (0x22, 0), 'G' => (0x22, S),
        'h' => (0x23, 0), 'H' => (0x23, S),
        'j' => (0x24, 0), 'J' => (0x24, S),
        'k' => (0x25, 0), 'K' => (0x25, S),
        'l' => (0x26, 0), 'L' => (0x26, S),
        '\u{f6}' => (0x27, 0), '\u{d6}' => (0x27, S),
        '\u{e4}' => (0x28, 0), '\u{c4}' => (0x28, S),
        '#' => (0x2B, 0), '\'' => (0x2B, S),

        // Row 4: bottom row. 0x56 is the 102nd key left of Y, which the EN-US layout
        // does not have at all — this is where < > | live on a German keyboard.
        '<' => (0x56, 0), '>' => (0x56, S), '|' => (0x56, G),
        'y' => (0x2C, 0), 'Y' => (0x2C, S),
        'x' => (0x2D, 0), 'X' => (0x2D, S),
        'c' => (0x2E, 0), 'C' => (0x2E, S),
        'v' => (0x2F, 0), 'V' => (0x2F, S),
        'b' => (0x30, 0), 'B' => (0x30, S),
        'n' => (0x31, 0), 'N' => (0x31, S),
        'm' => (0x32, 0), 'M' => (0x32, S), '\u{b5}' => (0x32, G),
        ',' => (0x33, 0), ';' => (0x33, S),
        '.' => (0x34, 0), ':' => (0x34, S),
        '-' => (0x35, 0), '_' => (0x35, S),

        // Special keys
        ' ' => (0x39, 0),   // Space
        '\t' => (0x0F, 0),  // Tab

        // Dead keys typed standalone. The key alone only arms the accent, so the sender
        // has to flush it with Space — see dede_is_dead(). Shift+^ is the degree sign and
        // is not dead.
        '^' => (0x29, 0), '\u{b0}' => (0x29, S),
        '\u{b4}' => (0x0D, 0), '`' => (0x0D, S),

        _ => return None,
    };
    Some((sc, shift))
}

/// Does this German-layout key position arm a dead key instead of emitting a character?
///
/// The German T1 layout has exactly three: ^ (0x29 unshifted), the acute accent
/// (0x0D unshifted) and the grave accent (0x0D shifted). Shift+^ is the degree sign and
/// is *not* dead, and AltGr++ is ~ which is not dead on Windows German either — so this
/// is a closed, hardcoded set rather than a `ToUnicodeEx` probe. `is_dead_key()` cannot
/// answer it: that one queries the *local* layout, and this path exists precisely for the
/// case where the local and target layouts differ.
#[cfg(windows)]
fn dede_is_dead(sc: u16, shift: u8) -> bool {
    matches!((sc, shift), (0x29, 0) | (0x0D, 0) | (0x0D, 1))
}

/// Accented characters the German layout produces as dead key + base letter.
///
/// Returns ((dead_sc, dead_shift), (base_sc, base_shift)). This is what makes the DE-DE
/// table worth having over the EN-US one: the accented vowels are reachable as real
/// keystrokes here, whereas the EN-US table has to fall back to Unicode for them.
///
/// Not listed: n-tilde, a-tilde, o-tilde, c-cedilla. German T1 has no dead tilde and no
/// cedilla, so those stay Unicode.
#[cfg(windows)]
fn dede_dead_compose(c: char) -> Option<((u16, u8), (u16, u8))> {
    const S: u8 = 1;
    const ACUTE: (u16, u8) = (0x0D, 0);
    const GRAVE: (u16, u8) = (0x0D, S);
    const CIRC: (u16, u8) = (0x29, 0);

    // Base letter positions. Note QWERTZ: y sits on 0x2C, z on 0x15.
    const A: u16 = 0x1E;
    const E: u16 = 0x12;
    const I: u16 = 0x17;
    const O: u16 = 0x18;
    const U: u16 = 0x16;
    const Y: u16 = 0x2C;

    let (dead, base): ((u16, u8), (u16, u8)) = match c {
        '\u{e1}' => (ACUTE, (A, 0)), '\u{c1}' => (ACUTE, (A, S)),
        '\u{e9}' => (ACUTE, (E, 0)), '\u{c9}' => (ACUTE, (E, S)),
        '\u{ed}' => (ACUTE, (I, 0)), '\u{cd}' => (ACUTE, (I, S)),
        '\u{f3}' => (ACUTE, (O, 0)), '\u{d3}' => (ACUTE, (O, S)),
        '\u{fa}' => (ACUTE, (U, 0)), '\u{da}' => (ACUTE, (U, S)),
        '\u{fd}' => (ACUTE, (Y, 0)), '\u{dd}' => (ACUTE, (Y, S)),

        '\u{e0}' => (GRAVE, (A, 0)), '\u{c0}' => (GRAVE, (A, S)),
        '\u{e8}' => (GRAVE, (E, 0)), '\u{c8}' => (GRAVE, (E, S)),
        '\u{ec}' => (GRAVE, (I, 0)), '\u{cc}' => (GRAVE, (I, S)),
        '\u{f2}' => (GRAVE, (O, 0)), '\u{d2}' => (GRAVE, (O, S)),
        '\u{f9}' => (GRAVE, (U, 0)), '\u{d9}' => (GRAVE, (U, S)),

        '\u{e2}' => (CIRC, (A, 0)), '\u{c2}' => (CIRC, (A, S)),
        '\u{ea}' => (CIRC, (E, 0)), '\u{ca}' => (CIRC, (E, S)),
        '\u{ee}' => (CIRC, (I, 0)), '\u{ce}' => (CIRC, (I, S)),
        '\u{f4}' => (CIRC, (O, 0)), '\u{d4}' => (CIRC, (O, S)),
        '\u{fb}' => (CIRC, (U, 0)), '\u{db}' => (CIRC, (U, S)),

        _ => return None,
    };
    Some((dead, base))
}

/// Press one key position with Shift and/or AltGr, using scancodes only.
///
/// No virtual key is set: the target resolves the scancode through *its own* layout,
/// which is the whole point of the layout-targeted paths. AltGr is sent as the physical
/// right Alt (scancode 0x38 + KEYEVENTF_EXTENDEDKEY), never as Ctrl+Alt — Ctrl+Alt is a
/// hotkey combination that shells, editors and remote clients intercept before the layout
/// ever sees it.
#[cfg(windows)]
fn press_scancode_with_mods(sc: u16, shift_state: u8, intra_delay: Duration) {
    use windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY;

    const SCAN_LSHIFT: u16 = 0x2A;
    const SCAN_RALT: u16 = 0x38;

    let needs_shift = (shift_state & 1) != 0;
    let needs_altgr = (shift_state & 2) != 0;
    let has_mods = needs_shift || needs_altgr;

    let down = KEYEVENTF_SCANCODE;
    let up = KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_KEYUP.0);
    let ext_down = KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_EXTENDEDKEY.0);
    let ext_up = KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_EXTENDEDKEY.0 | KEYEVENTF_KEYUP.0);

    let send = |scan: u16, flags: KEYBD_EVENT_FLAGS| {
        let mut input = [make_key_input(VIRTUAL_KEY(0), scan, flags)];
        unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
    };

    if needs_shift {
        send(SCAN_LSHIFT, down);
    }
    if needs_altgr {
        send(SCAN_RALT, ext_down);
    }
    // Give nested remote sessions time to register the modifier before the key arrives.
    if has_mods {
        thread::sleep(intra_delay);
    }

    send(sc, down);
    send(sc, up);

    if has_mods {
        thread::sleep(intra_delay);
    }
    if needs_altgr {
        send(SCAN_RALT, ext_up);
    }
    if needs_shift {
        send(SCAN_LSHIFT, up);
    }
}

/// Send a character targeting a German (DE-DE / T1) keyboard layout on the remote side.
///
/// Mirrors `send_vkey_char_enus()`: hardcoded scancodes, no `VkKeyScanW` and no
/// `MapVirtualKeyW`, so the local system layout is irrelevant. It adds two things the
/// EN-US path does not need:
///   * dead keys are flushed with Space when typed standalone (^ and the two accents),
///     otherwise a dead key at the end of the text never appears at all;
///   * accented letters are composed as dead key + base letter, so they arrive as real
///     keystrokes instead of Unicode.
/// Anything the German layout cannot reach still falls back to Unicode mode.
#[cfg(windows)]
fn send_vkey_char_dede(c: char, key_delay_ms: u64, enter: EnterOpts) {
    if c == '\n' || c == '\r' {
        send_enter(enter);
        return;
    }

    let intra_delay = Duration::from_millis(key_delay_ms);

    // Composed accents first: an accented vowel has no single-key position but, unlike the
    // euro sign, is reachable as two keystrokes.
    if let Some((dead, base)) = dede_dead_compose(c) {
        press_scancode_with_mods(dead.0, dead.1, intra_delay);
        thread::sleep(intra_delay);
        press_scancode_with_mods(base.0, base.1, intra_delay);
        return;
    }

    let (sc, shift) = match dede_char_to_scancode(c) {
        Some(m) => m,
        None => {
            send_unicode_char(c, enter);
            return;
        }
    };

    press_scancode_with_mods(sc, shift, intra_delay);

    // A standalone dead key has only armed an accent so far — Space commits it.
    if dede_is_dead(sc, shift) {
        flush_dead_key(intra_delay);
    }
}
/// Does pressing `vk` in `shift_state` arm a dead key on the local layout?
///
/// Dead keys (` ´ ^ ~ on German, French and most non-US layouts) do not emit a character.
/// They arm an accent and wait for the next key to decide whether the two combine. A dead
/// key at the very end of the text therefore never appears at all — that is why
/// "`Chat.txt`" lost its closing backtick while the opening one survived (the following
/// "C" does not combine, so the layout flushed the accent out in front of it).
///
/// wFlags bit 2 asks ToUnicodeEx not to mutate the layout's own dead-key state
/// (Windows 10 1607+), which keeps this a side-effect-free query.
#[cfg(windows)]
fn is_dead_key(vk: VIRTUAL_KEY, scancode: u16, shift_state: u16) -> bool {
    let mut key_state = [0u8; 256];
    if shift_state & 1 != 0 { key_state[VK_SHIFT.0 as usize] = 0x80; }
    if shift_state & 2 != 0 { key_state[VK_CONTROL.0 as usize] = 0x80; }
    if shift_state & 4 != 0 { key_state[VK_MENU.0 as usize] = 0x80; }

    let hkl = unsafe { GetKeyboardLayout(0) };
    let mut buf = [0u16; 8];
    let rc = unsafe {
        ToUnicodeEx(vk.0 as u32, scancode as u32, &key_state, &mut buf, 0x04, Some(hkl))
    };
    rc < 0
}

/// Press Space to release an armed dead key as its standalone accent character.
///
/// This is what a human does to type a bare ` or ^: hit the dead key, then Space. It also
/// guarantees the accent cannot silently combine with the next character we send.
#[cfg(windows)]
fn flush_dead_key(intra_delay: Duration) {
    thread::sleep(intra_delay);
    let scan_space = unsafe { MapVirtualKeyW(VK_SPACE.0 as u32, MAP_VIRTUAL_KEY_TYPE(0)) } as u16;
    let mut space_events: [INPUT; 2] = [
        make_key_input(VK_SPACE, scan_space, KEYEVENTF_SCANCODE),
        make_key_input(VK_SPACE, scan_space, KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_KEYUP.0)),
    ];
    unsafe { SendInput(&mut space_events, std::mem::size_of::<INPUT>() as i32); }
}

/// Send a character by simulating real key presses via VkKeyScanW (compatible with VDI/Remote).
/// Maps the character to a virtual key code + modifier state, then sends scancode-based input.
/// Sends modifier and key events separately with small delays between them to ensure
/// nested remote sessions (RDP → VDI → Console) process each event correctly.
/// Falls back to Unicode mode for characters not in the current keyboard layout.
///
/// Characters that need AltGr (VkKeyScanW reports Ctrl+Alt) are sent as a real right Alt,
/// not as Ctrl + left Alt. The two are not interchangeable: Ctrl+Alt+<key> is a hotkey
/// combination that shells, editors and remote-session clients may swallow before the
/// layout ever sees it, while AltGr is a single extended key the layout resolves itself.
/// That is why `}` (AltGr+0), `²` (AltGr+2) and `³` (AltGr+3) went missing on de-DE while
/// their mapping via VkKeyScanW/ToUnicodeEx was provably correct.
#[cfg(windows)]
fn send_vkey_char(c: char, key_delay_ms: u64, enter: EnterOpts) {
    use windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY;

    // Newlines → send Enter keypress
    if c == '\n' || c == '\r' {
        send_enter(enter);
        return;
    }

    // Encode to UTF-16 and use VkKeyScanW to find the virtual key
    let mut buf = [0u16; 2];
    let encoded = c.encode_utf16(&mut buf);

    // VkKeyScanW only works with BMP characters (single u16)
    if encoded.len() != 1 {
        // Supplementary character — fall back to unicode mode
        send_unicode_char(c, enter);
        return;
    }

    let result = unsafe { VkKeyScanW(encoded[0]) };

    // VkKeyScanW returns -1 if the character can't be mapped
    if result == -1 {
        // Character not available in current keyboard layout — fall back to unicode
        send_unicode_char(c, enter);
        return;
    }

    let vk = VIRTUAL_KEY((result as u16) & 0xFF);
    let shift_state = ((result as u16) >> 8) & 0xFF;
    let needs_shift = (shift_state & 1) != 0;
    let needs_ctrl = (shift_state & 2) != 0;
    let needs_alt = (shift_state & 4) != 0;

    // Get the hardware scancode for this virtual key
    let scancode = unsafe { MapVirtualKeyW(vk.0 as u32, MAP_VIRTUAL_KEY_TYPE(0)) } as u16;

    let intra_delay = Duration::from_millis(key_delay_ms);
    let has_modifiers = needs_shift || needs_ctrl || needs_alt;
    // Ctrl+Alt in the layout's shift state means AltGr — send the physical right Alt
    // instead of the two separate modifiers. Windows raises the implicit Ctrl itself.
    let is_altgr = needs_ctrl && needs_alt;
    // Right Alt sits on the same scancode as left Alt and is told apart only by the
    // extended-key flag.
    let scan_ralt = 0x38u16;
    let ext_down = KEYEVENTF_EXTENDEDKEY;
    let ext_up = KEYBD_EVENT_FLAGS(KEYEVENTF_EXTENDEDKEY.0 | KEYEVENTF_KEYUP.0);
    // Query before sending: this key may arm an accent instead of typing a character.
    let dead = is_dead_key(vk, scancode, shift_state);

    // Press modifiers one at a time with delays between them
    if needs_shift {
        let mut input = [make_key_input(VK_SHIFT, 0, KEYBD_EVENT_FLAGS(0))];
        unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
    }
    if is_altgr {
        let mut input = [make_key_input(VK_RMENU, scan_ralt, ext_down)];
        unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
    } else {
        if needs_ctrl {
            let mut input = [make_key_input(VK_CONTROL, 0, KEYBD_EVENT_FLAGS(0))];
            unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
        }
        if needs_alt {
            let mut input = [make_key_input(VK_LMENU, 0, KEYBD_EVENT_FLAGS(0))];
            unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
        }
    }

    // Delay after modifiers to let remote sessions register the modifier state
    if has_modifiers {
        thread::sleep(intra_delay);
    }

    // Press and release the key (using scancode)
    let mut key_events: [INPUT; 2] = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: scancode,
                    dwFlags: KEYEVENTF_SCANCODE,
                    time: 0,
                    dwExtraInfo: VCP_INPUT_TAG,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: scancode,
                    dwFlags: KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_KEYUP.0),
                    time: 0,
                    dwExtraInfo: VCP_INPUT_TAG,
                },
            },
        },
    ];
    unsafe { SendInput(&mut key_events, std::mem::size_of::<INPUT>() as i32); }

    // Delay before releasing modifiers to ensure key event was processed with modifier held
    if has_modifiers {
        thread::sleep(intra_delay);
    }

    // Release modifiers (reverse order)
    if is_altgr {
        let mut input = [make_key_input(VK_RMENU, scan_ralt, ext_up)];
        unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
    } else {
        if needs_alt {
            let mut input = [make_key_input(VK_LMENU, 0, KEYEVENTF_KEYUP)];
            unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
        }
        if needs_ctrl {
            let mut input = [make_key_input(VK_CONTROL, 0, KEYEVENTF_KEYUP)];
            unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
        }
    }
    if needs_shift {
        let mut input = [make_key_input(VK_SHIFT, 0, KEYEVENTF_KEYUP)];
        unsafe { SendInput(&mut input, std::mem::size_of::<INPUT>() as i32); }
    }

    // Dead key armed an accent instead of typing it — Space commits it as a real character.
    if dead {
        flush_dead_key(intra_delay);
    }
}

/// Helper to build a simple key INPUT event.
#[cfg(windows)]
fn make_key_input(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: VCP_INPUT_TAG,
            },
        },
    }
}

/// Tauri command: check if Accessibility permission is granted.
/// Always returns true on Windows.
#[tauri::command]
fn check_accessibility_permission() -> bool {
    true
}

/// Tauri command: open accessibility settings. No-op on Windows.
#[tauri::command]
fn open_accessibility_settings() -> Result<(), String> {
    Ok(())
}

/// Tauri command: open or focus the settings window.
/// Uses run_on_main_thread to avoid deadlocking when called from a webview invoke.
#[tauri::command]
async fn open_settings(app_handle: tauri::AppHandle) -> Result<(), String> {
    let aot = always_on_top_enabled(&app_handle);
    if let Some(win) = app_handle.get_webview_window("settings") {
        let _ = win.show();
        focus_child_window(&win, aot);
        return Ok(());
    }
    let handle = app_handle.clone();
    app_handle.run_on_main_thread(move || {
        if let Ok(win) = tauri::WebviewWindowBuilder::new(
            &handle,
            "settings",
            tauri::WebviewUrl::App("settings.html".into()),
        )
        .title("Settings — Virtual Copy Paste")
        .inner_size(480.0, 450.0)
        .resizable(true)
        .visible(false)
        .build()
        {
            position_child_near_main(&handle, &win);
            let _ = win.show();
            focus_child_window(&win, aot);
        }
    }).map_err(|e| format!("Failed to open settings: {}", e))?;
    Ok(())
}

/// Tauri command: return the app version from tauri.conf.json.
#[tauri::command]
fn get_version(app_handle: tauri::AppHandle) -> String {
    app_handle.config().version.clone().unwrap_or_else(|| "unknown".to_string())
}

/// Read the Windows system proxy from the registry (Internet Settings).
/// Returns the proxy URL (e.g. "http://proxy:8080") or None if no proxy is configured.
/// Absolute path to reg.exe: a bare "reg" is also searched in the (user-writable) app directory.
#[cfg(windows)]
fn reg_exe() -> std::path::PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    std::path::Path::new(&root).join("System32").join("reg.exe")
}

#[cfg(windows)]
fn get_windows_system_proxy() -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    let output = Command::new(reg_exe())
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyEnable"])
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output()
        .ok()?;
    let enable_str = String::from_utf8_lossy(&output.stdout);
    // ProxyEnable REG_DWORD 0x1 means proxy is active
    if !enable_str.contains("0x1") {
        return None;
    }
    let output = Command::new(reg_exe())
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyServer"])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    let proxy_str = String::from_utf8_lossy(&output.stdout);
    for line in proxy_str.lines() {
        if line.contains("ProxyServer") {
            let value = line.split_whitespace().last()?;
            if value.is_empty() {
                return None;
            }
            // If the proxy value contains "=" it's per-protocol (e.g. "http=proxy:80;https=proxy:443")
            if value.contains('=') {
                for part in value.split(';') {
                    if part.starts_with("https=") {
                        let addr = part.strip_prefix("https=")?;
                        return if addr.contains("://") {
                            Some(addr.to_string())
                        } else {
                            Some(format!("http://{}", addr))
                        };
                    }
                }
                // Fall back to http proxy if no https-specific one
                for part in value.split(';') {
                    if part.starts_with("http=") {
                        let addr = part.strip_prefix("http=")?;
                        return if addr.contains("://") {
                            Some(addr.to_string())
                        } else {
                            Some(format!("http://{}", addr))
                        };
                    }
                }
                return None;
            }
            // Simple proxy (e.g. "proxy:8080")
            return if value.contains("://") {
                Some(value.to_string())
            } else {
                Some(format!("http://{}", value))
            };
        }
    }
    None
}

/// Tauri command: return the system proxy URL, if any.
#[tauri::command]
fn get_system_proxy() -> Option<String> {
    // Check environment variables first
    if let Ok(proxy) = std::env::var("HTTPS_PROXY").or_else(|_| std::env::var("https_proxy")) {
        if !proxy.is_empty() {
            return Some(proxy);
        }
    }
    if let Ok(proxy) = std::env::var("ALL_PROXY").or_else(|_| std::env::var("all_proxy")) {
        if !proxy.is_empty() {
            return Some(proxy);
        }
    }
    #[cfg(windows)]
    {
        return get_windows_system_proxy();
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// The only URLs the UI may open. ShellExecuteW would also start programs, UNC paths and
/// arbitrary protocol handlers, so any script running in a webview must not choose the target.
const ALLOWED_URLS: &[&str] = &[
    "https://github.com/tomcek42/VirtualCopyPaste",
    "https://codepen.io/dsenneff",
    "https://github.com/lamw/vyetti-vsphere-client-customization",
];

/// Tauri command: open a URL in the default browser.
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !ALLOWED_URLS.contains(&url.as_str()) {
        return Err(format!("URL not allowed: {}", url));
    }
    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let url_wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        let operation: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();

        let result = unsafe {
            ShellExecuteW(
                None,
                PCWSTR(operation.as_ptr()),
                PCWSTR(url_wide.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };

        if result.0 as usize <= 32 {
            return Err(format!("ShellExecuteW failed with code {}", result.0 as usize));
        }
    }
    Ok(())
}

/// Tauri command: unregister old hotkey and register a new one.
/// Unregisters ALL currently registered shortcuts first so only the new one is active.
#[tauri::command]
fn update_hotkey(app_handle: tauri::AppHandle, new_hotkey: String) -> Result<String, String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;

    let _ = app_handle.global_shortcut().unregister_all();

    if new_hotkey.is_empty() {
        return Ok("Hotkey cleared".to_string());
    }

    app_handle.global_shortcut().register(new_hotkey.as_str())
        .map_err(|e| format!("Failed to register {}: {}", new_hotkey, e))?;

    Ok(format!("Registered hotkey: {}", new_hotkey))
}

/// Tauri command: cancel a running paste from the VCP window itself.
///
/// With VCP in front, Esc reaches the webview and the cancel hook does not trigger, so the
/// frontend forwards it here. Harmless when no paste runs: `CancelHook::install()` resets
/// the flag at the start of every run.
#[cfg(windows)]
#[tauri::command]
fn cancel_paste() {
    CANCEL_REQUESTED.store(true, Ordering::SeqCst);
}

#[cfg(not(windows))]
#[tauri::command]
fn cancel_paste() {}

/// Tauri command: ALT+TAB, wait for user click in target window, then type.
///
/// Async on purpose: a synchronous command runs on the main thread, and a typing run (or a
/// pause that waits minutes for Enter) would freeze the VCP window until it ends. The work
/// itself blocks, so it goes to the blocking pool.
#[tauri::command]
async fn type_text(app_handle: tauri::AppHandle, text: String, delay_ms: Option<u64>, keyboard_mode: Option<String>, key_press_delay: Option<u64>, target_layout: Option<String>, double_click: Option<bool>, clear_auto_indent: Option<bool>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        type_text_blocking(app_handle, text, delay_ms, keyboard_mode, key_press_delay, target_layout, double_click, clear_auto_indent)
    })
    .await
    .map_err(|e| format!("Typing thread failed: {}", e))?
}

fn type_text_blocking(app_handle: tauri::AppHandle, text: String, delay_ms: Option<u64>, keyboard_mode: Option<String>, key_press_delay: Option<u64>, target_layout: Option<String>, double_click: Option<bool>, clear_auto_indent: Option<bool>) -> Result<String, String> {
    let typing_delay_ms = delay_ms.unwrap_or(20);
    let delay = Duration::from_millis(typing_delay_ms);
    let mode = keyboard_mode.unwrap_or_else(|| "unicode".to_string());
    let kp_delay = key_press_delay.unwrap_or(5);
    let layout = target_layout.unwrap_or_else(|| "auto".to_string());
    let dbl_click = double_click.unwrap_or(false);
    #[cfg(windows)]
    let enter_opts = EnterOpts::from_typing_delay(clear_auto_indent.unwrap_or(true), typing_delay_ms);
    #[cfg(not(windows))]
    let _ = clear_auto_indent;

    #[cfg(windows)]
    {
        // Step 1: ALT+TAB to switch windows
        alt_tab();
        thread::sleep(Duration::from_millis(300));

        // Step 2: Tell the UI we're waiting for a click
        let status = if dbl_click { "waiting-for-double-click" } else { "waiting-for-click" };
        let _ = app_handle.emit("paste-status", status);

        // Step 3: Wait for the user to click in the target window (30s timeout).
        // When double-click mode is on, wait for the user's own double-click
        // (two clicks) before typing — the clicks pass through, so a real
        // double-click selects the word under the cursor for overwrite.
        let required_clicks = if dbl_click { 2 } else { 1 };
        wait_for_user_click(required_clicks, Duration::from_secs(30))?;

        // Brief delay to let the target app process the click and set focus
        thread::sleep(Duration::from_millis(150));

        // The window in front now is the target. If anything else comes to the front
        // while typing (user clicked away, popup from another app), stop instead of
        // typing the rest into the wrong application. In Horizon this is the client window.
        let target = unsafe { GetForegroundWindow() };
        // Never type into VCP itself (main, settings or about window): it would land blind
        // in the text box or nowhere. The UI shows a hint and the Yeti shakes its head.
        let mut owner_pid = 0u32;
        unsafe { GetWindowThreadProcessId(target, Some(&mut owner_pid)) };
        if owner_pid == std::process::id() {
            keylog_note(format!("target is VCP itself ({}), not typing", hwnd_desc(target)));
            return Err("Target is VCP itself".to_string());
        }
        // Physical Esc cancels; dropped (and unhooked) on every return path below.
        let _cancel_hook = CancelHook::install()?;
        GATE_TARGET.store(target.0 as isize, Ordering::SeqCst);

        // Step 4: Tell the UI we're now typing
        let _ = app_handle.emit("paste-status", "typing");

        // Step 5: Type the text (skip \r in \r\n sequences to avoid double Enter).
        // Aborts only between characters: every send_* releases its own modifiers,
        // so no Shift/AltGr is left held down.
        let chars: Vec<char> = text.chars().collect();
        let total = chars.iter().filter(|&&c| c != '\r').count();
        let mut typed = 0;
        let mut i = 0;
        while i < chars.len() {
            if CANCEL_REQUESTED.load(Ordering::SeqCst) {
                return Err(format!("Cancelled with Esc ({}/{} typed)", typed, total));
            }
            let clicked = CLICK_PAUSE.load(Ordering::SeqCst);
            if clicked || unsafe { GetForegroundWindow() } != target {
                // Pause on focus loss or any physical click. Resume needs the same target
                // window in front plus a physical Enter (swallowed): a click can open a menu
                // inside the target, so "target is in front again" alone is not safe.
                // The target keeps its own caret, so refocusing via Alt+Tab continues where
                // it stopped; a click into the text area moves the caret - the UI says so.
                let mut reason = if unsafe { GetForegroundWindow() } != target { "focus" } else { "click" };
                keylog_note(format!("pause reason={} target={} fg={}", reason, hwnd_desc(target), hwnd_desc(unsafe { GetForegroundWindow() })));
                let _ = app_handle.emit("paste-status", format!("paused:{}:{}/{}", reason, typed, total));
                RESUME_REQUESTED.store(false, Ordering::SeqCst);
                PAUSED.store(true, Ordering::SeqCst);
                let paused_at = std::time::Instant::now(); let mut rehook_tick: u32 = 0;
                loop {
                    if CANCEL_REQUESTED.load(Ordering::SeqCst) {
                        return Err(format!("Cancelled with Esc ({}/{} typed)", typed, total));
                    }
                    if paused_at.elapsed() > FOCUS_PAUSE_TIMEOUT {
                        return Err(format!("Not resumed, stopped at {}/{}", typed, total));
                    }
                    // A key pause (Alt) usually turns into a focus loss a moment later.
                    if reason != "focus" && unsafe { GetForegroundWindow() } != target {
                        reason = "focus";
                        let _ = app_handle.emit("paste-status", format!("paused:focus:{}/{}", typed, total));
                    }
                    // While paused with the target in front, re-hook every ~500 ms so a
                    // hook installed by the target after refocusing cannot shadow ours.
                    if { rehook_tick += 1; rehook_tick % 10 == 0 }
                        && unsafe { GetForegroundWindow() } == target
                    {
                        let tid = HOOK_THREAD.load(Ordering::SeqCst);
                        if tid != 0 {
                            unsafe { let _ = PostThreadMessageW(tid, WM_REHOOK, WPARAM(0), LPARAM(0)); }
                        }
                    }
                    if RESUME_REQUESTED.swap(false, Ordering::SeqCst) {
                        let fg = unsafe { GetForegroundWindow() };
                        keylog_note(format!("resume-enter reason={} target={} fg={} match={}", reason, hwnd_desc(target), hwnd_desc(fg), fg == target));
                        if fg == target { break; }
                        let _ = app_handle.emit("paste-status", format!("paused:focus:{}/{}", typed, total));
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                PAUSED.store(false, Ordering::SeqCst);
                CLICK_PAUSE.store(false, Ordering::SeqCst);
                // Let the target settle (Enter key-up, activation) before keys arrive again.
                thread::sleep(Duration::from_millis(300));
                let _ = app_handle.emit("paste-status", "typing");
                continue;
            }
            let c = chars[i];
            // Skip \r if followed by \n (Windows line ending → single Enter)
            if c == '\r' && i + 1 < chars.len() && chars[i + 1] == '\n' {
                i += 1;
                continue;
            }
            KEY_DROPPED.store(false, Ordering::SeqCst);
            match mode.as_str() {
                "vkey" if layout == "en-us" => send_vkey_char_enus(c, kp_delay, enter_opts),
                "vkey" if layout == "de-de" => send_vkey_char_dede(c, kp_delay, enter_opts),
                "vkey" => send_vkey_char(c, kp_delay, enter_opts),
                _ => send_unicode_char(c, enter_opts),
            }
            thread::sleep(delay);
            // Main key dropped by the gate: the loop pauses next round and types it again.
            if KEY_DROPPED.load(Ordering::SeqCst) {
                continue;
            }
            typed += 1;
            i += 1;
        }
    }

    Ok(format!("Typed {} characters", text.len()))
}

/// Show/focus the main window, creating it if hidden.
fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Read the `alwaysOnTop` setting from the store. Defaults to false.
fn always_on_top_enabled(app: &tauri::AppHandle) -> bool {
    match app.store("settings.json") {
        Ok(store) => store
            .get("alwaysOnTop")
            .and_then(|v: serde_json::Value| v.as_bool())
            .unwrap_or(false),
        Err(_) => false,
    }
}

/// Prepare a freshly-built child window (settings/about) for display:
/// pin it above the main window when always-on-top is enabled, then focus it.
/// A normal window can't be raised above an always-on-top main window, so the
/// child must itself be always-on-top while open to avoid hiding behind main.
fn focus_child_window(win: &tauri::WebviewWindow, always_on_top: bool) {
    if always_on_top {
        let _ = win.set_always_on_top(true);
    }
    let _ = win.set_focus();
}

/// Position a child window adjacent to the main window using physical pixels.
/// "settings" prefers left of main, others prefer right. Falls back to centering
/// when neither side fits. All arithmetic in physical pixels — no DPI conversion.
fn position_child_near_main(app: &tauri::AppHandle, win: &tauri::WebviewWindow) {
    use tauri::PhysicalPosition;

    let Some(main_win) = app.get_webview_window("main") else {
        println!("[pos] no main window");
        return;
    };
    let Ok(mp) = main_win.outer_position() else {
        println!("[pos] main outer_position failed");
        return;
    };
    let Ok(ms) = main_win.outer_size() else {
        println!("[pos] main outer_size failed");
        return;
    };
    let Ok(cs) = win.outer_size() else {
        println!("[pos] child outer_size failed");
        return;
    };
    let Some(monitor) = main_win.current_monitor().ok().flatten() else {
        println!("[pos] no monitor");
        return;
    };

    let mon_pos = monitor.position();
    let mon_size = monitor.size();
    let mon_left = mon_pos.x;
    let mon_top = mon_pos.y;
    let mon_right = mon_left + mon_size.width as i32;
    let mon_bottom = mon_top + mon_size.height as i32;

    let mx = mp.x;
    let my = mp.y;
    let mw = ms.width as i32;
    let cw = cs.width as i32;
    let ch = cs.height as i32;
    let gap = 16;

    let left_x = mx - cw - gap;
    let right_x = mx + mw + gap;
    let fits_left = left_x >= mon_left;
    let fits_right = right_x + cw <= mon_right;

    let prefer_left = win.label() == "settings";

    let x = if prefer_left {
        if fits_left { left_x } else if fits_right { right_x } else {
            mon_left + (mon_size.width as i32 - cw) / 2
        }
    } else if fits_right { right_x } else if fits_left { left_x } else {
        mon_left + (mon_size.width as i32 - cw) / 2
    };

    let y = my.max(mon_top).min(mon_bottom - ch);

    println!("[pos] {} main=({},{} {}x{}) child={}x{} mon=({},{} {}x{}) -> ({}, {})",
        win.label(), mx, my, mw, ms.height, cw, ch,
        mon_left, mon_top, mon_size.width, mon_size.height, x, y);

    let _ = win.set_position(PhysicalPosition::new(x, y));
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_window_state::Builder::default()
            .with_filter(|label| label == "main")
            .build())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--start-minimized"]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        show_main_window(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![type_text, cancel_paste, update_hotkey, get_version, open_url, open_settings, get_system_proxy, check_accessibility_permission, open_accessibility_settings])
        .setup(|app| {
            // ── System tray ──
            let version = app.config().version.clone().unwrap_or_else(|| "unknown".to_string());
            let version_label = format!("Virtual Copy Paste v{}", version);
            let version_i = MenuItem::with_id(app, "version", &version_label, false, None::<&str>)?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let show_i = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let settings_i = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let about_i = MenuItem::with_id(app, "about", "About", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&version_i, &sep1, &show_i, &settings_i, &about_i, &separator, &quit_i])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Virtual Copy Paste")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray: &tauri::tray::TrayIcon, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "show" => show_main_window(app),
                        "settings" => {
                            // Open or focus settings window
                            let aot = always_on_top_enabled(app);
                            if let Some(win) = app.get_webview_window("settings") {
                                let _ = win.show();
                                focus_child_window(&win, aot);
                            } else if let Ok(win) = tauri::WebviewWindowBuilder::new(
                                app,
                                "settings",
                                tauri::WebviewUrl::App("settings.html".into()),
                            )
                            .title("Settings — Virtual Copy Paste")
                            .inner_size(480.0, 480.0)
                            .resizable(false)
                            .visible(false)
                            .build()
                            {
                                position_child_near_main(app, &win);
                                let _ = win.show();
                                focus_child_window(&win, aot);
                            }
                        }
                        "about" => {
                            // Open or focus about window
                            let aot = always_on_top_enabled(app);
                            if let Some(win) = app.get_webview_window("about") {
                                let _ = win.show();
                                focus_child_window(&win, aot);
                            } else if let Ok(win) = tauri::WebviewWindowBuilder::new(
                                app,
                                "about",
                                tauri::WebviewUrl::App("about.html".into()),
                            )
                            .title("About — Virtual Copy Paste")
                            .inner_size(340.0, 500.0)
                            .resizable(false)
                            .visible(false)
                            .build()
                            {
                                position_child_near_main(app, &win);
                                let _ = win.show();
                                focus_child_window(&win, aot);
                            }
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            // ── Close to tray instead of quitting ──
            let main_window = app.get_webview_window("main").unwrap();
            let app_handle = app.handle().clone();
            main_window.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    if let Some(win) = app_handle.get_webview_window("main") {
                        let _ = win.hide();
                    }
                }
            });

            // ── Register activate hotkey ──
            // Load saved hotkey from store, fall back to default
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            let default_hotkey = "Ctrl+Shift+V";
            let hotkey_to_register = {
                match app.store("settings.json") {
                    Ok(store) => {
                        store.get("activateHotkey")
                            .and_then(|v: serde_json::Value| v.as_str().map(|s| s.to_string()))
                            .filter(|s: &String| !s.is_empty())
                            .unwrap_or_else(|| default_hotkey.to_string())
                    }
                    Err(e) => {
                        eprintln!("Failed to load settings store, using default hotkey: {}", e);
                        default_hotkey.to_string()
                    }
                }
            };
            match app.global_shortcut().register(hotkey_to_register.as_str()) {
                Ok(_) => println!("Registered activate hotkey: {}", hotkey_to_register),
                Err(e) => {
                    eprintln!("Failed to register {}: {} — trying default", hotkey_to_register, e);
                    if hotkey_to_register != default_hotkey {
                        match app.global_shortcut().register(default_hotkey) {
                            Ok(_) => println!("Registered fallback hotkey: {}", default_hotkey),
                            Err(e2) => eprintln!("Failed to register fallback: {}", e2),
                        }
                    }
                }
            }

            // ── Show window only if NOT launched minimized ──
            let args: Vec<String> = std::env::args().collect();
            let cli_minimized = args.iter().any(|a| a == "--start-minimized");
            let store_minimized = match app.store("settings.json") {
                Ok(store) => store.get("startMinimized")
                    .and_then(|v: serde_json::Value| v.as_bool())
                    .unwrap_or(false),
                Err(_) => false,
            };
            if !cli_minimized && !store_minimized {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }

            // ── Check for updates in background (only if enabled) ──
            let auto_check = match app.store("settings.json") {
                Ok(store) => store.get("autoCheckUpdates")
                    .and_then(|v: serde_json::Value| v.as_bool())
                    .unwrap_or(true),
                Err(_) => true,
            };
            if auto_check {
                let handle = app.handle().clone();
                let current_version = app.config().version.clone().unwrap_or_default();
                // Ensure system proxy is available to reqwest via environment variable
                #[cfg(windows)]
                if std::env::var("HTTPS_PROXY").is_err() && std::env::var("https_proxy").is_err() {
                    if let Some(proxy) = get_windows_system_proxy() {
                        std::env::set_var("HTTPS_PROXY", &proxy);
                        println!("Using system proxy for update check: {}", proxy);
                    }
                }
                tauri::async_runtime::spawn(async move {
                    match handle.updater().expect("updater not configured").check().await {
                        Ok(Some(update)) => {
                            if update.version != current_version {
                                println!("Update available: {} (current: {})", update.version, current_version);
                                let _ = handle.emit("update-available", serde_json::json!({
                                    "version": update.version
                                }));
                            } else {
                                println!("App is up to date (v{})", current_version);
                            }
                        }
                        Ok(None) => println!("App is up to date"),
                        Err(e) => {
                            eprintln!("Update check failed: {}", e);
                        }
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Virtual Copy Paste");
}
