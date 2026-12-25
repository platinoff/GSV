//! System-tray presence: visible icon, explicit Disconnect, Quit.
//!
//! Owner idea: after pairing, the window minimizes to the tray and the
//! paired agent works against the local ecosystem environment. The tray
//! must stay *visible* — icon state shows bound/unbound, and the menu
//! always offers Disconnect (unbind) and Quit. A hidden background agent
//! with no visible off switch is explicitly not the design.
//!
//! Windows (this band): a real Win32 tray icon via `Shell_NotifyIconW`
//! behind `#[cfg(windows)]`, minimal hand-written FFI, zero new
//! dependencies. Right-click menu: Disconnect per bound agent + Quit;
//! menu actions call the same config `unbind` + audit code as the CLI.
//! Built on Windows was confirmed by the owner 2026-12-25 (scaffold);
//! this tray band itself still needs the owner-box run to prove the
//! icon/menu live — compile-checked for `x86_64-pc-windows-gnu` on
//! Linux, not yet run on Windows. State stays **not connected**.
//! Linux: honest stub/status only, no fake tray.

use crate::config::{Agent, Config};

/// Menu command ids (Win32 `WM_COMMAND` wParam low word).
pub const MENU_DISCONNECT_MUSE: u32 = 1001;
pub const MENU_DISCONNECT_XBOT: u32 = 1002;
pub const MENU_QUIT: u32 = 1003;

/// What a tray menu entry does. Pure model, shared by the Windows menu
/// builder and tests; the action itself reuses CLI bind/unbind code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Disconnect(Agent),
    Quit,
}

pub fn action_for_menu_id(id: u32) -> Option<TrayAction> {
    match id {
        MENU_DISCONNECT_MUSE => Some(TrayAction::Disconnect(Agent::Muse)),
        MENU_DISCONNECT_XBOT => Some(TrayAction::Disconnect(Agent::Xbot)),
        MENU_QUIT => Some(TrayAction::Quit),
        _ => None,
    }
}

/// Menu entries for the current bindings: one Disconnect per bound
/// agent, always Quit. No bound agent = Quit only, never a fake
/// Disconnect that does nothing.
pub fn menu_items(config: &Config) -> Vec<(u32, String)> {
    let mut items = Vec::new();
    for binding in &config.bindings {
        let id = match binding.agent {
            Agent::Muse => MENU_DISCONNECT_MUSE,
            Agent::Xbot => MENU_DISCONNECT_XBOT,
        };
        items.push((
            id,
            format!("Disconnect {} ({})", binding.agent, binding.workspace),
        ));
    }
    items.push((MENU_QUIT, "Quit gsv-agentportal".to_string()));
    items
}

/// Tooltip / status line: bound state is visible, connection is not
/// claimed. Built is not connected.
pub fn tray_tooltip(config: &Config) -> String {
    if config.bindings.is_empty() {
        "gsv-agentportal: no agent bound (not connected)".to_string()
    } else {
        let names: Vec<&str> = config.bindings.iter().map(|b| b.agent.as_str()).collect();
        format!(
            "gsv-agentportal: {} bound-local-only (not connected)",
            names.join(", ")
        )
    }
}

/// What the tray would show right now, given the binding count.
pub fn tray_status(bound_agents: usize) -> String {
    #[cfg(windows)]
    let platform = "windows: Shell_NotifyIcon tray (`tray` runs it, right-click = Disconnect/Quit)";
    #[cfg(not(windows))]
    let platform = "non-windows: foreground `serve` only, tray is Windows-only in this band";
    if bound_agents == 0 {
        format!("tray: no agent bound; {platform}; disconnect = `unbind <agent>`")
    } else {
        format!(
            "tray: {bound_agents} agent(s) bound (local record only, not connected); \
             {platform}; disconnect = `unbind <agent>`"
        )
    }
}

/// Run the tray. Windows: blocking Win32 message loop until Quit.
/// Elsewhere: print honest status and return (no fake tray).
pub fn run() -> Result<(), String> {
    #[cfg(windows)]
    {
        windows::run()
    }
    #[cfg(not(windows))]
    {
        let config = Config::load(&crate::config::config_path())?;
        println!("{}", tray_status(config.bindings.len()));
        println!("tray icon runs on Windows only in this band; nothing faked here");
        Ok(())
    }
}

/// Disconnect one agent exactly like the CLI `unbind`: config save +
/// audit line. Shared by the Windows menu handler.
pub fn disconnect(agent: Agent) -> Result<bool, String> {
    let path = crate::config::config_path();
    let mut config = Config::load(&path)?;
    if config.unbind(agent) {
        config.save(&path)?;
        crate::audit::log(
            &crate::config::audit_path(),
            "unbind",
            &format!("agent={agent} via=tray"),
        )?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg(windows)]
mod windows {
    //! Minimal Win32 FFI, zero dependencies. Only the calls the tray
    //! needs: window class + message-only window, Shell_NotifyIconW
    //! add/modify/delete, popup menu, message loop.

    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};
    use std::ptr::{null, null_mut};

    use super::{action_for_menu_id, disconnect, menu_items, tray_tooltip, TrayAction};
    use crate::config::{audit_path, config_path, Config};

    type Hwnd = *mut c_void;
    type Hinstance = *mut c_void;
    type Hicon = *mut c_void;
    type Hmenu = *mut c_void;
    type Lresult = isize;
    type Wparam = usize;
    type Lparam = isize;
    type Wndproc = Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>;

    const WM_DESTROY: u32 = 0x0002;
    const WM_COMMAND: u32 = 0x0111;
    const WM_RBUTTONUP: u32 = 0x0205;
    const WM_APP: u32 = 0x8000;
    const TRAY_CALLBACK: u32 = WM_APP + 1;
    const NIM_ADD: u32 = 0x0000;
    const NIM_MODIFY: u32 = 0x0001;
    const NIM_DELETE: u32 = 0x0002;
    const NIF_MESSAGE: u32 = 0x0001;
    const NIF_ICON: u32 = 0x0002;
    const NIF_TIP: u32 = 0x0004;
    const MF_STRING: u32 = 0x0000;
    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const IDI_APPLICATION: *const u16 = 32512 as *const u16;

    #[repr(C)]
    struct Wndclassw {
        style: u32,
        lpfn_wnd_proc: Wndproc,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: Hinstance,
        h_icon: Hicon,
        h_cursor: *mut c_void,
        hbr_background: *mut c_void,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct Notifyicondataw {
        cb_size: u32,
        h_wnd: Hwnd,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: Hicon,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_timeout_or_version: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: Guid,
        h_balloon_icon: Hicon,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Msg {
        h_wnd: Hwnd,
        message: u32,
        w_param: Wparam,
        l_param: Lparam,
        time: u32,
        pt: Point,
        l_private: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(class: *const Wndclassw) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: Hmenu,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: Wparam, lparam: Lparam) -> Lresult;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn PostQuitMessage(exit_code: i32);
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> Lresult;
        fn LoadIconW(instance: Hinstance, icon_name: *const u16) -> Hicon;
        fn CreatePopupMenu() -> Hmenu;
        fn AppendMenuW(menu: Hmenu, flags: u32, id: usize, text: *const u16) -> i32;
        fn TrackPopupMenu(
            menu: Hmenu,
            flags: u32,
            x: i32,
            y: i32,
            reserved: i32,
            hwnd: Hwnd,
            rect: *const c_void,
        ) -> i32;
        fn DestroyMenu(menu: Hmenu) -> i32;
        fn GetCursorPos(point: *mut Point) -> i32;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn Shell_NotifyIconW(message: u32, data: *mut Notifyicondataw) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> Hinstance;
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn notify_data(hwnd: Hwnd) -> Notifyicondataw {
        // SAFETY: NOTIFYICONDATAW is plain-old-data; zeroed is the
        // documented starting state, fields below fill what we use.
        let mut data: Notifyicondataw = unsafe { zeroed() };
        data.cb_size = size_of::<Notifyicondataw>() as u32;
        data.h_wnd = hwnd;
        data.u_id = 1;
        data.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.u_callback_message = TRAY_CALLBACK;
        // SAFETY: null instance + IDI_APPLICATION loads the stock icon.
        data.h_icon = unsafe { LoadIconW(null_mut(), IDI_APPLICATION) };
        let config = Config::load(&config_path()).unwrap_or_default();
        for (slot, unit) in data
            .sz_tip
            .iter_mut()
            .zip(tray_tooltip(&config).encode_utf16())
        {
            *slot = unit;
        }
        data
    }

    fn refresh_tooltip(hwnd: Hwnd) {
        let mut data = notify_data(hwnd);
        // SAFETY: data is fully initialized above; NIM_MODIFY only
        // reads it during the call.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut data) };
    }

    fn show_menu(hwnd: Hwnd) {
        let config = Config::load(&config_path()).unwrap_or_default();
        // SAFETY: menu handle checked; entries come from the pure
        // menu model; TrackPopupMenu posts WM_COMMAND to our window.
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            for (id, label) in menu_items(&config) {
                AppendMenuW(menu, MF_STRING, id as usize, wide(&label).as_ptr());
            }
            let mut point = Point::default();
            GetCursorPos(&mut point);
            SetForegroundWindow(hwnd);
            TrackPopupMenu(menu, TPM_RIGHTBUTTON, point.x, point.y, 0, hwnd, null());
            DestroyMenu(menu);
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        wparam: Wparam,
        lparam: Lparam,
    ) -> Lresult {
        match msg {
            TRAY_CALLBACK => {
                if lparam as u32 == WM_RBUTTONUP {
                    show_menu(hwnd);
                }
                0
            }
            WM_COMMAND => {
                match action_for_menu_id((wparam & 0xffff) as u32) {
                    Some(TrayAction::Disconnect(agent)) => {
                        let _ = disconnect(agent);
                        refresh_tooltip(hwnd);
                    }
                    Some(TrayAction::Quit) => {
                        let mut data = notify_data(hwnd);
                        Shell_NotifyIconW(NIM_DELETE, &mut data);
                        let _ = crate::audit::log(&audit_path(), "tray-quit", "via=tray");
                        DestroyWindow(hwnd);
                    }
                    None => {}
                }
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub fn run() -> Result<(), String> {
        crate::audit::log(&audit_path(), "tray-start", "platform=windows")?;
        let class_name = wide("gsv-agentportal-tray");
        // SAFETY: class/window creation with checked handles; the
        // message loop runs until Quit destroys the window.
        unsafe {
            let instance = GetModuleHandleW(null());
            let class = Wndclassw {
                style: 0,
                lpfn_wnd_proc: Some(wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: instance,
                h_icon: LoadIconW(null_mut(), IDI_APPLICATION),
                h_cursor: null_mut(),
                hbr_background: null_mut(),
                lpsz_menu_name: null(),
                lpsz_class_name: class_name.as_ptr(),
            };
            if RegisterClassW(&class) == 0 {
                return Err("RegisterClassW failed for tray window".to_string());
            }
            // Message-only window: HWND_MESSAGE parent (-3).
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                wide("gsv-agentportal").as_ptr(),
                0,
                0,
                0,
                0,
                0,
                (-3isize) as Hwnd,
                null_mut(),
                instance,
                null_mut(),
            );
            if hwnd.is_null() {
                return Err("CreateWindowExW failed for tray window".to_string());
            }
            let mut data = notify_data(hwnd);
            if Shell_NotifyIconW(NIM_ADD, &mut data) == 0 {
                DestroyWindow(hwnd);
                return Err("Shell_NotifyIconW NIM_ADD failed".to_string());
            }
            println!("tray icon visible; right-click = Disconnect/Quit; not connected");
            let mut msg: Msg = zeroed();
            loop {
                let got = GetMessageW(&mut msg, null_mut(), 0, 0);
                if got <= 0 {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_status_is_honest() {
        assert!(tray_status(0).contains("no agent bound"));
        assert!(tray_status(1).contains("not connected"));
        assert!(tray_status(1).contains("unbind"));
    }

    #[test]
    fn menu_offers_disconnect_per_bound_agent_and_quit() {
        let mut config = Config::default();
        assert_eq!(
            menu_items(&config),
            vec![(MENU_QUIT, "Quit gsv-agentportal".to_string())],
            "no binding = no fake Disconnect"
        );
        config.bind(Agent::Muse, r"S:\rust", vec![]);
        let items = menu_items(&config);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].0, MENU_DISCONNECT_MUSE);
        assert!(items[0].1.contains("Disconnect muse"));
        assert_eq!(items[1].0, MENU_QUIT);
        assert_eq!(
            action_for_menu_id(MENU_DISCONNECT_MUSE),
            Some(TrayAction::Disconnect(Agent::Muse))
        );
        assert_eq!(action_for_menu_id(MENU_QUIT), Some(TrayAction::Quit));
        assert_eq!(action_for_menu_id(42), None);
    }

    #[test]
    fn tooltip_never_claims_connected() {
        let mut config = Config::default();
        assert!(tray_tooltip(&config).contains("not connected"));
        config.bind(Agent::Xbot, "/srv/ecosystem", vec![]);
        let tip = tray_tooltip(&config);
        assert!(tip.contains("xbot bound-local-only"));
        assert!(tip.contains("not connected"));
    }
}
