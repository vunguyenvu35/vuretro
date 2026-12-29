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

    unsafe fn get(o: Id, name: &std::ffi::CStr) -> Id {
        let f: extern "C" fn(Id, Sel) -> Id = transmute(objc_msgSend as *const ());
        f(o, sel_registerName(name.as_ptr()))
    }
    unsafe fn number(o: Id, name: &std::ffi::CStr) -> isize {
        let f: extern "C" fn(Id, Sel) -> isize = transmute(objc_msgSend as *const ());
        f(o, sel_registerName(name.as_ptr()))
    }
    /// The PID of a running app: a `pid_t`, so only 32 bits of the answer are defined.
    unsafe fn pid(app: Id) -> Option<u32> {
        let f: extern "C" fn(Id, Sel) -> i32 = transmute(objc_msgSend as *const ());
        u32::try_from(f(app, sel_registerName(c"processIdentifier".as_ptr()))).ok()
    }
    unsafe fn workspace() -> Id {
        get(objc_getClass(c"NSWorkspace".as_ptr()), c"sharedWorkspace")
    }

    /// The PID of the app in front. In an autorelease pool, as the next one.
    pub unsafe fn front_pid() -> Option<u32> {
        let front = get(workspace(), c"frontmostApplication");
        if front.is_null() {
            return None;
        }
        pid(front)
    }

    /// The PIDs of the apps with a Dock icon whose program is named `wine`, in macOS's order.
    pub unsafe fn wine_pids() -> Vec<u32> {
        let at: extern "C" fn(Id, Sel, usize) -> Id = transmute(objc_msgSend as *const ());
        let apps = get(workspace(), c"runningApplications");
        let mut pids = Vec::new();
        for i in 0..number(apps, c"count") as usize {
            let app = at(apps, sel_registerName(c"objectAtIndex:".as_ptr()), i);
            let url = get(app, c"executableURL");
            if url.is_null() || number(app, c"activationPolicy") != 0 {
                continue;
            }
            let path = get(get(url, c"path"), c"UTF8String") as *const c_char;
            if !path.is_null()
                && std::ffi::CStr::from_ptr(path)
                    .to_string_lossy()
                    .ends_with("/wine")
            {
                pids.extend(pid(app));
            }
        }
        pids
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

/// The app in front.
#[cfg(target_os = "macos")]
fn front_app() -> Option<u32> {
    // SAFETY: an autorelease pool around the messages; see `appkit`.
    unsafe {
        let pool = appkit::objc_autoreleasePoolPush();
        let pid = appkit::front_pid();
        appkit::objc_autoreleasePoolPop(pool);
        pid
    }
}

/// The Wine apps with a Dock icon, of every prefix.
#[cfg(target_os = "macos")]
fn wine_apps() -> Vec<u32> {
    // SAFETY: an autorelease pool around the messages; see `appkit`.
    unsafe {
        let pool = appkit::objc_autoreleasePoolPush();
        let pids = appkit::wine_pids();
        appkit::objc_autoreleasePoolPop(pool);
        pids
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

/// Which of these processes are proven to be of the started game's prefix. One that is not given
/// back may only not be proven yet.
pub type Ours = Box<dyn Fn(&[u32]) -> Vec<u32> + Send>;

/// What one look for the game's app tells the raise to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// The person is in another program: leave them there.
    Elsewhere,
    /// Nothing is proven to be the game's yet: look again.
    Wait,
    /// Bring this app to the front.
    Raise(u32),
}

/// What to do when `front` is the app in front, `me` is vuretro, and `apps` are the Wine apps with
/// a Dock icon, in macOS's order. `ours` is asked only when there is such an app.
// used by the macOS raise and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn choose(
    front: Option<u32>,
    me: u32,
    apps: &[u32],
    ours: impl FnOnce(&[u32]) -> Vec<u32>,
) -> Round {
    if front != Some(me) {
        return Round::Elsewhere;
    }
    of_the_game(apps, ours)
        .first()
        .map_or(Round::Wait, |pid| Round::Raise(*pid))
}

/// Whether the front may still be handed to `game`: the proof took a moment, in which the person can
/// have gone to another program. The game may have taken the front itself, and while the front changes
/// hands macOS can name no app for a moment.
// used by the macOS raise and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn still_free(front: Option<u32>, me: u32, game: u32) -> bool {
    front.is_none_or(|pid| pid == me || pid == game)
}

/// The app whose window is zoomed: the last of `apps` that is the game's.
// used by the macOS zoom and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn choose_for_zoom(apps: &[u32], ours: impl FnOnce(&[u32]) -> Vec<u32>) -> Option<u32> {
    of_the_game(apps, ours).last().copied()
}

/// Those of `apps` that are the game's, in the order of `apps`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn of_the_game(apps: &[u32], ours: impl FnOnce(&[u32]) -> Vec<u32>) -> Vec<u32> {
    if apps.is_empty() {
        return Vec::new();
    }
    let ours = ours(apps);
    let mut own = apps.to_vec();
    own.retain(|pid| ours.contains(pid));
    own
}

/// Look again after each `wait`, at most `rounds` times, while the answer is [`Round::Wait`]. Gives
/// the last answer: `Wait` when nothing was proven in all that time.
// used by the macOS raise and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn search(rounds: u32, mut wait: impl FnMut(), mut look: impl FnMut() -> Round) -> Round {
    for _ in 0..rounds {
        wait();
        let round = look();
        if round != Round::Wait {
            return round;
        }
    }
    Round::Wait
}

/// A rectangle in points, from the top left of the main display (as macOS places windows).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A display: all of it, and what the menu bar and the Dock leave of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Display {
    pub whole: Area,
    pub usable: Area,
}

/// What a game whose window is put in the middle needs (WIN-41).
// read by the macOS zoom only
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct Centre {
    pub displays: Vec<Display>,
    /// Whether the game still runs and no other was started.
    pub still_runs: Box<dyn Fn() -> bool + Send>,
}

/// Where a window goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// It is well where it is, or on no display.
    Stay,
    /// Its top left goes here.
    Move(f64, f64),
    /// It is too big for the display.
    Zoom,
}

/// The place of `window` on the display that shows the largest part of it.
// used by the macOS zoom and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn place(displays: &[Display], window: Area) -> Place {
    let right = |a: &Area| a.x + a.width;
    let below = |a: &Area| a.y + a.height;
    let shown = |a: &Area| {
        let width = right(a).min(right(&window)) - a.x.max(window.x);
        let height = below(a).min(below(&window)) - a.y.max(window.y);
        width.max(0.0) * height.max(0.0)
    };
    let mut best: Option<(f64, &Display)> = None;
    for display in displays {
        let part = shown(&display.whole);
        // of two equal parts the first
        if part > best.map_or(0.0, |(most, _)| most) {
            best = Some((part, display));
        }
    }
    let Some((_, Display { whole, usable })) = best else {
        return Place::Stay;
    };
    if window.width > whole.width || window.height > below(whole) - usable.y {
        return Place::Zoom;
    }
    // one too wide for what a Dock at the side leaves stands at the other edge of the display
    let x = (usable.x + (usable.width - window.width) / 2.0)
        .floor()
        .min(right(whole) - window.width)
        .max(whole.x);
    // one that does not fit above the Dock stands just below the menu bar
    let y = (usable.y + (usable.height - window.height).max(0.0) / 2.0).floor();
    let near = (window.x - x).abs() <= 10.0 && (window.y - y).abs() <= 10.0;
    let all_seen = window.x >= whole.x
        && window.y >= usable.y.floor()
        && right(&window) <= right(whole)
        && below(&window) <= below(whole);
    if near && all_seen {
        return Place::Stay;
    }
    Place::Move(x, y)
}

/// Put `window` at its place with `put`; when `look_later` then finds it exactly where it was, the
/// game took it back: put it once more, and never again.
// used by the macOS zoom and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn put_in_the_middle(
    displays: &[Display],
    window: Area,
    mut put: impl FnMut(f64, f64),
    look_later: impl FnOnce() -> Option<Area>,
) {
    if let Place::Move(x, y) = place(displays, window) {
        put(x, y);
        let back = look_later().filter(|now| (now.x, now.y) == (window.x, window.y));
        if let Some(Place::Move(x, y)) = back.map(|now| place(displays, now)) {
            put(x, y);
        }
    }
}

/// How long each look for the game's window waits: every half second for 90 s, and for a game whose
/// window is centred then every 2 s, up to 10 minutes (it may come late).
// used by the macOS zoom and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn waits(centre: bool) -> impl Iterator<Item = std::time::Duration> {
    let every = |ms, times| std::iter::repeat_n(std::time::Duration::from_millis(ms), times);
    every(500, 180).chain(every(2000, if centre { 255 } else { 0 }))
}

/// Look after each of `waits` until `look` says that it is done, or `go_on` that nobody waits.
// used by the macOS zoom and by the tests on every OS
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn look_until_done(
    waits: impl Iterator<Item = std::time::Duration>,
    mut sleep: impl FnMut(std::time::Duration),
    go_on: impl Fn() -> bool,
    mut look: impl FnMut() -> bool,
) {
    for wait in waits {
        sleep(wait);
        if !go_on() || look() {
            return;
        }
    }
}

/// Wait for an app that is proven to be the game's (`ours`) and hand it the front, renewing the
/// yield to Wine first when `renew` is given (a Windows game). With `centre` its window is then put in
/// the middle when it is in the corner. Gives how the search ended. Slow: run it on a thread.
#[cfg(target_os = "macos")]
pub fn raise_wine_game(
    asked: Option<std::path::PathBuf>,
    renew: Option<Renewal>,
    ours: Ours,
    centre: bool,
) -> Round {
    use std::ffi::{c_char, c_void, CString};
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
    unsafe fn msg_pid(o: Id, name: &str, pid: i32) -> Id {
        let f: extern "C" fn(Id, Sel, i32) -> Id = transmute(objc_msgSend as *const ());
        f(o, sel(name), pid)
    }
    unsafe fn msg_opts(o: Id, name: &str, opts: usize) {
        let f: extern "C" fn(Id, Sel, usize) -> u8 = transmute(objc_msgSend as *const ());
        f(o, sel(name), opts);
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

    let me = std::process::id();
    // up to a minute: the first start of a game sets it up before Wine opens its window
    let found = search(
        120,
        || std::thread::sleep(Duration::from_millis(500)),
        || {
            let round = choose(front_app(), me, &wine_apps(), &ours);
            let Round::Raise(game) = round else {
                return round;
            };
            // the yield may have run out while the game got ready
            if let Some(renew) = &renew {
                renew();
            }
            if !still_free(front_app(), me, game) {
                return Round::Elsewhere;
            }
            // SAFETY: see above.
            unsafe {
                let pool = objc_autoreleasePoolPush();
                let app = msg_pid(
                    objc_getClass(c"NSRunningApplication".as_ptr()),
                    "runningApplicationWithProcessIdentifier:",
                    game as i32,
                );
                let there = !app.is_null();
                if there {
                    // all windows, ignoring the other apps
                    msg_opts(app, "activateWithOptions:", 3);
                }
                objc_autoreleasePoolPop(pool);
                if there {
                    round
                } else {
                    // it ended meanwhile: another program of the game may come
                    Round::Wait
                }
            }
        },
    );
    if let Round::Raise(game) = found {
        let game = game as i32;
        // the window of the game is made some seconds after the app is
        std::thread::sleep(Duration::from_millis(2500));
        give_frame(game);
        if centre {
            // the frame is put on by now: put the window in the middle of the screen
            std::thread::sleep(Duration::from_millis(1000));
            center_window(game, asked.as_deref());
        }
    }
    found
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

/// Make the window of the Wine game (an app that is proven to be the game's, `ours`) as big as the
/// screen allows, as a double click on its title bar does (the zoom button of the window). The game takes the size of the whole display for its
/// window, which on a Retina Mac is more than the screen holds. A window that fits on the screen
/// already (a game set to 1024 × 768 in its own settings) is left as it is: zoomed, the picture
/// would only be stretched. It needs the permission of
/// Accessibility for the app: the first time macOS asks for it, and until it is given nothing
/// is done (the game keeps its window). With `centre` a window that fits is put in the middle of its
/// display (WIN-41). Slow: run it on a thread.
#[cfg(target_os = "macos")]
pub fn zoom_wine_window(ours: Ours, centre: Option<Centre>) {
    use std::ffi::{c_char, c_void, CString};
    use std::time::Duration;

    type Cf = *const c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        static kAXTrustedCheckOptionPrompt: Cf;
        fn AXIsProcessTrustedWithOptions(options: Cf) -> u8;
        fn AXUIElementCreateApplication(pid: i32) -> Cf;
        fn AXUIElementCopyAttributeValue(element: Cf, attribute: Cf, value: *mut Cf) -> i32;
        fn AXUIElementSetAttributeValue(element: Cf, attribute: Cf, value: Cf) -> i32;
        fn AXUIElementPerformAction(element: Cf, action: Cf) -> i32;
        fn AXValueCreate(kind: u32, value: *const c_void) -> Cf;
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

    // SAFETY: calls of the system's C interfaces with the signatures they are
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

        let (windows, zoom_button, press, size_attr, position) = (
            string("AXWindows"),
            string("AXZoomButton"),
            string("AXPress"),
            string("AXSize"),
            string("AXPosition"),
        );
        // two numbers of a window: its place (1, `kAXValueTypeCGPoint`) or its size (2)
        let pair = |window: Cf, attribute: Cf, kind: u32| -> Option<[f64; 2]> {
            let mut value: Cf = std::ptr::null();
            if AXUIElementCopyAttributeValue(window, attribute, &mut value) != 0 || value.is_null()
            {
                return None;
            }
            let mut two = [0.0f64; 2];
            let read = AXValueGetValue(value, kind, two.as_mut_ptr() as *mut c_void) != 0;
            CFRelease(value);
            read.then_some(two)
        };
        let area = |window: Cf| {
            let ([x, y], [width, height]) =
                (pair(window, position, 1)?, pair(window, size_attr, 2)?);
            Some(Area {
                x,
                y,
                width,
                height,
            })
        };
        let put = |window: Cf, x: f64, y: f64| {
            let to = [x, y];
            let value = AXValueCreate(1, to.as_ptr() as *const c_void);
            if !value.is_null() {
                AXUIElementSetAttributeValue(window, position, value);
                CFRelease(value);
            }
        };
        let go_on = || centre.as_ref().is_none_or(|c| (c.still_runs)());
        // the first start sets the game up before its window opens
        look_until_done(waits(centre.is_some()), std::thread::sleep, go_on, || {
            let Some(pid) = choose_for_zoom(&wine_apps(), &ours) else {
                return false;
            };
            let app = AXUIElementCreateApplication(pid as i32);
            let mut list: Cf = std::ptr::null();
            let mut done = false;
            if AXUIElementCopyAttributeValue(app, windows, &mut list) == 0 && !list.is_null() {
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
                        if let Some(centre) = &centre {
                            // one that cannot be read is looked at again
                            if let Some(now) = area(window) {
                                if place(&centre.displays, now) == Place::Zoom {
                                    done = AXUIElementPerformAction(button, press) == 0;
                                } else {
                                    let later = || {
                                        std::thread::sleep(Duration::from_secs(5));
                                        area(window)
                                    };
                                    let put = |x, y| put(window, x, y);
                                    put_in_the_middle(&centre.displays, now, put, later);
                                    done = true;
                                }
                            }
                            CFRelease(button);
                            break;
                        }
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
                        done = fits || AXUIElementPerformAction(button, press) == 0;
                        CFRelease(button);
                        break;
                    }
                }
                CFRelease(list);
            }
            CFRelease(app);
            done
        });
    }
}

#[cfg(not(target_os = "macos"))]
pub fn zoom_wine_window(_ours: Ours, _centre: Option<Centre>) {}

#[cfg(not(target_os = "macos"))]
pub fn raise_wine_game(
    _asked: Option<std::path::PathBuf>,
    _renew: Option<Renewal>,
    _ours: Ours,
    _centre: bool,
) -> Round {
    Round::Elsewhere
}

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
    // ---- RAISE-WRONG-WINE-1: only the started game's own app ----

    const ME: u32 = 1;
    const STEAM: u32 = 10;
    const GAME: u32 = 20;
    const GAME_TOO: u32 = 21;

    /// The proof: the game's apps, whatever is asked.
    fn ours(asked: &[u32]) -> Vec<u32> {
        let mut ours = asked.to_vec();
        ours.retain(|pid| [GAME, GAME_TOO].contains(pid));
        ours
    }

    fn nothing_proven(_: &[u32]) -> Vec<u32> {
        Vec::new()
    }

    // R1 (REQ-FRONT-01, -02)
    #[test]
    fn the_game_is_raised_also_when_steam_is_older() {
        let raised = |apps: &[u32]| choose(Some(ME), ME, apps, ours);
        assert_eq!(raised(&[STEAM, GAME]), Round::Raise(GAME));
        assert_eq!(raised(&[GAME, STEAM]), Round::Raise(GAME));
        // several of the game: the first
        assert_eq!(raised(&[STEAM, GAME, GAME_TOO]), Round::Raise(GAME));
    }

    // R2 (REQ-FRONT-02, -04, -05)
    #[test]
    fn steam_alone_is_never_raised_and_the_search_goes_on_to_its_end() {
        let mut looks = 0;
        let found = search(
            120,
            || {},
            || {
                looks += 1;
                choose(Some(ME), ME, &[STEAM], ours)
            },
        );
        assert_eq!((found, looks), (Round::Wait, 120));
        // the game's app is there, and its proof comes at the third look
        let mut looks = 0;
        let found = search(
            120,
            || {},
            || {
                looks += 1;
                let proof = if looks < 3 { nothing_proven } else { ours };
                choose(Some(ME), ME, &[STEAM, GAME], proof)
            },
        );
        assert_eq!((found, looks), (Round::Raise(GAME), 3));
    }

    // R3 (REQ-FRONT-01, -02)
    #[test]
    fn the_zoom_takes_the_last_app_of_the_game_and_never_steam() {
        assert_eq!(choose_for_zoom(&[GAME, STEAM], ours), Some(GAME));
        assert_eq!(
            choose_for_zoom(&[GAME, GAME_TOO, STEAM], ours),
            Some(GAME_TOO)
        );
        assert_eq!(choose_for_zoom(&[STEAM], ours), None);
        assert_eq!(choose_for_zoom(&[GAME], nothing_proven), None);
    }

    // R5 (REQ-FRONT-06, guard)
    #[test]
    fn nothing_is_raised_or_proven_while_the_person_is_elsewhere() {
        let not_asked = |_: &[u32]| -> Vec<u32> { panic!("no proof is needed") };
        for front in [None, Some(99), Some(GAME)] {
            assert_eq!(choose(front, ME, &[GAME], not_asked), Round::Elsewhere);
        }
        assert_eq!(choose(Some(ME), ME, &[], not_asked), Round::Wait);
        assert_eq!(choose_for_zoom(&[], not_asked), None);
    }

    // R5: the person left while the proof was made
    #[test]
    fn the_front_is_looked_at_again_after_the_proof() {
        assert!(still_free(Some(ME), ME, GAME));
        assert!(still_free(Some(GAME), ME, GAME), "the game took it itself");
        assert!(!still_free(Some(99), ME, GAME));
        // the front is changing hands: macOS names no app for a moment
        assert!(still_free(None, ME, GAME));
    }

    // ---- WIN-41: the window in the middle of its display ----

    use std::time::Duration;

    fn area(x: f64, y: f64, width: f64, height: f64) -> Area {
        Area {
            x,
            y,
            width,
            height,
        }
    }

    /// A display of 1440 x 900 with a menu bar of 25 points and a Dock of `dock` points below.
    fn small(dock: f64) -> Display {
        Display {
            whole: area(0.0, 0.0, 1440.0, 900.0),
            usable: area(0.0, 25.0, 1440.0, 875.0 - dock),
        }
    }

    // W1 (REQ-WIN-02 a, b, REQ-WIN-07)
    #[test]
    fn a_window_that_fits_goes_to_the_middle_of_what_the_menu_bar_and_the_dock_leave() {
        let window = area(0.0, 25.0, 1280.0, 828.0);
        assert_eq!(place(&[small(0.0)], window), Place::Move(80.0, 48.0));
        // not above the Dock: just under the menu bar, and never the zoom
        assert_eq!(place(&[small(70.0)], window), Place::Move(80.0, 25.0));
        let notch = |usable| Display {
            whole: area(0.0, 0.0, 1512.0, 982.0),
            usable,
        };
        let at = |usable| place(&[notch(usable)], window);
        let hidden = area(0.0, 38.0, 1512.0, 944.0);
        assert_eq!(at(hidden), Place::Move(116.0, 96.0));
        let below = area(0.0, 38.0, 1512.0, 864.0);
        assert_eq!(at(below), Place::Move(116.0, 56.0));
        let side = area(80.0, 38.0, 1432.0, 944.0);
        assert_eq!(at(side), Place::Move(156.0, 96.0));
    }

    // W1 (Q-04)
    #[test]
    fn a_window_that_does_not_fit_below_the_menu_bar_is_zoomed() {
        let too_high = area(0.0, 0.0, 1440.0, 928.0);
        assert_eq!(place(&[small(0.0)], too_high), Place::Zoom);
        let too_wide = area(0.0, 25.0, 1441.0, 700.0);
        assert_eq!(place(&[small(0.0)], too_wide), Place::Zoom);
        // the last one that fits
        let just = area(0.0, 0.0, 1440.0, 875.0);
        assert_eq!(place(&[small(70.0)], just), Place::Move(0.0, 25.0));
    }

    // W1 (REQ-WIN-02 a)
    #[test]
    fn a_window_that_is_in_the_middle_already_is_not_moved() {
        let at = |x, y| place(&[small(0.0)], area(x, y, 1280.0, 828.0));
        for (x, y) in [(80.0, 48.0), (90.0, 58.0), (70.0, 38.0)] {
            assert_eq!(at(x, y), Place::Stay, "{x} {y}");
        }
        assert_eq!(at(91.0, 48.0), Place::Move(80.0, 48.0));
        assert_eq!(at(80.0, 37.0), Place::Move(80.0, 48.0));
    }

    // W2 (REQ-WIN-03)
    #[test]
    fn a_window_the_game_took_back_is_put_once_more_and_never_again() {
        let first = area(0.0, 25.0, 1280.0, 720.0);
        let moves = |window: Area, later: Option<Area>| {
            let mut moves = Vec::new();
            put_in_the_middle(&[small(0.0)], window, |x, y| moves.push((x, y)), || later);
            moves
        };
        let middle = (80.0, 102.0);
        assert_eq!(moves(first, Some(first)), [middle, middle]);
        // where it was put, moved by the person, or gone
        let stayed = area(80.0, 102.0, 1280.0, 720.0);
        assert_eq!(moves(first, Some(stayed)), [middle]);
        let by_hand = area(0.0, 26.0, 1280.0, 720.0);
        assert_eq!(moves(first, Some(by_hand)), [middle]);
        assert_eq!(moves(first, None), [middle]);
        // back, and smaller now: the middle for that size
        let smaller = area(0.0, 25.0, 1000.0, 700.0);
        assert_eq!(moves(first, Some(smaller)), [middle, (220.0, 112.0)]);
        // nothing to do: not moved at all
        assert!(moves(stayed, Some(stayed)).is_empty());
    }

    // W6 (REQ-WIN-02 c)
    #[test]
    fn a_window_stays_on_the_display_that_shows_the_largest_part_of_it() {
        let right = Display {
            whole: area(1440.0, 0.0, 1920.0, 1080.0),
            usable: area(1440.0, 25.0, 1920.0, 1055.0),
        };
        let left = Display {
            whole: area(-1920.0, -100.0, 1920.0, 1080.0),
            usable: area(-1920.0, -75.0, 1920.0, 1055.0),
        };
        let displays = [small(0.0), right, left];
        let at = |x, y| place(&displays, area(x, y, 1280.0, 720.0));
        assert_eq!(at(1440.0, 25.0), Place::Move(1760.0, 192.0));
        assert_eq!(at(-1920.0, -75.0), Place::Move(-1600.0, 92.0));
        // over two displays: the one with the larger part
        assert_eq!(at(700.0, 25.0), Place::Move(80.0, 102.0));
        assert_eq!(at(900.0, 25.0), Place::Move(1760.0, 192.0));
        // on none
        assert_eq!(at(9000.0, 0.0), Place::Stay);
        assert_eq!(place(&[], area(0.0, 0.0, 9.0, 9.0)), Place::Stay);
    }

    /// The display with a notch, with a Dock that leaves `usable`.
    fn notched(usable: Area) -> Display {
        Display {
            whole: area(0.0, 0.0, 1512.0, 982.0),
            usable,
        }
    }

    // W8 (Q-04, REQ-WIN-02 c)
    #[test]
    fn a_window_much_bigger_than_the_screen_is_zoomed_and_not_left_alone() {
        let huge = |x, y| area(x, y, 3840.0, 2160.0);
        let dock_below = notched(area(0.0, 38.0, 1512.0, 864.0));
        let beside = Display {
            whole: area(1440.0, 0.0, 1920.0, 1080.0),
            usable: area(1440.0, 25.0, 1920.0, 1055.0),
        };
        let both = [small(0.0), beside];
        let places = [
            place(&[dock_below], huge(0.0, 38.0)),
            // its corner and its middle are on no display
            place(&[small(0.0)], huge(-10.0, 30.0)),
            place(&both, huge(0.0, 25.0)),
        ];
        assert_eq!(places, [Place::Zoom; 3], "W8a, W8b, W8c");
    }

    // W8d (REQ-WIN-02 c, guard)
    #[test]
    fn a_window_mostly_on_a_bigger_display_goes_to_its_middle() {
        let bigger = Display {
            whole: area(1440.0, 0.0, 3840.0, 2160.0),
            usable: area(1440.0, 25.0, 3840.0, 2135.0),
        };
        let window = area(0.0, 25.0, 3200.0, 1800.0);
        assert_eq!(
            place(&[small(0.0), bigger], window),
            Place::Move(1760.0, 192.0)
        );
    }

    // W9 (REQ-WIN-02)
    #[test]
    fn a_window_too_wide_for_a_dock_at_the_side_stands_away_from_the_dock() {
        let left = notched(area(80.0, 38.0, 1432.0, 944.0));
        let right = notched(area(0.0, 38.0, 1432.0, 944.0));
        let places = [
            place(&[left], area(0.0, 38.0, 1480.0, 828.0)),
            place(&[right], area(20.0, 38.0, 1480.0, 828.0)),
        ];
        let away = [Place::Move(32.0, 96.0), Place::Move(0.0, 96.0)];
        assert_eq!(places, away, "W9a, W9b");
    }

    // W10 (REQ-WIN-02 a)
    #[test]
    fn a_window_near_its_place_is_moved_when_a_part_of_it_is_hidden() {
        // the title bar is under the menu bar
        let hidden = area(80.0, 15.0, 1280.0, 828.0);
        assert_eq!(place(&[small(70.0)], hidden), Place::Move(80.0, 25.0));
        let seen = area(80.0, 30.0, 1280.0, 828.0);
        assert_eq!(place(&[small(70.0)], seen), Place::Stay);
    }

    // W10c (REQ-WIN-02 a)
    #[test]
    fn a_window_near_its_place_is_moved_when_its_side_is_off_the_display() {
        let off = area(-8.0, 112.0, 1440.0, 700.0);
        assert_eq!(place(&[small(0.0)], off), Place::Move(0.0, 112.0));
    }

    // ---- What only the source shows: the calls to macOS need a game ----

    /// The macOS body of the function `name`, without comments and on one line.
    fn body_of(name: &str) -> String {
        let source = include_str!("front.rs");
        let start = format!("pub fn {name}(");
        let lines = source.lines().skip_while(|l| !l.starts_with(&start));
        let code = lines.take_while(|l| *l != "}").map(str::trim);
        let code: Vec<_> = code.filter(|l| !l.starts_with("//")).collect();
        code.join(" ")
    }

    // W5 (REQ-WIN-03)
    #[test]
    fn the_raise_centres_only_when_it_is_told_to() {
        let raise = body_of("raise_wine_game");
        assert!(raise.contains(
            "if centre { std::thread::sleep(Duration::from_millis(1000)); \
             center_window(game, asked.as_deref()); }"
        ));
        assert_eq!(raise.matches("center_window(").count(), 1);
    }

    // R3 (REQ-FRONT-01)
    #[test]
    fn the_zoom_takes_its_app_only_with_the_proof() {
        let zoom = body_of("zoom_wine_window");
        assert!(zoom.contains("let Some(pid) = choose_for_zoom(&wine_apps(), &ours) else {"));
        assert!(zoom.contains("AXUIElementCreateApplication(pid as i32)"));
        assert_eq!(zoom.matches("wine_apps()").count(), 1);
        assert_eq!(zoom.matches("AXUIElementCreateApplication(").count(), 2);
    }

    // W7 (REQ-WIN-02 d)
    #[test]
    fn the_wait_for_a_window_to_centre_asks_whether_the_game_still_runs() {
        let zoom = body_of("zoom_wine_window");
        for step in [
            "let go_on = || centre.as_ref().is_none_or(|c| (c.still_runs)());",
            "look_until_done(waits(centre.is_some()), std::thread::sleep, go_on,",
        ] {
            assert!(zoom.contains(step), "{step}");
        }
    }

    // W7 (REQ-WIN-02 d, REQ-WIN-09)
    #[test]
    fn the_window_is_waited_for_ten_minutes_only_when_it_is_to_be_centred() {
        let looks = |centre: bool| {
            let (mut slept, mut looks) = (Duration::ZERO, 0);
            look_until_done(
                waits(centre),
                |d| slept += d,
                || true,
                || {
                    looks += 1;
                    false
                },
            );
            (slept.as_secs(), looks)
        };
        assert_eq!(looks(false), (90, 180));
        assert_eq!(looks(true), (600, 180 + 255));
    }

    // W7
    #[test]
    fn the_wait_ends_with_the_window_or_when_the_game_no_longer_runs() {
        let mut looks = 0;
        let third = || {
            looks += 1;
            looks == 3
        };
        look_until_done(waits(true), |_| {}, || true, third);
        assert_eq!(looks, 3);
        let slept = std::cell::Cell::new(0);
        let mut looks = 0;
        let look = || {
            looks += 1;
            false
        };
        // another game was started while it slept for the fifth time: no look any more
        let sleep = |_| slept.set(slept.get() + 1);
        look_until_done(waits(true), sleep, || slept.get() < 5, look);
        assert_eq!((slept.get(), looks), (5, 4));
    }
}
