use super::{Bounds, Callback, WindowInfo, INPUT_MARKER};
use std::{
    ffi::c_void,
    mem, ptr,
    sync::{
        atomic::{AtomicU8, Ordering},
        OnceLock,
    },
};

type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct Message {
    window: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: Point,
    private: u32,
}
#[repr(C)]
struct KeyboardEvent {
    key: u32,
    scan: u32,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
struct MouseEvent {
    point: Point,
    data: u32,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
struct LastInput {
    size: u32,
    tick: u32,
}
#[link(name = "user32")]
extern "system" {
    fn GetLastInputInfo(info: *mut LastInput) -> i32;
    fn EnumWindows(
        callback: unsafe extern "system" fn(Handle, isize) -> i32,
        parameter: isize,
    ) -> i32;
    fn IsWindowVisible(window: Handle) -> i32;
    fn IsWindow(window: Handle) -> i32;
    fn IsIconic(window: Handle) -> i32;
    fn GetWindowTextW(window: Handle, text: *mut u16, capacity: i32) -> i32;
    fn GetWindowThreadProcessId(window: Handle, pid: *mut u32) -> u32;
    fn GetForegroundWindow() -> Handle;
    fn GetAsyncKeyState(key: i32) -> i16;
    fn SetForegroundWindow(window: Handle) -> i32;
    fn BringWindowToTop(window: Handle) -> i32;
    fn AttachThreadInput(from: u32, to: u32, attach: i32) -> i32;
    fn ShowWindow(window: Handle, command: i32) -> i32;
    fn GetClientRect(window: Handle, rect: *mut Rect) -> i32;
    fn ClientToScreen(window: Handle, point: *mut Point) -> i32;
    fn SetWindowsHookExW(
        kind: i32,
        callback: unsafe extern "system" fn(i32, usize, isize) -> isize,
        module: Handle,
        thread: u32,
    ) -> Handle;
    fn UnhookWindowsHookEx(hook: Handle) -> i32;
    fn CallNextHookEx(hook: Handle, code: i32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(message: *mut Message, window: Handle, minimum: u32, maximum: u32) -> i32;
}

pub fn last_input_tick() -> Result<u32, String> {
    let mut info = LastInput {
        size: std::mem::size_of::<LastInput>() as u32,
        tick: 0,
    };
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return Err(format!(
            "Cannot inspect physical input: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(info.tick)
}
#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn QueryFullProcessImageNameW(
        process: Handle,
        flags: u32,
        name: *mut u16,
        length: *mut u32,
    ) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetCurrentThreadId() -> u32;
}

unsafe extern "system" fn collect(window: Handle, parameter: isize) -> i32 {
    if IsWindowVisible(window) == 0 {
        return 1;
    }
    let mut title = [0u16; 1024];
    let length = GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32);
    if length <= 0 {
        return 1;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(window, &mut pid);
    let process = OpenProcess(0x1000, 0, pid);
    let mut application = String::new();
    if !process.is_null() {
        let mut name = [0u16; 32768];
        let mut size = name.len() as u32;
        if QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut size) != 0 {
            let path = String::from_utf16_lossy(&name[..size as usize]);
            application = path.rsplit(['\\', '/']).next().unwrap_or(&path).to_owned();
        }
        CloseHandle(process);
    }
    // EnumWindows calls synchronously while this exclusively borrowed vector lives.
    let windows = &mut *(parameter as *mut Vec<WindowInfo>);
    windows.push(WindowInfo {
        id: window as usize as u64,
        process_id: pid,
        title: String::from_utf16_lossy(&title[..length as usize]),
        application,
    });
    1
}

pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
    let mut windows = Vec::<WindowInfo>::new();
    if unsafe { EnumWindows(collect, &mut windows as *mut _ as isize) } == 0 {
        return Err(format!(
            "Cannot enumerate windows: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(windows)
}
pub fn foreground_window() -> Option<u64> {
    let window = unsafe { GetForegroundWindow() };
    (!window.is_null()).then_some(window as usize as u64)
}
pub fn pointer_button_down() -> bool {
    [1, 2, 4, 5, 6]
        .iter()
        .any(|key| unsafe { GetAsyncKeyState(*key) < 0 })
}
pub fn focus_window(id: u64) -> Result<(), String> {
    let window = id as usize as Handle;
    let input_tick = last_input_tick()?;
    unsafe {
        if IsWindow(window) == 0 {
            return Err("Selected window is closed".into());
        }
        if GetForegroundWindow() == window {
            return Ok(());
        }
        if (1..256).any(|key| GetAsyncKeyState(key) < 0) {
            return Err("Window switching was interrupted by a held key or mouse button".into());
        }
        if IsIconic(window) != 0 {
            ShowWindow(window, 9);
        }
        if SetForegroundWindow(window) != 0 {
            return Ok(());
        }
        let current = GetCurrentThreadId();
        let foreground = GetWindowThreadProcessId(GetForegroundWindow(), ptr::null_mut());
        let target = GetWindowThreadProcessId(window, ptr::null_mut());
        let foreground_attached = foreground != 0
            && foreground != current
            && AttachThreadInput(current, foreground, 1) != 0;
        let target_attached = target != 0
            && target != current
            && target != foreground
            && AttachThreadInput(current, target, 1) != 0;
        let unchanged = last_input_tick().is_ok_and(|tick| tick == input_tick);
        if unchanged {
            BringWindowToTop(window);
            SetForegroundWindow(window);
        }
        if target_attached {
            AttachThreadInput(current, target, 0);
        }
        if foreground_attached {
            AttachThreadInput(current, foreground, 0);
        }
        if !unchanged || GetForegroundWindow() != window {
            return Err(
                "Windows refused to focus the selected window, or user input interrupted switching"
                    .into(),
            );
        }
    }
    Ok(())
}
#[link(name = "user32")]
extern "system" {
    fn GetClassNameW(window: Handle, name: *mut u16, capacity: i32) -> i32;
    fn GetParent(window: Handle) -> Handle;
    fn WindowFromPoint(point: Point) -> Handle;
    fn SystemParametersInfoW(action: u32, parameter: u32, value: *mut c_void, ini: u32) -> i32;
}
#[link(name = "oleacc")]
extern "system" {
    fn AccessibleObjectFromPoint(point: Point, object: *mut Handle, child: *mut Variant) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, model: u32) -> i32;
    fn CoUninitialize();
}
#[link(name = "oleaut32")]
extern "system" {
    fn VariantClear(variant: *mut Variant) -> i32;
}
#[repr(C)]
#[derive(Default)]
struct Variant {
    kind: u16,
    reserved: [u16; 3],
    value: [usize; 2],
}

fn class_name(window: Handle) -> String {
    let mut name = [0u16; 64];
    let length = unsafe { GetClassNameW(window, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..length.max(0) as usize])
}

/// The desktop window when it has the focus, as after Show desktop.
pub fn desktop_foreground() -> Option<u64> {
    let window = unsafe { GetForegroundWindow() };
    (!window.is_null() && matches!(class_name(window).as_str(), "WorkerW" | "Progman"))
        .then_some(window as usize as u64)
}

/// The primary screen without the taskbar.
pub fn desktop_work_area() -> Option<Bounds> {
    let mut rect = Rect::default();
    // SPI_GETWORKAREA
    if unsafe { SystemParametersInfoW(0x30, 0, &mut rect as *mut Rect as *mut c_void, 0) } == 0 {
        return None;
    }
    Some(Bounds {
        x: rect.left,
        y: rect.top,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
    })
}

/// Whether a click at this point lands on empty desktop space: the desktop's
/// icon list itself, not one of its icons.
pub fn desktop_point_is_empty(x: i32, y: i32) -> bool {
    unsafe {
        let window = WindowFromPoint(Point { x, y });
        if window.is_null()
            || class_name(window) != "SysListView32"
            || class_name(GetParent(window)) != "SHELLDLL_DefView"
        {
            return false;
        }
        // COINIT_APARTMENTTHREADED; a thread already in another apartment still works.
        let initialized = CoInitializeEx(ptr::null_mut(), 0x2) >= 0;
        let mut object: Handle = ptr::null_mut();
        let mut child = Variant::default();
        let found = AccessibleObjectFromPoint(Point { x, y }, &mut object, &mut child) >= 0;
        // VT_I4 with CHILDID_SELF names the list; an icon is a child with its own id.
        let empty = found && child.kind == 3 && child.value[0] as u32 == 0;
        VariantClear(&mut child);
        if !object.is_null() {
            // IUnknown::Release, the third entry of the object's vtable.
            let table = *(object as *const *const unsafe extern "system" fn(Handle) -> u32);
            (*table.add(2))(object);
        }
        if initialized {
            CoUninitialize();
        }
        empty
    }
}

pub fn window_bounds(id: u64) -> Option<Bounds> {
    let mut rect = Rect::default();
    let mut point = Point::default();
    unsafe {
        if GetClientRect(id as usize as Handle, &mut rect) == 0
            || ClientToScreen(id as usize as Handle, &mut point) == 0
        {
            return None;
        }
    }
    let bounds = Bounds {
        x: point.x,
        y: point.y,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
    };
    (bounds.width > 0 && bounds.height > 0).then_some(bounds)
}

static CALLBACKS: OnceLock<(Callback, Callback)> = OnceLock::new();
static MODIFIERS: AtomicU8 = AtomicU8::new(0);
unsafe extern "system" fn keyboard(code: i32, wparam: usize, lparam: isize) -> isize {
    if code >= 0 {
        let event = &*(lparam as *const KeyboardEvent);
        if event.flags & 0x10 == 0 && event.extra != INPUT_MARKER {
            let bit = match event.key {
                0x11 | 0xa2 => 1,
                0xa3 => 2,
                0x12 | 0xa4 => 4,
                0xa5 => 8,
                _ => 0,
            };
            if matches!(wparam, 0x100 | 0x104) {
                MODIFIERS.fetch_or(bit, Ordering::Relaxed);
            } else {
                MODIFIERS.fetch_and(!bit, Ordering::Relaxed);
            }
            let modifiers = MODIFIERS.load(Ordering::Relaxed);
            if let Some((input, stop)) = CALLBACKS.get() {
                if event.key == 0x1b
                    && matches!(wparam, 0x100 | 0x104)
                    && modifiers & 3 != 0
                    && modifiers & 12 != 0
                {
                    stop();
                } else {
                    input();
                }
            }
        }
    }
    CallNextHookEx(ptr::null_mut(), code, wparam, lparam)
}
unsafe extern "system" fn mouse(code: i32, wparam: usize, lparam: isize) -> isize {
    if code >= 0 {
        let event = &*(lparam as *const MouseEvent);
        if event.flags & 1 == 0 && event.extra != INPUT_MARKER {
            if let Some((input, _)) = CALLBACKS.get() {
                input();
            }
        }
    }
    CallNextHookEx(ptr::null_mut(), code, wparam, lparam)
}
pub fn start_monitor(on_input: Callback, on_stop: Callback) -> Result<(), String> {
    let _ = CALLBACKS.set((on_input, on_stop));
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("physical-input".into())
        .spawn(move || unsafe {
            let module = GetModuleHandleW(ptr::null());
            let keys = SetWindowsHookExW(13, keyboard, module, 0);
            let pointer = SetWindowsHookExW(14, mouse, module, 0);
            if keys.is_null() || pointer.is_null() {
                let error = format!(
                    "Cannot monitor user input: {}",
                    std::io::Error::last_os_error()
                );
                if !keys.is_null() {
                    UnhookWindowsHookEx(keys);
                }
                if !pointer.is_null() {
                    UnhookWindowsHookEx(pointer);
                }
                let _ = sender.send(Err(error));
                return;
            }
            let _ = sender.send(Ok(()));
            let mut message: Message = mem::zeroed();
            while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {}
            UnhookWindowsHookEx(keys);
            UnhookWindowsHookEx(pointer);
            super::monitor_ended();
            if let Some((_, stop)) = CALLBACKS.get() {
                stop();
            }
        })
        .map_err(|error| error.to_string())?;
    receiver.recv().map_err(|error| error.to_string())?
}
