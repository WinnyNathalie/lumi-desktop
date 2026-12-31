use super::*;
use std::{
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
    sync::atomic::{AtomicU64, Ordering},
};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Storage::FileSystem::*,
        System::{Power::*, SystemInformation::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
static PLAY: AtomicU64 = AtomicU64::new(0);
static ENABLE: AtomicU64 = AtomicU64::new(0);
fn media(stop: std::sync::mpsc::Receiver<()>) {
    // Dedicated MTA. Drop each current session before the next sample.
    unsafe {
        use windows::Win32::System::WinRT::*;
        if RoInitialize(RO_INIT_MULTITHREADED).is_err() {
            return;
        }
    }
    let mut mgr = None;
    loop {
        if ENABLE.load(Ordering::Relaxed) == 1 {
            if mgr.is_none() {
                mgr = Manager::RequestAsync().and_then(|a| a.get()).ok()
            }
            if let Some(ref m) = mgr {
                if m.GetCurrentSession()
                    .and_then(|s| s.GetPlaybackInfo())
                    .and_then(|p| p.PlaybackStatus())
                    .ok()
                    == Some(Status::Playing)
                {
                    PLAY.store(unsafe { GetTickCount64() } + 3500, Ordering::Relaxed)
                } else {
                    PLAY.store(0, Ordering::Relaxed)
                }
            }
        } else {
            mgr = None;
            PLAY.store(0, Ordering::Relaxed)
        }
        if !matches!(
            stop.recv_timeout(std::time::Duration::from_secs(2)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ) {
            drop(mgr);
            unsafe { windows::Win32::System::WinRT::RoUninitialize() };
            return;
        }
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn path() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("Lumi")
        .join("v4.txt")
}
fn save(c: [i32; 8]) {
    let p = path();
    let tmp = p.with_extension("tmp");
    let _ = fs::create_dir_all(p.parent().unwrap());
    if fs::write(&tmp, c.map(|x| x.to_string()).join(" ")).is_ok() {
        unsafe {
            MoveFileExW(
                wide(&tmp.to_string_lossy()).as_ptr(),
                wide(&p.to_string_lossy()).as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            );
        }
    }
}
unsafe fn cursor() -> POINT {
    let mut p = zeroed();
    GetCursorPos(&mut p);
    p
}
unsafe fn monitor(p: POINT) -> (RECT, RECT, i32) {
    let h = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
    let mut m: MONITORINFO = zeroed();
    m.cbSize = size_of::<MONITORINFO>() as _;
    GetMonitorInfoW(h, &mut m);
    let (mut x, mut y) = (96, 96);
    GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    (m.rcWork, m.rcMonitor, x as i32)
}
unsafe fn full(r: RECT, h: HWND) -> bool {
    let f = GetForegroundWindow();
    if f.is_null() || h == f || f == GetShellWindow() {
        return false;
    }
    let mut c = [0; 80];
    let n = GetClassNameW(f, c.as_mut_ptr(), 80);
    if matches!(
        String::from_utf16_lossy(&c[..n as usize]).as_str(),
        "WorkerW" | "Progman" | "Shell_TrayWnd"
    ) {
        return false;
    }
    let mut b: RECT = zeroed();
    GetWindowRect(f, &mut b) != 0
        && b.left <= r.left
        && b.right >= r.right
        && b.top <= r.top
        && b.bottom >= r.bottom
        && (GetWindowLongW(f, GWL_STYLE) as u32 & WS_CAPTION != WS_CAPTION || IsZoomed(f) == 0)
}
// The selected bitmap is restored before deletion. ULW copies the pixels synchronously.
unsafe fn draw(h: HWND, p: POINT, n: i32, b: &[u8]) -> bool {
    let dc = CreateCompatibleDC(null_mut());
    if dc.is_null() {
        return false;
    }
    let mut info: BITMAPINFO = zeroed();
    let a = &mut info.bmiHeader;
    a.biSize = size_of::<BITMAPINFOHEADER>() as _;
    a.biWidth = n;
    a.biHeight = -n;
    a.biPlanes = 1;
    a.biBitCount = 32;
    let mut buf = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut buf, null_mut(), 0);
    if bmp.is_null() {
        DeleteDC(dc);
        return false;
    }
    let old = SelectObject(dc, bmp);
    std::ptr::copy_nonoverlapping(b.as_ptr(), buf.cast(), b.len());
    let ok = UpdateLayeredWindow(
        h,
        null_mut(),
        &p,
        &SIZE { cx: n, cy: n },
        dc,
        &POINT { x: 0, y: 0 },
        0,
        &BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        },
        ULW_ALPHA,
    );
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    ok != 0
}
use crate::events::{OPEN_MENU, TRAY};
const RESTORE: u32 = WM_APP + 2;
unsafe fn tray(h: HWND, icon: HICON, cmd: u32, msg: &str) {
    let mut t: NOTIFYICONDATAW = zeroed();
    t.cbSize = size_of::<NOTIFYICONDATAW>() as _;
    t.hWnd = h;
    t.uID = 1;
    t.hIcon = icon;
    t.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    t.uCallbackMessage = TRAY;
    t.szTip[..5].copy_from_slice(&wide("Lumi"));
    if !msg.is_empty() {
        t.uFlags |= NIF_INFO;
        t.dwInfoFlags = NIIF_NOSOUND;
        let a = wide(msg);
        t.szInfo[..a.len()].copy_from_slice(&a)
    }
    Shell_NotifyIconW(cmd, &t);
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        TRAY => {
            if events::menu_event(m, l as u32) {
                PostMessageW(h, OPEN_MENU, 0, 0);
            }
            return 0;
        }
        OPEN_MENU | RESTORE => {
            return 0;
        }
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as _,
        WM_CAPTURECHANGED | WM_DPICHANGED | WM_DISPLAYCHANGE | WM_POWERBROADCAST
        | WM_SETTINGCHANGE => {
            PostMessageW(h, WM_APP + 3, m as _, 0);
            return 0;
        }
        WM_CLOSE => {
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    if m >= 0xc000 && m == RegisterWindowMessageW(w!("TaskbarCreated")) {
        PostMessageW(h, WM_APP + 4, 0, 0);
    }
    DefWindowProcW(h, m, w, l)
}
unsafe fn add(menu: HMENU, id: usize, label: &str, on: bool) {
    AppendMenuW(
        menu,
        if on { MF_CHECKED } else { MF_STRING },
        id,
        wide(label).as_ptr(),
    );
}
unsafe fn group(menu: HMENU, title: &str, first: usize, labels: &[&str], current: usize) {
    let sub = CreatePopupMenu();
    for (i, s) in labels.iter().enumerate() {
        add(sub, i + first, s, i == current)
    }
    AppendMenuW(menu, MF_POPUP, sub as _, wide(title).as_ptr());
}
// EnumDisplayMonitors calls synchronously. The Vec lives until it returns.
unsafe extern "system" fn collect(_: HMONITOR, _: HDC, r: *mut RECT, data: LPARAM) -> BOOL {
    if !r.is_null() {
        (*(data as *mut Vec<POINT>)).push(POINT {
            x: ((*r).left + (*r).right) / 2,
            y: ((*r).top + (*r).bottom) / 2,
        })
    }
    1
}
unsafe fn screens() -> Vec<POINT> {
    let mut v: Vec<POINT> = Vec::new();
    EnumDisplayMonitors(
        null_mut(),
        null(),
        Some(collect),
        (&mut v as *mut Vec<POINT>) as isize,
    );
    v.sort_by_key(|p| (p.x, p.y));
    v
}
const STARTUP_KEY: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const STARTUP_NAME: *const u16 = w!("Winny.Lumi");

unsafe fn startup_registered() -> Result<bool, u32> {
    use windows_sys::Win32::System::Registry::*;
    let mut bytes = 0;
    match RegGetValueW(
        HKEY_CURRENT_USER,
        STARTUP_KEY,
        STARTUP_NAME,
        RRF_RT_ANY,
        null_mut(),
        null_mut(),
        &mut bytes,
    ) {
        ERROR_SUCCESS => Ok(true),
        ERROR_FILE_NOT_FOUND => Ok(false),
        error => Err(error),
    }
}

unsafe fn toggle_startup() -> Result<(), u32> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::*;
    let status = if startup_registered()? {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, STARTUP_KEY, STARTUP_NAME)
    } else {
        let exe = std::env::current_exe().map_err(|_| ERROR_FILE_NOT_FOUND)?;
        let command: Vec<u16> = [34]
            .into_iter()
            .chain(exe.as_os_str().encode_wide())
            .chain([34, 0])
            .collect();
        // The Run key accepts command lines up to 260 characters.
        if command.len() > 260 {
            return Err(ERROR_FILENAME_EXCED_RANGE);
        }
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            STARTUP_KEY,
            STARTUP_NAME,
            REG_SZ,
            command.as_ptr().cast(),
            (command.len() * size_of::<u16>()) as u32,
        )
    };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(status)
    }
}

unsafe fn menu(h: HWND, c: [i32; 8], s: &State, now: u64) -> i32 {
    let m = CreatePopupMenu();
    add(
        m,
        1,
        if s.hidden {
            "Tampilkan Lumi"
        } else {
            "Sembunyikan Lumi"
        },
        false,
    );
    group(
        m,
        "Ukuran",
        10,
        &["48", "64", "96"],
        [48, 64, 96].iter().position(|&v| v == c[1]).unwrap(),
    );
    group(
        m,
        "Mode",
        20,
        &["Pintar", "Tetap", "Taskbar", "Jelajah"],
        c[2] as _,
    );
    group(m, "Musik", 30, &["Otomatis", "Manual", "Mati"], c[3] as _);
    group(
        m,
        "Pengingat minum",
        40,
        &["Mati", "30 menit", "60 menit", "90 menit"],
        (c[4] / 30) as _,
    );
    group(m, "Fokus", 50, &["25 menit", "45 menit", "60 menit"], 99);
    if s.focus > now {
        add(
            m,
            53,
            &format!("Batalkan fokus ({} menit)", (s.focus - now).div_ceil(60000)),
            false,
        );
    }
    add(m, 60, "Kurangi gerakan", c[5] != 0);
    add(m, 61, "Beri biskuit", false);
    add(m, 62, "Minum", false);
    group(
        m,
        "Pratinjau",
        70,
        &[
            "Diam",
            "Jalan",
            "Lari",
            "Tidur sampai diklik",
            "Musik",
            "Mengetik",
            "Makan",
            "Minum",
            "Cemberut",
            "Senang",
            "Diangkat",
            "Melambai",
        ],
        99,
    );
    let sub = CreatePopupMenu();
    for (j, p) in screens().iter().enumerate() {
        let (_, r, dpi) = monitor(*p);
        add(
            sub,
            100 + j,
            &format!(
                "{}   {}×{}   {}%",
                j + 1,
                r.right - r.left,
                r.bottom - r.top,
                (dpi * 100 + 48) / 96
            ),
            false,
        )
    }
    AppendMenuW(m, MF_POPUP, sub as _, w!("Monitor (kiri ke kanan)"));
    add(m, 64, "Reset posisi", false);
    add(m, 66, "Ketuk tempo musik", false);
    add(m, 67, "Tempo 96 BPM", false);
    add(
        m,
        68,
        "Mulai bersama Windows",
        startup_registered().unwrap_or(false),
    );
    add(m, 65, "Keluar", false);
    let p = cursor();
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, h, null());
    DestroyMenu(m);
    id
}
pub fn start() {
    unsafe { run() }
}
unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let class = w!("Winny.Lumi.4");
    let mutex = CreateMutexW(null(), 0, w!("Local\\Winny.Lumi.4"));
    if GetLastError() == ERROR_ALREADY_EXISTS {
        let old = FindWindowW(class, null());
        if !old.is_null() {
            PostMessageW(old, RESTORE, 0, 0);
        }
        return;
    }
    let mut wc: WNDCLASSW = zeroed();
    wc.lpszClassName = class;
    wc.lpfnWndProc = Some(proc);
    wc.hCursor = LoadCursorW(null_mut(), IDC_HAND);
    wc.hInstance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
    if RegisterClassW(&wc) == 0 {
        return;
    }
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class,
        w!("Lumi"),
        WS_POPUP,
        0,
        0,
        64,
        64,
        null_mut(),
        null_mut(),
        wc.hInstance,
        null(),
    );
    if h.is_null() {
        return;
    }
    let mut icon = LoadImageW(
        wc.hInstance,
        std::ptr::without_provenance::<u16>(1),
        IMAGE_ICON,
        32,
        32,
        0,
    );
    if icon.is_null() {
        icon = CreateIcon(
            wc.hInstance,
            32,
            32,
            1,
            32,
            [0u8; 128].as_ptr(),
            scale(0, 32, false).as_ptr(),
        );
    }
    tray(h, icon, NIM_ADD, "");
    let mut c = fs::read_to_string(path())
        .ok()
        .and_then(|s| settings(&s))
        .unwrap_or_else(|| {
            let (r, _, dpi) = monitor(POINT { x: 0, y: 0 });
            [
                4,
                64,
                0,
                0,
                0,
                0,
                r.right - 180 * dpi / 96,
                r.bottom - 64 * dpi / 96,
            ]
        });
    let mut p = POINT { x: c[6], y: c[7] };
    let now = GetTickCount64();
    let mut s = State {
        action: Some((11, now + duration(11))),
        ..Default::default()
    };
    let mut due = now + c[4] as u64 * 60000;
    let (mut last, mut since, mut prev, mut shown) = (now, now, 99, false);
    let (mut down, mut dx, mut dy, mut start, mut clicks, mut cool) =
        (None::<POINT>, 0, 0, 0, Vec::<u64>::new(), 0);
    let (mut goal, mut pause, mut frac, mut seed) =
        (None::<POINT>, 0, (0.0f64, 0.0f64), now as u32);
    let mut cache = std::collections::HashMap::new();
    let mut key = (999, 0, false, 0, false);
    let mut fall = ground::Fall::default();
    let mut companion = rhythm::Companion::default();
    let mut smart = rhythm::Smart::new(seed);
    let mut landing = ground::Landing::default();
    let mut attention = rhythm::Attention::default();
    let mut left = false;
    let mut dirty = false;
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || media(rx));
    let mut taps = Vec::new();
    let mut beat = 625;
    let mut drag_frame = 30;
    let mut drag_time = 0;
    let mut speed = 0.0f64;
    let mut running = false;
    let mut pending = false;

    let mut placed = None;
    let mut last_motion = 0;
    let mut msg: MSG = zeroed();
    loop {
        let now = GetTickCount64();
        let mut released = false;
        let mut clicked = false;
        let dt = (now - last).min(90);
        last = now;
        let mouse = cursor();
        let m = msg.message;
        match m {
            RESTORE => {
                s.hidden = false;
                tray(h, icon, NIM_MODIFY, "");
            }
            WM_LBUTTONDOWN => {
                s.touch(now);
                SetCapture(h);
                down = Some(mouse);
                dx = mouse.x - p.x;
                dy = mouse.y - p.y;
                start = now;
            }
            WM_MOUSEMOVE if down.is_some() => {
                let q = down.unwrap();
                if mouse.x - dx != p.x {
                    drag_frame = if mouse.x - dx > p.x { 32 } else { 31 };
                    drag_time = now;
                }
                if (mouse.x - q.x).abs() >= GetSystemMetrics(SM_CXDRAG)
                    || (mouse.y - q.y).abs() >= GetSystemMetrics(SM_CYDRAG)
                {
                    if s.awakening(now).is_some() {
                        s.action = None;
                        s.wake_until = 0;
                    }
                    s.drag = true;
                    s.preview = None
                }
                if s.drag {
                    p = POINT {
                        x: mouse.x - dx,
                        y: mouse.y - dy,
                    };
                    goal = None
                }
            }
            WM_LBUTTONUP if down.is_some() => {
                down = None;
                ReleaseCapture();
                if s.drag {
                    released = true;
                    p.y = mouse.y - dy;
                    p.x = mouse.x - dx;
                    dirty = true;
                    clicks.retain(|t| now - *t < 10000);
                    if now - start < 1600 && now >= cool {
                        clicks.push(now)
                    }
                    if clicks.len() >= 3 {
                        s.action = Some((8, now + 1500));
                        cool = now + 30000;
                        clicks.clear()
                    }
                } else {
                    clicked = true
                }
                s.drag = false;
            }
            _ if m == WM_APP + 3 => {
                if msg.wParam == WM_CAPTURECHANGED as usize {
                    down = None;
                    s.drag = false
                }
                goal = None;
                key.0 = 999;
            }
            _ if m == WM_APP + 4 => tray(h, icon, NIM_ADD, ""),
            WM_RBUTTONUP | OPEN_MENU | TRAY => {
                // The outer loop arms a fresh deadline on either menu exit path.
                KillTimer(h, 1);
                let id = menu(h, c, &s, now);
                if id == 0 {
                    msg = zeroed();
                    continue;
                }
                let at = GetTickCount64();
                match id {
                    1 => s.hidden = !s.hidden,
                    10..=12 => c[1] = [48, 64, 96][(id - 10) as usize],
                    20..=23 => c[2] = id - 20,
                    30..=32 => c[3] = id - 30,
                    40..=43 => {
                        c[4] = (id - 40) * 30;
                        due = at + c[4] as u64 * 60000
                    }
                    50..=52 => s.focus = at + [25, 45, 60][(id - 50) as usize] * 60000,
                    53 => s.focus = 0,
                    60 => c[5] ^= 1,
                    61 | 62 => {
                        let i = (id - 55) as usize;
                        s.action = Some((i, at + duration(i)));
                        since = at
                    }
                    64 | 100..=199 => {
                        let (r, _, d) = monitor(if id >= 100 {
                            *screens().get((id - 100) as usize).unwrap_or(&p)
                        } else {
                            POINT { x: 0, y: 0 }
                        });
                        p.x = r.right - 180 * d / 96;
                        p.y = r.bottom - c[1] * d / 96;
                    }
                    65 => break,
                    68 => {
                        if let Err(code) = toggle_startup() {
                            MessageBoxW(
                                h,
                                wide(&format!(
                                    "Pengaturan mulai otomatis gagal. Kode Windows {code}."
                                ))
                                .as_ptr(),
                                w!("Lumi"),
                                MB_OK | MB_ICONWARNING | MB_TOPMOST,
                            );
                        }
                    }

                    66 => {
                        beat = tap(&mut taps, at);
                        prev = 99
                    }
                    67 => {
                        beat = 625;
                        taps.clear();
                        prev = 99
                    }
                    70..=81 => {
                        let i = (id - 70) as usize;
                        s.preview_clip(i, at);
                        s.hidden = false;
                        prev = 99;
                    }
                    _ => {}
                }
                goal = None;
                dirty = true;
                msg = zeroed();
                continue;
            }
            _ => {}
        }
        let (r, screen, dpi) = monitor(if s.drag || released {
            mouse
        } else {
            POINT {
                x: p.x + key.1 / 2,
                y: p.y + key.1 / 2,
            }
        });
        let n = c[1] * dpi / 96;
        if !s.drag {
            p.x = bound(p.x, r.left, r.right, n);
        }
        if released {
            fall.release(now, bound(p.y, r.top, r.bottom, n), r.bottom - n, n, dpi);
        }
        p.y = ground::y(r.bottom, n, s.drag, p.y);
        if dirty {
            c[6] = p.x;
            c[7] = p.y;
            save(c);
            dirty = false
        }
        let mut input: LASTINPUTINFO = zeroed();
        input.cbSize = size_of::<LASTINPUTINFO>() as _;
        if GetLastInputInfo(&mut input) != 0 {
            s.idle = (now as u32).wrapping_sub(input.dwTime)
        }
        s.full = full(screen, h);
        ENABLE.store((c[3] == 0) as u64, Ordering::Relaxed);
        s.music = playing(c[3], PLAY.load(Ordering::Relaxed), now);
        pending |= s.finish(now);
        if pending && !s.full && !s.hidden && !s.drag {
            pending = false;
            tray(h, icon, NIM_MODIFY, "Fokus selesai. Waktunya istirahat.");
            s.action = Some((9, now + duration(9)))
        }
        if c[4] > 0 && now >= due {
            due = now + c[4] as u64 * 60000;
            if !s.hidden && !s.full && s.focus == 0 && !s.drag {
                s.action = Some((7, now + 5000))
            }
        }
        let mut power: SYSTEM_POWER_STATUS = zeroed();
        GetSystemPowerStatus(&mut power);
        let quiet = c[5] == 1 || power.SystemStatusFlag == 1;
        s.walking = false;
        let airborne = fall.tick(
            now,
            r.bottom - n,
            quiet
                || s.hidden
                || s.full
                || s.drag
                || down.is_some()
                || s.preview.is_some_and(|a| a.1 > now),
        );
        let mut wait = 1000;
        let edge = r.bottom - n;
        let available = s.focus <= now
            && !s.hidden
            && !s.full
            && !s.drag
            && s.preview.is_none_or(|p| p.1 <= now)
            && s.action.is_none_or(|p| p.1 <= now);
        let back = companion.welcome(
            s.idle,
            available && !quiet && !s.music && down.is_none() && !clicked && c[2] == 0,
        );
        if clicked && available && !quiet {
            s.action = Some(companion.click(now));
            prev = 99;
        } else if back {
            s.action = Some((11, now + duration(11)));
            prev = 99;
        }
        let work = c[2] == 0 && s.idle < 60000;
        let old_target = smart.target;
        let safe = |to| rhythm::clear_path(p.x, to, p.y, n, (mouse.x, mouse.y));
        let active = airborne.is_none()
            && rhythm::allowed(&s, now, c[2], quiet, down.is_some())
            && p.y == edge;
        let near = !safe(p.x);
        let far = (mouse.x - p.x - n / 2).abs() > 2 * n || (mouse.y - p.y - n / 2).abs() > 2 * n;
        let look = attention.tick(now, active, near, far);
        let mut gesture = look.or(smart.tick(
            now,
            active && !near && look.is_none(),
            p.x,
            (r.left, r.right - n),
            n,
        ));
        if smart.target.is_some_and(|x| !safe(x)) {
            smart.tick(now, false, p.x, (r.left, r.right - n), n);
            gesture = None;
        }
        if old_target.is_some() && smart.target.is_none() {
            goal = None;
            frac = (0., 0.);
        }

        let looking = smart.looking(now, p.x);
        if !looking
            && !quiet
            && airborne.is_none()
            && down.is_none()
            && s.clip(now) == Some(0)
            && s.action.is_none_or(|a| a.1 <= now)
            && s.preview.is_none_or(|p| p.1 <= now)
        {
            let roam = c[2] == 3 || (c[2] == 0 && may_roam(s.idle));
            if c[2] == 0 && !roam {
                goal = smart.target.map(|x| POINT { x, y: edge });
            }
            if (roam || c[2] == 2) && now >= pause && goal.is_none() {
                let mut random = |v: i32| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed % v.max(1) as u32) as i32
                };
                let distance = if c[2] == 3 {
                    (9 * n) + random(7 * n)
                } else {
                    (6 * n) + random(5 * n)
                };
                let x =
                    ground::destination(p.x, r.left, r.right - n, distance, random(1024) >= 512);
                let y = edge;
                running = c[2] == 3 && seed % 5 == 0 && (x - p.x).abs() > 2 * n;
                goal = Some(POINT { x, y })
            }
            if let Some(q) = goal {
                let x = (q.x - p.x) as f64;
                let y = 0.0_f64;
                let dist = x.hypot(y);
                if dist < 3.0
                    || ((mouse.x - p.x - n / 2).abs() < n && (mouse.y - p.y - n / 2).abs() < n)
                {
                    goal = None;
                    pause = now + 900 + (seed % 1700) as u64;
                    frac = (0., 0.);
                } else {
                    let cap = if running && c[2] == 3 { 0.112 } else { 0.048 };
                    speed = (speed + dt as f64 * 0.0006)
                        .min(cap)
                        .min((dist * 0.0012).sqrt());
                    let step = (dt as f64 * speed * dpi as f64 / 96.).min(dist);
                    frac.0 += step * x / dist;
                    frac.1 += step * y / dist;
                    p.x += frac.0 as i32;
                    p.y += frac.1 as i32;
                    frac = (frac.0.fract(), frac.1.fract());
                    left = x < 0.;
                    s.walking = true;
                    wait = 40;
                }
            }
        }
        if !s.walking {
            speed = 0.0;
            running = false;
        }
        let rest = landing.stand(
            s.walking,
            !quiet
                && s.clip(now) == Some(0)
                && s.action.is_none_or(|a| a.1 <= now)
                && s.preview.is_none_or(|p| p.1 <= now),
            now,
        );
        if let Some(mut i) = s.clip(now) {
            if s.walking && running && i == 1 {
                i = 2
            }
            if prev != i {
                prev = i;
                since = now
            }
            let t = now.saturating_sub(since);
            let (mut f, mut delay) = frame(i, t);
            if i == 0 && s.action.is_some_and(|(k, d)| k == 0 && d > now) {
                if let Some(pose) = s.awakening(now) {
                    (f, delay) = pose;
                } else {
                    f = companion.face;
                }
            }
            if i == 5 && s.focus > now && s.preview.is_none_or(|p| p.1 <= now) {
                (f, delay) = rhythm::focus(t);
            }
            let mut lean = 0;
            if i == 4 {
                (f, lean, delay) = rhythm::music(t, beat, quiet);
            }
            if i == 0 {
                if let Some((pose, remaining)) = gesture {
                    f = pose;
                    delay = remaining;
                }
            }
            if i == 10 && s.drag {
                f = if now - drag_time < 180 {
                    drag_frame
                } else {
                    30
                };
                delay = 180;
            }
            if i == 0 && s.preview.is_some_and(|p| p.1 > now) && t > 4000 {
                f = 2;
            }
            if !work && i == 0 && t % 35000 < 34300 {
                delay = delay.min(34300 - t % 35000);
            }

            if !work && i == 0 && t % 35000 >= 34300 {
                f = 2;
                delay = delay.min(35000 - t % 35000);
            }
            if !quiet && i == 3 && s.preview.is_none_or(|p| p.1 <= now) && t < 500 {
                f = 36;
                delay = delay.min(500 - t);
            }
            if quiet {
                f = match i {
                    9 | 11 => 1,
                    6 | 7 => f,
                    _ => CLIPS[i][0].0,
                }
            }
            if rest > 0 {
                if rest > 650 {
                    f = 4;
                    delay = rest - 650;
                } else {
                    f = 2;
                    delay = rest;
                }
            }
            if looking && i == 0 {
                f = 4;
                delay = 80;
            }
            let mut squash = false;
            if let Some((y, pose, squished)) = airborne {
                p.y = y;
                f = pose;
                squash = squished;
                lean = 0;
                delay = 24;
            }
            wait = wait.min(delay);
            let k = (
                f,
                n,
                (left && (((i == 1 || i == 2) && s.walking) || rest > 650 || looking))
                    || (!quiet && i == 0 && f == 2 && look.is_some() && mouse.x < p.x + n / 2),
                lean,
                squash,
            );
            if k != key || !shown {
                if n != key.1 {
                    cache.clear()
                }
                let b = cache.entry(k).or_insert_with(|| {
                    let pixels = ground::margin(
                        rhythm::sway(scale(f, n as usize, k.2), n as usize, lean),
                        n as usize,
                    );
                    if squash {
                        ground::compress(pixels, n as usize)
                    } else {
                        pixels
                    }
                });
                if draw(h, p, n, b) {
                    placed = Some((p.x, p.y));
                    key = k;
                    if !shown {
                        ShowWindow(h, SW_SHOWNOACTIVATE);
                        shown = true
                    }
                }
            } else if events::move_needed(placed, p.x, p.y)
                && SetWindowPos(
                    h,
                    null_mut(),
                    p.x,
                    p.y,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                ) != 0
            {
                placed = Some((p.x, p.y));
            }
        } else if shown {
            ShowWindow(h, SW_HIDE);
            shown = false;
            prev = 99;
        }
        for end in [
            s.focus,
            s.action.map_or(0, |a| a.1),
            s.preview.map_or(0, |a| a.1),
        ] {
            if end > now {
                wait = wait.min(end - now)
            }
        }
        SetTimer(h, 1, wait.max(10) as u32, None);
        loop {
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                msg.message = WM_QUIT;
                break;
            }
            if msg.hwnd == h {
                if msg.message == TRAY && !events::menu_event(TRAY, msg.lParam as u32) {
                    continue;
                }
                if msg.message == WM_MOUSEMOVE {
                    let tick = GetTickCount64();
                    if !events::accept_motion(down.is_some(), tick, last_motion) {
                        continue;
                    }
                    last_motion = tick;
                }
            }
            if msg.hwnd == h
                && matches!(
                    msg.message,
                    WM_TIMER | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE | WM_RBUTTONUP | WM_APP
                        ..=OPEN_MENU
                )
            {
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if msg.message == WM_QUIT {
            break;
        }
    }
    KillTimer(h, 1);
    tray(h, icon, NIM_DELETE, "");
    DestroyIcon(icon);
    DestroyWindow(h);
    CloseHandle(mutex);
    let _ = tx.send(());
    for _ in 0..20 {
        if worker.is_finished() {
            let _ = worker.join();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10))
    }
}
