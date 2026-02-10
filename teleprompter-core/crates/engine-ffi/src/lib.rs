use std::ffi::{CString, c_char};
use std::sync::OnceLock;

use engine::Engine;

pub struct EngineHandle {
    _engine: Engine,
}

fn version_cstring() -> &'static CString {
    static VERSION: OnceLock<CString> = OnceLock::new();
    VERSION.get_or_init(|| {
        CString::new(engine::version()).expect("engine version contains no NUL bytes")
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn engine_version() -> *const c_char {
    version_cstring().as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn engine_create() -> *mut EngineHandle {
    Box::into_raw(Box::new(EngineHandle {
        _engine: Engine::new(),
    }))
}

/// # Safety
///
/// `handle` must be a pointer previously returned by [`engine_create`]. It must not
/// be freed more than once, and must not be used after this call returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_destroy(handle: *mut EngineHandle) {
    if handle.is_null() {
        return;
    }

    // SAFETY: The contract requires a valid pointer returned by engine_create.
    unsafe { drop(Box::from_raw(handle)) };
}
