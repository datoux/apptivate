//! Minimal bindings to Carbon's global hotkey API, which has no modern
//! replacement and, unlike an event tap, needs no Accessibility permission.

use std::ffi::c_void;
use std::ptr;

type OSStatus = i32;
type EventHandler = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> OSStatus;

#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct EventHotKeyID {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: EventHandler,
        type_count: usize,
        types: *const EventTypeSpec,
        user_data: *mut c_void,
        out_ref: *mut *mut c_void,
    ) -> OSStatus;
    fn RegisterEventHotKey(
        key_code: u32,
        modifiers: u32,
        id: EventHotKeyID,
        target: *mut c_void,
        options: u32,
        out_ref: *mut *mut c_void,
    ) -> OSStatus;
    fn GetEventParameter(
        event: *mut c_void,
        name: u32,
        wanted_type: u32,
        actual_type: *mut u32,
        buffer_size: usize,
        actual_size: *mut usize,
        data: *mut c_void,
    ) -> OSStatus;
}

const SIGNATURE: u32 = u32::from_be_bytes(*b"aptv");
const EVENT_CLASS_KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const EVENT_HOT_KEY_PRESSED: u32 = 5;
const PARAM_DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
const TYPE_EVENT_HOT_KEY_ID: u32 = u32::from_be_bytes(*b"hkid");
const EVENT_NOT_HANDLED: OSStatus = -9874;

/// Calls `callback` with the hotkey's id on every press. The handler stays
/// installed for the life of the process, so the callback is leaked.
pub fn on_press(callback: impl Fn(u32) + 'static) -> Result<(), String> {
    let callback: Box<dyn Fn(u32)> = Box::new(callback);
    let user_data = Box::into_raw(Box::new(callback)).cast();
    let spec = EventTypeSpec {
        class: EVENT_CLASS_KEYBOARD,
        kind: EVENT_HOT_KEY_PRESSED,
    };
    let status = unsafe {
        InstallEventHandler(
            GetApplicationEventTarget(),
            handle_event,
            1,
            &spec,
            user_data,
            ptr::null_mut(),
        )
    };
    check(status)
}

pub fn register(id: u32, key_code: u32, modifiers: u32) -> Result<(), String> {
    let hotkey_id = EventHotKeyID {
        signature: SIGNATURE,
        id,
    };
    let mut hotkey_ref = ptr::null_mut();
    let status = unsafe {
        RegisterEventHotKey(
            key_code,
            modifiers,
            hotkey_id,
            GetApplicationEventTarget(),
            0,
            &mut hotkey_ref,
        )
    };
    check(status)
}

fn check(status: OSStatus) -> Result<(), String> {
    match status {
        0 => Ok(()),
        -9878 => Err("the shortcut is already taken".into()),
        other => Err(format!("macOS error {other}")),
    }
}

extern "C" fn handle_event(
    _next: *mut c_void,
    event: *mut c_void,
    user_data: *mut c_void,
) -> OSStatus {
    let mut hotkey = EventHotKeyID::default();
    let status = unsafe {
        GetEventParameter(
            event,
            PARAM_DIRECT_OBJECT,
            TYPE_EVENT_HOT_KEY_ID,
            ptr::null_mut(),
            size_of::<EventHotKeyID>(),
            ptr::null_mut(),
            (&raw mut hotkey).cast(),
        )
    };
    if status != 0 || hotkey.signature != SIGNATURE {
        return EVENT_NOT_HANDLED;
    }
    // SAFETY: `on_press` passed a leaked Box<Box<dyn Fn(u32)>> as user_data.
    let callback = unsafe { &*user_data.cast::<Box<dyn Fn(u32)>>() };
    callback(hotkey.id);
    0
}
