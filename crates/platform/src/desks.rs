//! The virtual desktops. Windows writes down for everybody which there are and which one is shown. To change something there
//! are only its shortcuts.
use crate::keys::shortcut;
use crate::{util, Post};
use std::sync::Arc;
use std::time::Duration;
use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects, INFINITE};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_D, VK_F4, VK_LCONTROL, VK_LEFT, VK_LWIN, VK_RIGHT, VK_TAB};

const PLACE: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Desk {
    /// As Windows writes it: `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`.
    pub id: String,
    /// The one it was given, or nothing.
    pub name: String,
}
/// All of them in order; there is always one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Desks {
    pub all: Vec<Desk>,
    pub shown: usize,
}
impl Default for Desks {
    fn default() -> Self {
        Self { all: vec![Desk::default()], shown: 0 }
    }
}

fn guid(b: &[u8; 16]) -> String {
    let (a, b, c, d) = (u32::from_le_bytes([b[0], b[1], b[2], b[3]]), u16::from_le_bytes([b[4], b[5]]), u16::from_le_bytes([b[6], b[7]]), &b[8..]);
    let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02X}")).collect::<String>();
    format!("{{{a:08X}-{b:04X}-{c:04X}-{}-{}}}", hex(&d[..2]), hex(&d[2..]))
}
/// `ids` holds one after the other, `shown` one of them.
fn sort_out(ids: &[u8], shown: &[u8], name: impl Fn(&str) -> String) -> Desks {
    let ids = ids.as_chunks::<16>().0;
    let all: Vec<Desk> = ids.iter().map(guid).map(|id| Desk { name: name(&id), id }).collect();
    if all.is_empty() {
        return Desks::default();
    }
    Desks { all, shown: ids.iter().position(|i| i == shown).unwrap_or(0) }
}
fn current<'a>(ids: &[u8], session: &'a [u8], global: &'a [u8]) -> &'a [u8] {
    if ids.as_chunks::<16>().0.iter().any(|id| id == session) {
        session
    } else {
        global
    }
}

fn session_path() -> Option<String> {
    let mut id = 0;
    unsafe { windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(std::process::id(), &mut id).ok()? };
    Some(format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\SessionInfo\{id}\VirtualDesktops"))
}

fn read(session: Option<&str>) -> Desks {
    let bytes = |name| util::reg_bytes(HKEY_CURRENT_USER, PLACE, name).unwrap_or_default();
    let name = |id: &str| util::reg_text(HKEY_CURRENT_USER, &format!(r"{PLACE}\Desktops\{id}"), "Name").unwrap_or_default().trim().into();
    let ids = bytes("VirtualDesktopIDs");
    let local = session.and_then(|p| util::reg_bytes(HKEY_CURRENT_USER, p, "CurrentVirtualDesktop")).unwrap_or_default();
    sort_out(&ids, current(&ids, &local, &bytes("CurrentVirtualDesktop")), name)
}

// Internal Windows 10 ABI. Only use this IID and slot order on the tested build.
mod direct {
    use windows::core::*;
    use windows::Win32::System::Com::*;

    #[interface("f31574d6-b682-4cdc-bd56-1827860abec6")]
    unsafe trait Manager: IUnknown {
        fn count(&self, n: *mut u32) -> HRESULT;
        fn move_view(&self, view: *mut core::ffi::c_void, desk: *mut core::ffi::c_void) -> HRESULT;
        fn movable(&self, view: *mut core::ffi::c_void, yes: *mut i32) -> HRESULT;
        fn current(&self, desk: *mut Option<IUnknown>) -> HRESULT;
        fn list(&self, array: *mut Option<IUnknown>) -> HRESULT;
        fn adjacent(&self, from: *mut core::ffi::c_void, direction: i32, desk: *mut Option<IUnknown>) -> HRESULT;
        fn switch(&self, desk: *mut core::ffi::c_void) -> HRESULT;
    }

    pub struct Destination(Manager, IUnknown);
    impl Destination {
        pub fn switch(&self) -> bool {
            unsafe { self.0.switch(self.1.as_raw()).is_ok() }
        }
    }

    /// Err means unsupported. Ok(None) means we are already at the edge.
    pub fn destination(by: isize) -> Result<Option<Destination>> {
        if crate::util::build() != 19045 {
            return Err(windows::Win32::Foundation::E_NOTIMPL.into());
        }
        unsafe {
            let shell: IServiceProvider = CoCreateInstance(&GUID::from_u128(0xc2f03a33_21f5_47fa_b4bb_156362a2f239), None, CLSCTX_LOCAL_SERVER)?;
            let manager: Manager = shell.QueryService(&GUID::from_u128(0xc5e0cdca_7b6e_41b2_9fc4_d93975cc467b))?;
            let mut desktop = None;
            manager.current(&mut desktop).ok()?;
            let mut at = desktop.ok_or_else(Error::empty)?;
            let mut moved = false;
            for _ in 0..by.unsigned_abs() {
                let mut next = None;
                let hr = manager.adjacent(at.as_raw(), if by < 0 { 3 } else { 4 }, &mut next);
                if hr == HRESULT(0x80028ca1u32 as i32) {
                    break;
                }
                hr.ok()?;
                at = next.ok_or_else(Error::empty)?;
                moved = true;
            }
            Ok(moved.then_some(Destination(manager, at)))
        }
    }
}
pub use direct::destination;

struct Event(HANDLE);
unsafe impl Send for Event {}
unsafe impl Sync for Event {}
impl Event {
    fn new() -> Option<Event> {
        unsafe { CreateEventW(None, false, false, None) }.ok().map(Event)
    }
}
impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
/// Reports the desktops as long as it is kept.
pub struct Watch(Arc<Event>);
impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(self.0 .0);
        }
    }
}
/// Tells at once which there are, and again after every change. Sleeps in between.
pub fn watch(post: Post<Desks>) -> Option<Watch> {
    let stop = Arc::new(Event::new()?);
    let watch = Watch(stop.clone());
    util::thread("desks", move || unsafe {
        let session = (!util::win11()).then(session_path).flatten();
        let mut keys = vec![];
        let mut handles = vec![stop.0];
        let mut events = vec![];
        for path in Some(PLACE).into_iter().chain(session.as_deref()) {
            let Some(event) = Event::new() else { continue };
            let mut key = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), None, KEY_NOTIFY, &mut key).is_ok() {
                keys.push(key);
                handles.push(event.0);
                events.push(event);
            }
        }
        let mut last = None;
        let mut fired = None;
        loop {
            // Each registration is one-shot. Rearm only the key that fired before reading both.
            let armed = keys
                .iter()
                .enumerate()
                .all(|(i, key)| fired.is_some_and(|n| n != i) || RegNotifyChangeKeyValue(*key, true, REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET, Some(events[i].0), true).is_ok());
            let now = read(session.as_deref());
            if last.as_ref() != Some(&now) {
                last = Some(now.clone());
                post(now);
            }
            if !armed || keys.is_empty() {
                break;
            }
            let result = WaitForMultipleObjects(&handles, false, INFINITE);
            if result == WAIT_OBJECT_0 || result.0 as usize >= handles.len() {
                break;
            }
            fired = Some(result.0 as usize - 1);
        }
        for key in keys {
            let _ = RegCloseKey(key);
        }
    });
    Some(watch)
}

/// So many further to the right, or to the left if it is less than 0. `false` if Windows does not take it.
pub fn go(by: isize) -> bool {
    let step = move || shortcut(&[VK_LCONTROL, VK_LWIN], if by > 0 { VK_RIGHT } else { VK_LEFT });
    if by == 0 || !step() {
        return by == 0;
    }
    if by.abs() > 1 {
        util::thread("desk", move || {
            for _ in 1..by.abs() {
                // One after the other, so that Windows gets to see each of them.
                std::thread::sleep(Duration::from_millis(30));
                step();
            }
        });
    }
    true
}
pub fn add() -> bool {
    shortcut(&[VK_LCONTROL, VK_LWIN], VK_D)
}
/// Close the one that is shown. Its windows move to the one next to it.
pub fn close() -> bool {
    shortcut(&[VK_LCONTROL, VK_LWIN], VK_F4)
}
pub fn task_view() -> bool {
    shortcut(&[VK_LWIN], VK_TAB)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktops_as_windows_writes_them_down() {
        let one = [0xE9, 0x7D, 0xC4, 0x1E, 0xD0, 0x7F, 0x08, 0x49, 0xBB, 0x01, 0x0D, 0x64, 0xAB, 0x0A, 0xFC, 0x7A];
        let two = [0x40, 0x21, 0x34, 0xC8, 0xF0, 0x4C, 0xD0, 0x47, 0xA2, 0xB2, 0x6C, 0xA1, 0x17, 0x0E, 0xB8, 0x86];
        let name = |id: &str| if id.starts_with("{C8") { "Work".to_string() } else { String::new() };
        // Something half written at the end does no harm.
        let d = sort_out(&[&one[..], &two, &[0xAA, 0xBB]].concat(), &two, name);
        assert_eq!(d.all[0], Desk { id: "{1EC47DE9-7FD0-4908-BB01-0D64AB0AFC7A}".into(), name: String::new() });
        assert_eq!(d.all[1], Desk { id: "{C8342140-4CF0-47D0-A2B2-6CA1170EB886}".into(), name: "Work".into() });
        assert_eq!((d.all.len(), d.shown), (2, 1));
        assert_eq!(sort_out(&one, &[], name).shown, 0);
        assert_eq!(sort_out(&[], &two, name), Desks::default(), "nobody has made a second one yet");
    }
    #[test]
    fn session_desktop_takes_precedence() {
        let ids = [[1; 16], [2; 16]].concat();
        assert_eq!(current(&ids, &[2; 16], &[1; 16]), &[2; 16]);
        assert_eq!(current(&ids, &[3; 16], &[1; 16]), &[1; 16]);
    }
    #[test]
    fn watching_ends_when_nobody_cares() {
        let (tx, rx) = std::sync::mpsc::channel();
        let tx = std::sync::Mutex::new(tx);
        let w = watch(Arc::new(move |d: Desks| _ = tx.lock().unwrap().send(d))).unwrap();
        assert!(!rx.recv_timeout(Duration::from_secs(5)).unwrap().all.is_empty());
        drop(w);
        let end = loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(_) => {}
                Err(e) => break e,
            }
        };
        assert_eq!(end, std::sync::mpsc::RecvTimeoutError::Disconnected);
    }
}
