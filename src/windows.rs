//! Native window, focus-aware controls and the GDI presentation of a 32-bit RGB framebuffer.
use crate::{winaudio::Sound, App, Key, Motion, H, W};
use std::{
    ffi::c_void,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr,
    time::Instant,
};
type Handle = isize;
type WindowProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[derive(Clone, Copy, Default)]
#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Message {
    window: Handle,
    id: u32,
    wp: usize,
    lp: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[repr(C)]
struct WindowClass {
    size: u32,
    style: u32,
    procedure: WindowProc,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu: *const u16,
    name: *const u16,
    small_icon: Handle,
}

#[repr(C)]
struct Paint {
    dc: Handle,
    erase: i32,
    area: Rect,
    restore: i32,
    update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct BitmapHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image_size: u32,
    xppm: i32,
    yppm: i32,
    colors: u32,
    important: u32,
}

#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: Rect,
    work: Rect,
    flags: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        menu: Handle,
        inst: Handle,
        data: *mut c_void,
    ) -> Handle;
    fn DefWindowProcW(h: Handle, m: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(h: Handle) -> i32;
    fn ShowWindow(h: Handle, how: i32) -> i32;
    fn UpdateWindow(h: Handle) -> i32;
    fn PostQuitMessage(code: i32);
    fn GetMessageW(message: *mut Message, h: Handle, low: u32, high: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn SetWindowLongPtrW(h: Handle, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(h: Handle, index: i32) -> isize;
    fn SetWindowPos(
        h: Handle,
        after: Handle,
        x: i32,
        y: i32,
        w: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn SetTimer(h: Handle, id: usize, interval: u32, cb: usize) -> usize;
    fn KillTimer(h: Handle, id: usize) -> i32;
    fn InvalidateRect(h: Handle, r: *const Rect, erase: i32) -> i32;
    fn BeginPaint(h: Handle, p: *mut Paint) -> Handle;
    fn EndPaint(h: Handle, p: *const Paint) -> i32;
    fn GetClientRect(h: Handle, r: *mut Rect) -> i32;
    fn GetWindowRect(h: Handle, r: *mut Rect) -> i32;
    fn AdjustWindowRectEx(r: *mut Rect, style: u32, menu: i32, ex: u32) -> i32;
    fn GetDC(h: Handle) -> Handle;
    fn ReleaseDC(h: Handle, d: Handle) -> i32;
    fn LoadCursorW(inst: Handle, resource: *const u16) -> Handle;
    fn LoadIconW(inst: Handle, resource: *const u16) -> Handle;
    fn MonitorFromWindow(h: Handle, flags: u32) -> Handle;
    fn GetMonitorInfoW(m: Handle, info: *mut MonitorInfo) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, area: *mut Rect, options: u32) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn SetCapture(h: Handle) -> Handle;
    fn GetCapture() -> Handle;
    fn ReleaseCapture() -> i32;
    fn IsIconic(h: Handle) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn StretchDIBits(
        d: Handle,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        bits: *const c_void,
        bmi: *const BitmapHeader,
        usage: u32,
        rop: u32,
    ) -> i32;
    fn SetStretchBltMode(d: Handle, mode: i32) -> i32;
    fn PatBlt(d: Handle, x: i32, y: i32, w: i32, h: i32, op: u32) -> i32;
    fn CreateCompatibleDC(d: Handle) -> Handle;
    fn CreateCompatibleBitmap(d: Handle, w: i32, h: i32) -> Handle;
    fn SelectObject(d: Handle, o: Handle) -> Handle;
    fn DeleteObject(o: Handle) -> i32;
    fn DeleteDC(d: Handle) -> i32;
    fn GetPixel(d: Handle, x: i32, y: i32) -> u32;
}

const OVERLAPPED: u32 = 0x00cf_0000;
const USER_DATA: i32 = -21;
const STYLE: i32 = -16;
const TIMER: usize = 1;

#[derive(Default)]
struct Controls {
    w: bool,
    a: bool,
    s: bool,
    d: bool,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    shift: bool,
    drag: Option<(i32, i32)>,
    mx: f32,
    my: f32,
}

impl Controls {
    fn set(&mut self, vk: usize, down: bool) {
        match vk {
            0x57 => self.w = down,
            0x41 => self.a = down,
            0x53 => self.s = down,
            0x44 => self.d = down,
            0x25 => self.left = down,
            0x27 => self.right = down,
            0x26 => self.up = down,
            0x28 => self.down = down,
            0x10 | 0xa0 | 0xa1 => self.shift = down,
            _ => {}
        }
    }
    fn motion(&mut self) -> Motion {
        let f = |yes| if yes { 1.0 } else { 0.0 };
        Motion {
            forward: f(self.w || self.up) - f(self.s || self.down),
            right: f(self.d) - f(self.a),
            turn: f(self.right) - f(self.left),
            mouse_x: std::mem::take(&mut self.mx).clamp(-512., 512.),
            mouse_y: std::mem::take(&mut self.my).clamp(-512., 512.),
            fast: self.shift,
        }
    }
}

struct State {
    app: App,
    input: Controls,
    pixels: Vec<u32>,
    sound: Sound,
    previous: Instant,
    original: Option<Rect>,
    smoke: Option<PathBuf>,
    submitted: bool,
    ticks: u32,
    passed: bool,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn keyboard(vk: usize) -> Option<Key> {
    Some(match vk {
        0x0d => Key::Enter,
        0x20 => Key::Space,
        0x1b => Key::Back,
        0x45 => Key::Interact,
        0x48 => Key::Hint,
        0x09 => Key::Journal,
        0x4d => Key::Mute,
        0x52 => Key::Replay,
        0x25 => Key::Left,
        0x27 => Key::Right,
        0x26 => Key::Up,
        0x28 => Key::Down,
        0x30..=0x39 => Key::Num((vk - 0x30) as u8),
        0x60..=0x69 => Key::Num((vk - 0x60) as u8),
        _ => return None,
    })
}

fn coordinates(p: isize) -> (i32, i32) {
    (p as i16 as i32, (p >> 16) as i16 as i32)
}

unsafe fn blit(dc: Handle, rect: Rect, pixels: &[u32]) -> bool {
    let (cw, ch) = (rect.right - rect.left, rect.bottom - rect.top);
    if cw < 1 || ch < 1 {
        return false;
    }
    let factor = (cw as f64 / W as f64).min(ch as f64 / H as f64);
    let (w, h) = (
        (W as f64 * factor).round().max(1.) as i32,
        (H as f64 * factor).round().max(1.) as i32,
    );
    let (x, y) = ((cw - w) / 2, (ch - h) / 2);
    // Clear any remainder, including odd one-pixel bars from integer rounding.
    if x > 0 {
        PatBlt(dc, 0, 0, x, ch, 0x42);
    }
    if cw > x + w {
        PatBlt(dc, x + w, 0, cw - x - w, ch, 0x42);
    }
    if y > 0 {
        PatBlt(dc, 0, 0, cw, y, 0x42);
    }
    if ch > y + h {
        PatBlt(dc, 0, y + h, cw, ch - y - h, 0x42);
    }
    let info = BitmapHeader {
        size: size_of::<BitmapHeader>() as u32,
        width: W as i32,
        height: -(H as i32),
        planes: 1,
        bits: 32,
        compression: 0,
        image_size: 0,
        xppm: 0,
        yppm: 0,
        colors: 0,
        important: 0,
    };
    SetStretchBltMode(dc, 3);
    StretchDIBits(
        dc,
        x,
        y,
        w,
        h,
        0,
        0,
        W as i32,
        H as i32,
        pixels.as_ptr().cast(),
        &info,
        0,
        0x00cc0020,
    ) > 0
}

unsafe fn offscreen(window: Handle, pixels: &[u32]) -> bool {
    let screen = GetDC(window);
    if screen == 0 {
        return false;
    }
    let dc = CreateCompatibleDC(screen);
    let bitmap = CreateCompatibleBitmap(screen, W as i32, H as i32);
    let mut matched = false;
    if dc != 0 && bitmap != 0 {
        let old = SelectObject(dc, bitmap);
        if old != 0 && old != -1 {
            let frame = Rect {
                left: 0,
                top: 0,
                right: W as i32,
                bottom: H as i32,
            };
            // Choose two differently colored samples at runtime and verify that GDI
            // actually transferred the game's raster, rather than only creating a DC.
            if blit(dc, frame, pixels) {
                let read = |j: usize| {
                    let p = pixels[j] & 0x00ff_ffff;
                    let rgb = ((p & 255u32) << 16) | (p & 0xff00u32) | ((p >> 16) & 255u32);
                    GetPixel(dc, (j % W) as i32, (j / W) as i32) == rgb
                };
                if let Some(other) = pixels
                    .iter()
                    .position(|&p| (p & 0x00ff_ffff) != (pixels[0] & 0x00ff_ffff))
                {
                    matched = read(0) && read(other);
                }
            }
            SelectObject(dc, old);
        }
    }
    if bitmap != 0 {
        DeleteObject(bitmap);
    }
    if dc != 0 {
        DeleteDC(dc);
    }
    ReleaseDC(window, screen);
    matched
}

unsafe fn fullscreen(window: Handle, state: *mut State) {
    let saved = (*state).original.take();
    if let Some(r) = saved {
        SetWindowLongPtrW(window, STYLE, (OVERLAPPED | 0x10000000) as isize);
        SetWindowPos(
            window,
            0,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            0x0034,
        );
        return;
    }
    let mut prior = Rect::default();
    let mut monitor: MonitorInfo = zeroed();
    monitor.size = size_of::<MonitorInfo>() as u32;
    if GetWindowRect(window, &mut prior) != 0
        && GetMonitorInfoW(MonitorFromWindow(window, 2), &mut monitor) != 0
    {
        (*state).original = Some(prior);
        let r = monitor.monitor;
        SetWindowLongPtrW(window, STYLE, 0x9000_0000u32 as isize);
        SetWindowPos(
            window,
            0,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            0x0034,
        );
    }
}

unsafe extern "system" fn procedure(window: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == 0x0002 {
        KillTimer(window, TIMER);
        PostQuitMessage(0);
        return 0;
    }
    if msg == 0x0082 {
        SetWindowLongPtrW(window, USER_DATA, 0);
    }
    if msg == 0x0014 {
        return 1;
    }
    // USER_DATA is installed by run() after creation and removed on NCDESTROY.
    // The callback and App are confined to this thread; never retain a mutable
    // borrow across calls that can re-enter this window procedure.
    let p = GetWindowLongPtrW(window, USER_DATA) as *mut State;
    if p.is_null() {
        return DefWindowProcW(window, msg, wp, lp);
    }
    match msg {
        0x0113 if wp == TIMER => {
            {
                let st = &mut *p;
                let now = Instant::now();
                let dt = (now - st.previous).as_secs_f32().min(0.06);
                st.previous = now;
                st.ticks = st.ticks.saturating_add(1);
                st.app.tick(dt, st.input.motion());
                st.sound.mute(st.app.muted());
                // Cues are events, not state; consume queued events once.
                for _ in 0..8 {
                    if let Some(n) = st.app.take_tone() {
                        st.sound.cue(n);
                    } else {
                        break;
                    }
                }
            }
            if (*p).smoke.is_some() && (*p).ticks >= 5 {
                {
                    let st = &mut *p;
                    st.app.draw(&mut st.pixels);
                }
                let drawn = offscreen(window, &(*p).pixels);
                let st = &mut *p;
                let report = format!(
                    "window=created\ntimer_ticks={}\ngdi_pixels={}\naudio_device={}\nsilent_pcm_submitted={}\n",
                    st.ticks, drawn, st.sound.available(), st.submitted
                );
                let saved = st
                    .smoke
                    .as_ref()
                    .is_some_and(|path| std::fs::write(path, report).is_ok());
                st.passed = drawn && (!st.sound.available() || st.submitted) && saved;
                DestroyWindow(window);
                return 0;
            }
            if (*p).smoke.is_none() && IsIconic(window) == 0 {
                {
                    let st = &mut *p;
                    st.app.draw(&mut st.pixels);
                }
                InvalidateRect(window, ptr::null(), 0);
            }
            0
        }
        0x000f => {
            let mut paint: Paint = zeroed();
            let dc = BeginPaint(window, &mut paint);
            let mut client = Rect::default();
            if dc != 0 && GetClientRect(window, &mut client) != 0 {
                blit(dc, client, &(*p).pixels);
            }
            EndPaint(window, &paint);
            0
        }
        0x0100 => {
            (*p).input.set(wp, true);
            if lp as usize & (1 << 30) == 0 {
                if wp == 0x7a {
                    fullscreen(window, p);
                } else if let Some(key) = keyboard(wp) {
                    (*p).app.press(key);
                }
            }
            0
        }
        0x0101 => {
            (*p).input.set(wp, false);
            0
        }
        0x0008 | 0x001f => {
            (*p).input = Controls::default();
            if GetCapture() == window {
                ReleaseCapture();
            }
            0
        }
        0x0215 => {
            (*p).input.drag = None;
            0
        }
        0x0204 => {
            (*p).input.drag = Some(coordinates(lp));
            SetCapture(window);
            0
        }
        0x0205 => {
            (*p).input.drag = None;
            if GetCapture() == window {
                ReleaseCapture();
            }
            0
        }
        0x0200 => {
            let input = &mut (*p).input;
            if let Some((x, y)) = input.drag {
                let (nx, ny) = coordinates(lp);
                input.drag = Some((nx, ny));
                input.mx += (nx - x) as f32;
                input.my += (ny - y) as f32;
            }
            0
        }
        _ => DefWindowProcW(window, msg, wp, lp),
    }
}

pub fn run(smoke: Option<PathBuf>) -> bool {
    // All HWND/HDC values belong to this UI thread. The boxed State lives until
    // the window and its queue have been dismantled, so its pointer stays valid.
    unsafe {
        SetProcessDPIAware();
        let inst = GetModuleHandleW(ptr::null());
        let name = wide("LoveStory.Garden.Win32.v1");
        let title = wide("Love Story — Сад наших огней");
        let mut icon = LoadIconW(inst, 101usize as *const u16);
        if icon == 0 {
            icon = LoadIconW(0, 32512usize as *const u16);
        }
        let wc = WindowClass {
            size: size_of::<WindowClass>() as u32,
            style: 3,
            procedure,
            class_extra: 0,
            window_extra: 0,
            instance: inst,
            icon,
            cursor: LoadCursorW(0, 32512usize as *const u16),
            background: 0,
            menu: ptr::null(),
            name: name.as_ptr(),
            small_icon: icon,
        };
        if RegisterClassExW(&wc) == 0 {
            return false;
        }
        let mut work = Rect {
            left: 0,
            top: 0,
            right: 1280,
            bottom: 720,
        };
        SystemParametersInfoW(48, 0, &mut work, 0);
        let scale = ((work.right - work.left - 46).max(200) as f64 / W as f64)
            .min((work.bottom - work.top - 72).max(120) as f64 / H as f64)
            .min(1.0);
        let mut frame = Rect {
            left: 0,
            top: 0,
            right: (W as f64 * scale) as i32,
            bottom: (H as f64 * scale) as i32,
        };
        AdjustWindowRectEx(&mut frame, OVERLAPPED, 0, 0);
        let (w, h) = (frame.right - frame.left, frame.bottom - frame.top);
        let window = CreateWindowExW(
            0,
            name.as_ptr(),
            title.as_ptr(),
            OVERLAPPED,
            work.left + (work.right - work.left - w) / 2,
            work.top + (work.bottom - work.top - h) / 2,
            w,
            h,
            0,
            0,
            inst,
            ptr::null_mut(),
        );
        if window == 0 {
            return false;
        }
        let quiet_test = smoke.is_some();
        let mut state = Box::new(State {
            app: App::new(),
            input: Controls::default(),
            pixels: vec![0; W * H],
            sound: Sound::new(quiet_test),
            previous: Instant::now(),
            original: None,
            smoke,
            submitted: false,
            ticks: 0,
            passed: false,
        });
        if !quiet_test {
            state.app.draw(&mut state.pixels);
        }
        SetWindowLongPtrW(window, USER_DATA, (&mut *state as *mut State) as isize);
        state.submitted = state.sound.start();
        state.sound.mute(state.app.muted());
        state.previous = Instant::now();
        if SetTimer(window, TIMER, 16, 0) == 0 {
            DestroyWindow(window);
            return false;
        }
        if !quiet_test {
            ShowWindow(window, 5);
            UpdateWindow(window);
        }
        let mut msg: Message = zeroed();
        loop {
            let result = GetMessageW(&mut msg, 0, 0, 0);
            if result < 0 {
                DestroyWindow(window);
                return false;
            }
            if result == 0 {
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        !quiet_test || state.passed
    }
}
