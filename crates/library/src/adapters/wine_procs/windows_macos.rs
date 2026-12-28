//! macOS only: the Mac's list of windows (STEAM-STARTING-1, tech design section 2; PC-HANDOFF-1,
//! section 9), through CoreGraphics. Owner, layer, size, transparency and visibility are read. A
//! window's title, its owner's name and its picture are never asked for, so macOS needs no
//! permission for it.

use std::ffi::c_void;

type CfRef = *const c_void;

/// One window of the list. No title, and no owner's name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MacWindow {
    pub pid: u32,
    /// 0 for a normal window; menus, floating windows and menu-bar items have others.
    pub layer: i32,
    pub width: f64,
    pub height: f64,
    /// 0 is fully transparent.
    pub alpha: f64,
    /// Not minimised, not hidden, and on the Space that is shown.
    pub on_screen: bool,
}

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
pub fn windows() -> Option<Vec<MacWindow>> {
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
