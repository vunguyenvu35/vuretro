//! Bring the window of a Wine game to the front when it starts. The game's window appears some
//! seconds after Play and, started from another program, macOS leaves it behind it (the user then
//! has to click its Dock icon). While the app is still the one in front, it hands the front to the
//! game; if the user has moved on to something else, nothing is taken from them.
//!
//! The window of a game that opens while the app is in front is first a window without a title
//! bar that floats (its bounds are as high as the picture, and it is of the floating layer); Wine
//! gives it its frame when the app loses the front and gets it back, which is what the person did by
//! hand (to another app and back). So once the game has the front, the app takes it for a moment
//! and hands it back, once.

// ---- Yield the front to Wine (STEAM-KEYFOCUS-1, K1) ----
//
// On macOS 14 and later, activation is cooperative: a Wine game asks only Wine apps of its own
// prefix to step aside, so the app keeps the keyboard unless it yields to Wine itself. Yielding
// takes nothing: it only lets a Wine app that asks for the front get it.

/// The bundle id every Wine process carries (RULE-KF-01).
// used by the macOS yield and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const WINE_BUNDLE_ID: &str = "org.winehq.wine";

/// What the app can ask macOS about its own activation.
// used by the macOS yield and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub trait Activation {
    /// Whether this macOS has the cooperative yield (macOS 14 and later).
    fn supported(&self) -> bool;
    /// Whether the app is the active one now.
    fn we_are_active(&self) -> bool;
    /// Let the app of `bundle` take the front when it asks for it.
    fn yield_to(&self, bundle: &str);
}

/// Yield the front to Wine when this macOS can and the app is still in front; `true` when it did.
/// If the person has moved to another app, nothing is done.
// used by the macOS yield and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn yield_to_wine(a: &dyn Activation) -> bool {
    if a.supported() && a.we_are_active() {
        a.yield_to(WINE_BUNDLE_ID);
        true
    } else {
        false
    }
}

/// The app's own activation, through AppKit. Use it on the main thread only.
#[cfg(target_os = "macos")]
struct AppKitActivation;

#[cfg(target_os = "macos")]
mod appkit {
    use std::ffi::{c_char, c_void};
    use std::mem::transmute;

    pub type Id = *mut c_void;
    pub type Sel = *mut c_void;

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Sel;
        fn objc_msgSend();
        pub fn objc_autoreleasePoolPush() -> *mut c_void;
        pub fn objc_autoreleasePoolPop(pool: *mut c_void);
    }
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}

    const YIELD: &std::ffi::CStr = c"yieldActivationToApplicationWithBundleIdentifier:";

    // SAFETY (all below): Objective-C messages with the exact signatures of the selectors used;
    // a `BOOL` result is read as one byte (only the low byte is defined on arm64); every object
    // is checked for nil before it is sent anything.

    /// `[NSApplication sharedApplication]`, or nil.
    pub unsafe fn ns_app() -> Id {
        let class = objc_getClass(c"NSApplication".as_ptr());
        if class.is_null() {
            return std::ptr::null_mut();
        }
        let f: extern "C" fn(Id, Sel) -> Id = transmute(objc_msgSend as *const ());
        f(class, sel_registerName(c"sharedApplication".as_ptr()))
    }

    pub unsafe fn responds_to_yield(app: Id) -> bool {
        if app.is_null() {
            return false;
        }
        let f: extern "C" fn(Id, Sel, Sel) -> u8 = transmute(objc_msgSend as *const ());
        f(
            app,
            sel_registerName(c"respondsToSelector:".as_ptr()),
            sel_registerName(YIELD.as_ptr()),
        ) != 0
    }

    pub unsafe fn is_active(app: Id) -> bool {
        if app.is_null() {
            return false;
        }
        let f: extern "C" fn(Id, Sel) -> u8 = transmute(objc_msgSend as *const ());
        f(app, sel_registerName(c"isActive".as_ptr())) != 0
    }

    pub unsafe fn yield_to(app: Id, bundle: &str) {
        if app.is_null() || !responds_to_yield(app) {
            return;
        }
        let Ok(c) = std::ffi::CString::new(bundle) else {
            return;
        };
        let class = objc_getClass(c"NSString".as_ptr());
        if class.is_null() {
            return;
        }
        let make: extern "C" fn(Id, Sel, *const c_char) -> Id =
            transmute(objc_msgSend as *const ());
        let id = make(
            class,
            sel_registerName(c"stringWithUTF8String:".as_ptr()),
            c.as_ptr(),
        );
        if id.is_null() {
            return;
        }
        let send: extern "C" fn(Id, Sel, Id) = transmute(objc_msgSend as *const ());
        send(app, sel_registerName(YIELD.as_ptr()), id);
    }
}

#[cfg(target_os = "macos")]
impl Activation for AppKitActivation {
    fn supported(&self) -> bool {
        // SAFETY: see `appkit`.
        unsafe { appkit::responds_to_yield(appkit::ns_app()) }
    }
    fn we_are_active(&self) -> bool {
        // SAFETY: see `appkit`.
        unsafe { appkit::is_active(appkit::ns_app()) }
    }
    fn yield_to(&self, bundle: &str) {
        // SAFETY: see `appkit`.
        unsafe { appkit::yield_to(appkit::ns_app(), bundle) }
    }
}

/// Yield the front to Wine now, on the main thread, waiting for it at most 250 ms (Play goes on
/// without it after that). Never call it from the main thread.
#[cfg(target_os = "macos")]
pub fn yield_to_wine_now(app: &tauri::AppHandle) {
    ask_to_yield(app);
}

/// The yield of [`yield_to_wine_now`] and its answer: whether the app yielded, or `None` when the
/// main thread did not answer in time.
#[cfg(target_os = "macos")]
fn ask_to_yield(app: &tauri::AppHandle) -> Option<bool> {
    let started = std::time::Instant::now();
    let (tx, rx) = std::sync::mpsc::channel();
    let asked = app.run_on_main_thread(move || {
        // SAFETY: an autorelease pool around the AppKit messages of the yield.
        let yielded = unsafe {
            let pool = appkit::objc_autoreleasePoolPush();
            let yielded = yield_to_wine(&AppKitActivation);
            appkit::objc_autoreleasePoolPop(pool);
            yielded
        };
        let _ = tx.send(yielded);
    });
    if asked.is_err() {
        // the app is closing
        return Some(false);
    }
    let yielded = rx.recv_timeout(std::time::Duration::from_millis(250)).ok();
    if cfg!(debug_assertions) && yielded == Some(true) {
        eprintln!(
            "yielded activation to Wine (macOS 14+) in {} ms",
            started.elapsed().as_millis()
        );
    }
    yielded
}

#[cfg(not(target_os = "macos"))]
pub fn yield_to_wine_now(_app: &tauri::AppHandle) {}

/// Renew the yield after each `wait`, at most `rounds` times, for a Wine program whose window
/// takes a while to come. It ends at the first `Some(false)`: the program took the front, the
/// person went to another app, or this macOS has no yield.
// used by the macOS renewal and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn keep_yielding(
    rounds: u32,
    mut wait: impl FnMut(),
    mut yield_now: impl FnMut() -> Option<bool>,
) {
    for _ in 0..rounds {
        wait();
        if yield_now() == Some(false) {
            return;
        }
    }
}

/// Keep the front on offer to Steam, on a thread, until it takes it (STEAM-DOCK-2, K24): every
/// half second for up to a minute, as long as Play waits for a game. Unlike
/// [`raise_wine_game`] it activates, moves and asks for nothing: Steam's window asks for the
/// front by itself.
#[cfg(target_os = "macos")]
pub fn keep_yielding_to_wine(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        keep_yielding(
            120,
            || std::thread::sleep(std::time::Duration::from_millis(500)),
            || ask_to_yield(&app),
        )
    });
}

#[cfg(not(target_os = "macos"))]
pub fn keep_yielding_to_wine(_app: tauri::AppHandle) {}

/// A renewal of the yield, given to [`raise_wine_game`] for a Windows game.
pub type Renewal = Box<dyn Fn() + Send>;

/// Wait for the game's app to appear and hand it the front, renewing the yield to Wine first
/// when `renew` is given (a Windows game). Slow: run it on a thread.
#[cfg(target_os = "macos")]
pub fn raise_wine_game(asked: Option<std::path::PathBuf>, renew: Option<Renewal>) {
    use std::ffi::{c_char, c_void, CStr, CString};
    use std::mem::transmute;
    use std::time::Duration;

    type Id = *mut c_void;
    type Sel = *mut c_void;

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Sel;
        fn objc_msgSend();
        fn objc_autoreleasePoolPush() -> *mut c_void;
        fn objc_autoreleasePoolPop(pool: *mut c_void);
    }
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}

    // SAFETY: Objective-C calls with the exact signatures of the selectors used (all take
    // and give pointers, integers or booleans), made inside an autorelease pool.
    unsafe fn sel(name: &str) -> Sel {
        let c = CString::new(name).unwrap();
        sel_registerName(c.as_ptr())
    }
    unsafe fn msg(o: Id, name: &str) -> Id {
        let f: extern "C" fn(Id, Sel) -> Id = transmute(objc_msgSend as *const ());
        f(o, sel(name))
    }
    unsafe fn msg_int(o: Id, name: &str) -> isize {
        let f: extern "C" fn(Id, Sel) -> isize = transmute(objc_msgSend as *const ());
        f(o, sel(name))
    }
    unsafe fn msg_at(o: Id, name: &str, i: usize) -> Id {
        let f: extern "C" fn(Id, Sel, usize) -> Id = transmute(objc_msgSend as *const ());
        f(o, sel(name), i)
    }
    unsafe fn msg_pid(o: Id, name: &str, pid: i32) -> Id {
        let f: extern "C" fn(Id, Sel, i32) -> Id = transmute(objc_msgSend as *const ());
        f(o, sel(name), pid)
    }
    unsafe fn msg_opts(o: Id, name: &str, opts: usize) {
        let f: extern "C" fn(Id, Sel, usize) -> u8 = transmute(objc_msgSend as *const ());
        f(o, sel(name), opts);
    }
    unsafe fn text(s: Id) -> String {
        if s.is_null() {
            return String::new();
        }
        let p = msg(s, "UTF8String") as *const c_char;
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }

    let me = std::process::id() as isize;
    // up to a minute: the first start of a game sets it up before Wine opens its window
    for _ in 0..120 {
        std::thread::sleep(Duration::from_millis(500));
        // SAFETY: see above.
        let done = unsafe {
            let pool = objc_autoreleasePoolPush();
            let workspace = msg(objc_getClass(c"NSWorkspace".as_ptr()), "sharedWorkspace");
            let front = msg(workspace, "frontmostApplication");
            let still_ours = !front.is_null() && msg_int(front, "processIdentifier") == me;
            let mut result = None;
            if !still_ours {
                // the user is in another program: leave them there
                result = Some(0);
            } else {
                let apps = msg(workspace, "runningApplications");
                let count = msg_int(apps, "count") as usize;
                for i in 0..count {
                    let app = msg_at(apps, "objectAtIndex:", i);
                    // a Wine program with a window: a regular app whose file is named wine
                    let regular = msg_int(app, "activationPolicy") == 0;
                    let url = msg(app, "executableURL");
                    let path = if url.is_null() {
                        String::new()
                    } else {
                        text(msg(url, "path"))
                    };
                    if regular && path.ends_with("/wine") {
                        // the yield may have run out while the game got ready
                        if let Some(renew) = &renew {
                            renew();
                        }
                        // all windows, ignoring the other apps
                        msg_opts(app, "activateWithOptions:", 3);
                        result = Some(msg_int(app, "processIdentifier") as i32);
                        break;
                    }
                }
            }
            objc_autoreleasePoolPop(pool);
            result
        };
        if let Some(game) = done {
            if game > 0 {
                // the window of the game is made some seconds after the app is
                std::thread::sleep(Duration::from_millis(2500));
                give_frame(game);
                // the frame is put on by now: put the window in the middle of the screen
                std::thread::sleep(Duration::from_millis(1000));
                center_window(game, asked.as_deref());
            }
            return;
        }
    }

    /// Take the front for a moment and hand it back to the game (a program of `game`'s pid), if
    /// the game still has it: if the person has moved on, nothing is done.
    fn give_frame(game: i32) {
        // SAFETY: see above.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let workspace = msg(objc_getClass(c"NSWorkspace".as_ptr()), "sharedWorkspace");
            let front = msg(workspace, "frontmostApplication");
            let game_in_front =
                !front.is_null() && msg_int(front, "processIdentifier") == game as isize;
            if game_in_front {
                let me = msg(
                    objc_getClass(c"NSRunningApplication".as_ptr()),
                    "currentApplication",
                );
                msg_opts(me, "activateWithOptions:", 3);
                std::thread::sleep(Duration::from_millis(350));
                let app = msg_pid(
                    objc_getClass(c"NSRunningApplication".as_ptr()),
                    "runningApplicationWithProcessIdentifier:",
                    game,
                );
                if !app.is_null() {
                    msg_opts(app, "activateWithOptions:", 3);
                }
            }
            objc_autoreleasePoolPop(pool);
        }
    }
}

/// Ask macOS for the permission of Accessibility (the system shows its own dialog, which takes the
/// person to the settings). Gives whether the app has it already.
#[cfg(target_os = "macos")]
fn ask_for_accessibility() -> bool {
    use std::ffi::c_void;

    type Cf = *const c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        static kAXTrustedCheckOptionPrompt: Cf;
        fn AXIsProcessTrustedWithOptions(options: Cf) -> u8;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFBooleanTrue: Cf;
        static kCFTypeDictionaryKeyCallBacks: u8;
        static kCFTypeDictionaryValueCallBacks: u8;
        fn CFDictionaryCreate(
            alloc: Cf,
            keys: *const Cf,
            values: *const Cf,
            count: isize,
            key_callbacks: *const u8,
            value_callbacks: *const u8,
        ) -> Cf;
        fn CFRelease(cf: Cf);
    }
    // SAFETY: the system's calls with the signatures they are documented with; the dictionary
    // that is made here is released here.
    unsafe {
        let key = kAXTrustedCheckOptionPrompt;
        let value = kCFBooleanTrue;
        let options = CFDictionaryCreate(
            std::ptr::null(),
            &key,
            &value,
            1,
            &kCFTypeDictionaryKeyCallBacks,
            &kCFTypeDictionaryValueCallBacks,
        );
        let trusted = AXIsProcessTrustedWithOptions(options) != 0;
        CFRelease(options);
        trusted
    }
}

/// Put the window of the Wine game (the program of `pid`) in the middle of the screen when it
/// opened in the corner (the game's own window at the top left, as Wine places it). A window the
/// person has moved is left where it is, and one that does not fit on the screen is left to the
/// zoom. It needs the permission of Accessibility, like the zoom: macOS is asked for it once (the
/// file `asked` says it was), and until it is given nothing is moved. Slow: run it on a thread.
#[cfg(target_os = "macos")]
fn center_window(pid: i32, asked: Option<&std::path::Path>) {
    use std::ffi::{c_char, c_void, CString};

    type Cf = *const c_void;

    #[repr(C)]
    #[derive(Default)]
    struct Point {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Size {
        width: f64,
        height: f64,
    }
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> u8;
        fn AXUIElementCreateApplication(pid: i32) -> Cf;
        fn AXUIElementCopyAttributeValue(element: Cf, attribute: Cf, value: *mut Cf) -> i32;
        fn AXUIElementSetAttributeValue(element: Cf, attribute: Cf, value: Cf) -> i32;
        fn AXValueGetValue(value: Cf, kind: u32, out: *mut c_void) -> u8;
        fn AXValueCreate(kind: u32, value: *const c_void) -> Cf;
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayPixelsWide(display: u32) -> usize;
        fn CGDisplayPixelsHigh(display: u32) -> usize;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(alloc: Cf, s: *const c_char, encoding: u32) -> Cf;
        fn CFArrayGetCount(array: Cf) -> isize;
        fn CFArrayGetValueAtIndex(array: Cf, index: isize) -> Cf;
        fn CFRelease(cf: Cf);
    }

    // SAFETY: calls of the system's C interfaces with the signatures they are documented with
    // (2 is `kAXValueTypeCGSize`, 1 is `kAXValueTypeCGPoint`); what is copied or made is
    // released here.
    unsafe {
        if AXIsProcessTrusted() == 0 {
            // ask macOS for the permission the first time only, so that the person is not
            // asked at every start; the window is moved from the next start on
            if let Some(file) = asked.filter(|f| !f.exists()) {
                if let Some(dir) = file.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if std::fs::write(file, b"asked\n").is_ok() {
                    ask_for_accessibility();
                }
            }
            return;
        }
        let string = |s: &str| {
            let c = CString::new(s).unwrap();
            CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), 0x0800_0100)
        };
        let (windows, position, size) =
            (string("AXWindows"), string("AXPosition"), string("AXSize"));
        let app = AXUIElementCreateApplication(pid);
        let mut list: Cf = std::ptr::null();
        if AXUIElementCopyAttributeValue(app, windows, &mut list) == 0 && !list.is_null() {
            let screen = Size {
                width: CGDisplayPixelsWide(CGMainDisplayID()) as f64,
                height: CGDisplayPixelsHigh(CGMainDisplayID()) as f64,
            };
            // the menu bar of a Mac with a notch is the tallest
            let menu_bar = 38.0;
            for i in 0..CFArrayGetCount(list) {
                let window = CFArrayGetValueAtIndex(list, i);
                let (mut p, mut z): (Cf, Cf) = (std::ptr::null(), std::ptr::null());
                let got = AXUIElementCopyAttributeValue(window, position, &mut p) == 0
                    && AXUIElementCopyAttributeValue(window, size, &mut z) == 0
                    && !p.is_null()
                    && !z.is_null();
                if got {
                    let (mut at, mut by) = (Point::default(), Size::default());
                    let read = AXValueGetValue(p, 1, &mut at as *mut Point as *mut c_void) != 0
                        && AXValueGetValue(z, 2, &mut by as *mut Size as *mut c_void) != 0;
                    // in the corner: at the left edge, just under the menu bar
                    let in_corner = at.x.abs() < 4.0 && at.y < menu_bar + 4.0;
                    let fits = by.width <= screen.width && by.height <= screen.height - menu_bar;
                    if read && in_corner && fits {
                        let to = Point {
                            x: ((screen.width - by.width) / 2.0).floor(),
                            y: (menu_bar + (screen.height - menu_bar - by.height) / 2.0).floor(),
                        };
                        let value = AXValueCreate(1, &to as *const Point as *const c_void);
                        if !value.is_null() {
                            AXUIElementSetAttributeValue(window, position, value);
                            CFRelease(value);
                        }
                    }
                }
                for v in [p, z] {
                    if !v.is_null() {
                        CFRelease(v);
                    }
                }
            }
            CFRelease(list);
        }
        CFRelease(app);
        for s in [windows, position, size] {
            CFRelease(s);
        }
    }
}

/// Make the window of the Wine game as big as the screen allows, as a double click on its title bar
/// does (the zoom button of the window). The game takes the size of the whole display for its
/// window, which on a Retina Mac is more than the screen holds. A window that fits on the screen
/// already (a game set to 1024 × 768 in its own settings) is left as it is: zoomed, the picture
/// would only be stretched. It needs the permission of
/// Accessibility for the app: the first time macOS asks for it, and until it is given nothing
/// is done (the game keeps its window). Slow: run it on a thread.
#[cfg(target_os = "macos")]
pub fn zoom_wine_window() {
    use std::ffi::{c_char, c_void, CString};
    use std::time::Duration;

    type Cf = *const c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        static kAXTrustedCheckOptionPrompt: Cf;
        fn AXIsProcessTrustedWithOptions(options: Cf) -> u8;
        fn AXUIElementCreateApplication(pid: i32) -> Cf;
        fn AXUIElementCopyAttributeValue(element: Cf, attribute: Cf, value: *mut Cf) -> i32;
        fn AXUIElementPerformAction(element: Cf, action: Cf) -> i32;
        fn AXValueGetValue(value: Cf, kind: u32, out: *mut c_void) -> u8;
    }
    #[repr(C)]
    struct Size {
        width: f64,
        height: f64,
    }
    #[repr(C)]
    struct Rect {
        x: f64,
        y: f64,
        size: Size,
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayBounds(display: u32) -> Rect;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFBooleanTrue: Cf;
        static kCFTypeDictionaryKeyCallBacks: u8;
        static kCFTypeDictionaryValueCallBacks: u8;
        fn CFStringCreateWithCString(alloc: Cf, s: *const c_char, encoding: u32) -> Cf;
        fn CFDictionaryCreate(
            alloc: Cf,
            keys: *const Cf,
            values: *const Cf,
            count: isize,
            key_callbacks: *const u8,
            value_callbacks: *const u8,
        ) -> Cf;
        fn CFArrayGetCount(array: Cf) -> isize;
        fn CFArrayGetValueAtIndex(array: Cf, index: isize) -> Cf;
        fn CFRelease(cf: Cf);
    }
    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
        fn objc_autoreleasePoolPush() -> *mut c_void;
        fn objc_autoreleasePoolPop(pool: *mut c_void);
    }
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}

    // SAFETY: calls of the system's C and Objective-C interfaces with the signatures they are
    // documented with; the strings are made and given back here, and the elements that were
    // copied are released.
    unsafe {
        let string = |s: &str| {
            let c = CString::new(s).unwrap();
            CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), 0x0800_0100)
        };
        // asks the user for the permission the first time (the prompt option)
        let key = kAXTrustedCheckOptionPrompt;
        let value = kCFBooleanTrue;
        let options = CFDictionaryCreate(
            std::ptr::null(),
            &key,
            &value,
            1,
            &kCFTypeDictionaryKeyCallBacks,
            &kCFTypeDictionaryValueCallBacks,
        );
        let trusted = AXIsProcessTrustedWithOptions(options) != 0;
        CFRelease(options);
        if !trusted {
            return;
        }

        // the pid of the Wine program that has windows
        let wine_pid = || -> Option<i32> {
            let sel = |n: &str| {
                let c = CString::new(n).unwrap();
                sel_registerName(c.as_ptr())
            };
            let msg: extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let msg_i: extern "C" fn(*mut c_void, *mut c_void) -> isize =
                std::mem::transmute(objc_msgSend as *const ());
            let msg_at: extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let pool = objc_autoreleasePoolPush();
            let workspace = msg(
                objc_getClass(c"NSWorkspace".as_ptr()),
                sel("sharedWorkspace"),
            );
            let apps = msg(workspace, sel("runningApplications"));
            let mut found = None;
            for i in 0..msg_i(apps, sel("count")) as usize {
                let app = msg_at(apps, sel("objectAtIndex:"), i);
                let url = msg(app, sel("executableURL"));
                if url.is_null() || msg_i(app, sel("activationPolicy")) != 0 {
                    continue;
                }
                let path = msg(msg(url, sel("path")), sel("UTF8String")) as *const c_char;
                if !path.is_null()
                    && std::ffi::CStr::from_ptr(path)
                        .to_string_lossy()
                        .ends_with("/wine")
                {
                    found = Some(msg_i(app, sel("processIdentifier")) as i32);
                }
            }
            objc_autoreleasePoolPop(pool);
            found
        };

        let (windows, zoom_button, press, size_attr) = (
            string("AXWindows"),
            string("AXZoomButton"),
            string("AXPress"),
            string("AXSize"),
        );
        // up to a minute and a half: the first start sets the game up before its window opens
        for _ in 0..180 {
            std::thread::sleep(Duration::from_millis(500));
            let Some(pid) = wine_pid() else { continue };
            let app = AXUIElementCreateApplication(pid);
            let mut list: Cf = std::ptr::null();
            if AXUIElementCopyAttributeValue(app, windows, &mut list) == 0 && !list.is_null() {
                let mut pressed = false;
                for i in 0..CFArrayGetCount(list) {
                    let window = CFArrayGetValueAtIndex(list, i);
                    let mut button: Cf = std::ptr::null();
                    if AXUIElementCopyAttributeValue(window, zoom_button, &mut button) == 0
                        && !button.is_null()
                    {
                        // let the window settle (the game sizes it as it starts), then zoom it
                        // if it is bigger than what the screen holds (with the menu bar and the
                        // title bar taken out)
                        std::thread::sleep(Duration::from_secs(2));
                        let mut fits = false;
                        let mut value: Cf = std::ptr::null();
                        if AXUIElementCopyAttributeValue(window, size_attr, &mut value) == 0
                            && !value.is_null()
                        {
                            let mut size = Size {
                                width: 0.0,
                                height: 0.0,
                            };
                            // 2 is `kAXValueTypeCGSize`
                            if AXValueGetValue(value, 2, &mut size as *mut Size as *mut c_void) != 0
                            {
                                let screen = CGDisplayBounds(CGMainDisplayID()).size;
                                fits = size.width <= screen.width
                                    && size.height <= screen.height - 120.0;
                            }
                            CFRelease(value);
                        }
                        pressed = fits || AXUIElementPerformAction(button, press) == 0;
                        CFRelease(button);
                        break;
                    }
                }
                CFRelease(list);
                if pressed {
                    CFRelease(app);
                    return;
                }
            }
            CFRelease(app);
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn zoom_wine_window() {}

#[cfg(not(target_os = "macos"))]
pub fn raise_wine_game(_asked: Option<std::path::PathBuf>, _renew: Option<Renewal>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A fake of the app's activation: what it says, and the yields it was asked for.
    struct Fake {
        supported: bool,
        active: bool,
        yields: RefCell<Vec<String>>,
    }

    impl Fake {
        fn new(supported: bool, active: bool) -> Self {
            Fake {
                supported,
                active,
                yields: RefCell::new(Vec::new()),
            }
        }
    }

    impl Activation for Fake {
        fn supported(&self) -> bool {
            self.supported
        }
        fn we_are_active(&self) -> bool {
            self.active
        }
        fn yield_to(&self, bundle: &str) {
            self.yields.borrow_mut().push(bundle.to_string());
        }
    }

    // T1 (REQ-KEYFOCUS-01, -02, -09)
    #[test]
    fn the_yield_goes_to_wine_only_when_supported_and_the_app_is_in_front() {
        for (supported, active) in [(true, true), (true, false), (false, true), (false, false)] {
            let fake = Fake::new(supported, active);
            let yielded = yield_to_wine(&fake);
            let expected = supported && active;
            assert_eq!(yielded, expected, "supported {supported}, active {active}");
            if expected {
                assert_eq!(*fake.yields.borrow(), vec!["org.winehq.wine".to_string()]);
            } else {
                assert!(fake.yields.borrow().is_empty(), "{supported} {active}");
            }
        }
        assert_eq!(WINE_BUNDLE_ID, "org.winehq.wine");
    }

    // T2 (REQ-KEYFOCUS-04): macOS before 14 has no yield call
    #[test]
    fn nothing_is_yielded_where_the_call_is_missing() {
        let fake = Fake::new(false, true);
        assert!(!yield_to_wine(&fake));
        assert!(fake.yields.borrow().is_empty());
    }

    // T3 (REQ-KEYFOCUS-03): the person moved to another app
    #[test]
    fn nothing_is_yielded_when_another_app_is_in_front() {
        let fake = Fake::new(true, false);
        assert!(!yield_to_wine(&fake));
        assert!(fake.yields.borrow().is_empty());
    }

    // ---- STEAM-DOCK-2, K24: Open Steam keeps the yield alive while Steam gets ready ----

    /// Run `keep_yielding` on a fake whose app is in front for the first `active_for` waits.
    fn keep(supported: bool, active_for: u32, rounds: u32) -> (u32, usize) {
        let fake = RefCell::new(Fake::new(supported, true));
        let waits = std::cell::Cell::new(0);
        keep_yielding(
            rounds,
            || {
                waits.set(waits.get() + 1);
                fake.borrow_mut().active = waits.get() <= active_for;
            },
            || Some(yield_to_wine(&*fake.borrow())),
        );
        let yields = fake.borrow().yields.borrow().len();
        (waits.get(), yields)
    }

    // K-1 (REQ-STEAMPATCH-24): a slow cold start
    #[test]
    fn the_yield_is_renewed_while_the_app_waits_in_front_for_steam() {
        assert_eq!(keep(true, 7, 120), (8, 7));
    }

    // K-2 (REQ-STEAMPATCH-24): Steam took the front, or the person went elsewhere
    #[test]
    fn the_renewal_ends_when_the_app_is_no_longer_in_front() {
        assert_eq!(keep(true, 0, 120), (1, 0));
    }

    // K-3: it never runs on for ever, and not at all where macOS has no yield
    #[test]
    fn the_renewal_is_bounded_and_ends_where_the_call_is_missing() {
        assert_eq!(keep(true, u32::MAX, 5), (5, 5));
        assert_eq!(keep(false, u32::MAX, 5), (1, 0));
    }

    // K-4: a main thread too busy to answer in time says nothing, so the renewal goes on
    #[test]
    fn a_late_answer_does_not_end_the_renewal() {
        let mut answers = vec![None, Some(true), None, Some(false), Some(true)].into_iter();
        let mut asked = 0;
        keep_yielding(
            120,
            || {},
            || {
                asked += 1;
                answers.next().unwrap()
            },
        );
        assert_eq!(asked, 4);
    }
}
