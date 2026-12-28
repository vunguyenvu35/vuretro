//! macOS only: the Mac's list of windows and whether a process is a Dock app (STEAM-STARTING-1,
//! tech design section 2), through CoreGraphics and AppKit. Owner, layer, size, transparency and
//! visibility are read. A window's title, its owner's name and its picture are never asked for, so
//! macOS needs no permission for it.

use super::window::MacWindow;
use std::ffi::{c_char, c_void};

type CfRef = *const c_void;

#[repr(C)]
#[derive(Default)]
struct CgRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// `kCGWindowListOptionAll`, without the desktop's own (`kCGWindowListExcludeDesktopElements`).
const LIST_OPTIONS: u32 = 1 << 4;
/// `kCGNullWindowID`.
const NO_WINDOW: u32 = 0;
/// `kCFNumberSInt64Type` and `kCFNumberFloat64Type`.
const NUMBER_I64: isize = 4;
const NUMBER_F64: isize = 6;
/// `NSApplicationActivationPolicyRegular`.
const POLICY_REGULAR: isize = 0;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    static kCGWindowOwnerPID: CfRef;
    static kCGWindowLayer: CfRef;
    static kCGWindowBounds: CfRef;
    static kCGWindowAlpha: CfRef;
    static kCGWindowIsOnscreen: CfRef;
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CfRef;
    fn CGRectMakeWithDictionaryRepresentation(dict: CfRef, rect: *mut CgRect) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: CfRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CfRef, index: isize) -> CfRef;
    fn CFDictionaryGetValue(dict: CfRef, key: CfRef) -> CfRef;
    fn CFNumberGetValue(number: CfRef, kind: isize, value: *mut c_void) -> u8;
    fn CFBooleanGetValue(boolean: CfRef) -> u8;
    fn CFRelease(object: CfRef);
}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> CfRef;
    fn sel_registerName(name: *const c_char) -> CfRef;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}
#[link(name = "AppKit", kind = "framework")]
extern "C" {}

// SAFETY (`integer`, `real`, `entry`): `dict` is a live dictionary of the list, whose values have
// the documented types (CFNumber, CFBoolean, and a dictionary for the bounds); a missing one is
// null and is not used.

unsafe fn integer(dict: CfRef, key: CfRef) -> Option<i64> {
    let number = CFDictionaryGetValue(dict, key);
    let mut value: i64 = 0;
    let to = &mut value as *mut i64 as *mut c_void;
    (!number.is_null() && CFNumberGetValue(number, NUMBER_I64, to) != 0).then_some(value)
}

unsafe fn real(dict: CfRef, key: CfRef) -> Option<f64> {
    let number = CFDictionaryGetValue(dict, key);
    let mut value: f64 = 0.0;
    let to = &mut value as *mut f64 as *mut c_void;
    (!number.is_null() && CFNumberGetValue(number, NUMBER_F64, to) != 0).then_some(value)
}

unsafe fn entry(dict: CfRef) -> Option<MacWindow> {
    let bounds = CFDictionaryGetValue(dict, kCGWindowBounds);
    let mut rect = CgRect::default();
    if bounds.is_null() || !CGRectMakeWithDictionaryRepresentation(bounds, &mut rect) {
        return None;
    }
    let shown = CFDictionaryGetValue(dict, kCGWindowIsOnscreen);
    Some(MacWindow {
        pid: u32::try_from(integer(dict, kCGWindowOwnerPID)?).ok()?,
        layer: i32::try_from(integer(dict, kCGWindowLayer)?).ok()?,
        width: rect.width,
        height: rect.height,
        alpha: real(dict, kCGWindowAlpha).unwrap_or(1.0),
        // the key is there only for a window on screen
        on_screen: !shown.is_null() && CFBooleanGetValue(shown) != 0,
    })
}

/// Every window of the Mac, front to back; `None` when the list cannot be read (it is never empty
/// in a session with a screen).
pub(super) fn windows() -> Option<Vec<MacWindow>> {
    // SAFETY: the call takes two integers; the array it gives is ours to release, and what is
    // read from it is read before that.
    unsafe {
        let list = CGWindowListCopyWindowInfo(LIST_OPTIONS, NO_WINDOW);
        if list.is_null() {
            return None;
        }
        let all: Vec<MacWindow> = (0..CFArrayGetCount(list))
            .filter_map(|i| entry(CFArrayGetValueAtIndex(list, i)))
            .collect();
        CFRelease(list);
        (!all.is_empty()).then_some(all)
    }
}

/// Whether process `pid` is a Dock app now (`activationPolicy` Regular); `false` when macOS does
/// not know it as an app.
pub(super) fn in_dock(pid: u32) -> bool {
    let Ok(pid) = i32::try_from(pid) else {
        return false;
    };
    // SAFETY: Objective-C messages with the exact signatures of the two selectors; nil is checked
    // before it is sent anything, and the pool takes the object that is given.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let class = objc_getClass(c"NSRunningApplication".as_ptr());
        let find: extern "C" fn(CfRef, CfRef, i32) -> CfRef =
            std::mem::transmute(objc_msgSend as *const ());
        let policy: extern "C" fn(CfRef, CfRef) -> isize =
            std::mem::transmute(objc_msgSend as *const ());
        let by_pid = sel_registerName(c"runningApplicationWithProcessIdentifier:".as_ptr());
        let app = if class.is_null() {
            class
        } else {
            find(class, by_pid, pid)
        };
        let regular = !app.is_null()
            && policy(app, sel_registerName(c"activationPolicy".as_ptr())) == POLICY_REGULAR;
        objc_autoreleasePoolPop(pool);
        regular
    }
}
