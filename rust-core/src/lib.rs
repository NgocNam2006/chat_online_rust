pub mod security;
pub mod smtp;
pub mod tienlen;

// =========================================================================
// Android JNI Exports
// =========================================================================
#[cfg(target_os = "android")]
mod android_jni {
    use super::{security, smtp, tienlen};
    use jni::objects::{JClass, JIntArray, JString};
    use jni::sys::{jboolean, jintArray, jstring, JNI_FALSE, JNI_TRUE};
    use jni::JNIEnv;

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeEngineVersion(
        env: JNIEnv,
        _class: JClass,
    ) -> jstring {
        env.new_string("Chat Online Rust Core v3.1-rust")
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeVerifyTotp(
        mut env: JNIEnv,
        _class: JClass,
        secret: JString,
        code: JString,
    ) -> jboolean {
        let sec: String = env.get_string(&secret).map(|s| s.into()).unwrap_or_default();
        let cod: String = env.get_string(&code).map(|s| s.into()).unwrap_or_default();
        if security::verify_totp(&sec, &cod) { JNI_TRUE } else { JNI_FALSE }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeCanBeat(
        env: JNIEnv,
        _class: JClass,
        play_cards: JIntArray,
        table_cards: JIntArray,
    ) -> jboolean {
        let play = read_int_array(&env, &play_cards);
        let table = read_int_array(&env, &table_cards);
        if tienlen::can_beat(&play, &table) { JNI_TRUE } else { JNI_FALSE }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeChooseBotMove(
        env: JNIEnv,
        _class: JClass,
        hand: JIntArray,
        table_cards: JIntArray,
    ) -> jintArray {
        let h = read_int_array(&env, &hand);
        let t = read_int_array(&env, &table_cards);
        let mv = tienlen::choose_bot_move(&h, &t);
        match env.new_int_array(mv.len() as i32) {
            Ok(arr) => {
                let _ = env.set_int_array_region(&arr, 0, &mv);
                arr.into_raw()
            }
            Err(_) => std::ptr::null_mut(),
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeSendOtpEmail(
        mut env: JNIEnv,
        _class: JClass,
        to_email: JString,
        code: JString,
        purpose: JString,
        recipient_name: JString,
    ) -> jstring {
        let to: String = env.get_string(&to_email).map(|s| s.into()).unwrap_or_default();
        let cod: String = env.get_string(&code).map(|s| s.into()).unwrap_or_default();
        let purp: String = env.get_string(&purpose).map(|s| s.into()).unwrap_or_default();
        let rname: String = env.get_string(&recipient_name).map(|s| s.into()).unwrap_or_default();
        let out = match smtp::send_otp_email(&to, &cod, &purp, &rname) {
            Ok(()) => String::new(),
            Err(e) => e,
        };
        env.new_string(out)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    fn read_int_array(env: &JNIEnv, arr: &JIntArray) -> Vec<i32> {
        let len = env.get_array_length(arr).unwrap_or(0) as usize;
        if len == 0 {
            return Vec::new();
        }
        let mut buf = vec![0i32; len];
        let _ = env.get_int_array_region(arr, 0, &mut buf);
        buf
    }
}

// =========================================================================
// iOS / C-ABI FFI Exports
// =========================================================================
#[cfg(not(target_os = "android"))]
mod ios_ffi {
    use super::{security, smtp, tienlen};
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;

    fn cstr_to_string(ptr: *const c_char) -> String {
        if ptr.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
    }

    fn string_to_cptr(s: String) -> *mut c_char {
        CString::new(s).unwrap_or_else(|_| CString::new("").unwrap()).into_raw()
    }

    #[no_mangle]
    pub extern "C" fn rust_engine_version() -> *mut c_char {
        string_to_cptr("Chat Online Rust Core v3.1-rust (iOS)".to_string())
    }

    #[no_mangle]
    pub extern "C" fn rust_verify_totp(secret: *const c_char, code: *const c_char) -> bool {
        security::verify_totp(&cstr_to_string(secret), &cstr_to_string(code))
    }

    #[no_mangle]
    pub extern "C" fn rust_send_otp_email(
        to_email: *const c_char,
        code: *const c_char,
        purpose: *const c_char,
        recipient_name: *const c_char,
    ) -> *mut c_char {
        let res = smtp::send_otp_email(
            &cstr_to_string(to_email),
            &cstr_to_string(code),
            &cstr_to_string(purpose),
            &cstr_to_string(recipient_name),
        );
        match res {
            Ok(()) => string_to_cptr(String::new()),
            Err(e) => string_to_cptr(e),
        }
    }

    #[no_mangle]
    pub extern "C" fn rust_tienlen_can_beat(
        play_ptr: *const i32,
        play_len: usize,
        table_ptr: *const i32,
        table_len: usize,
    ) -> bool {
        let play = if play_ptr.is_null() || play_len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(play_ptr, play_len) }
        };
        let table = if table_ptr.is_null() || table_len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(table_ptr, table_len) }
        };
        tienlen::can_beat(play, table)
    }

    #[no_mangle]
    pub extern "C" fn rust_tienlen_choose_bot_move(
        hand_ptr: *const i32,
        hand_len: usize,
        table_ptr: *const i32,
        table_len: usize,
        out_ptr: *mut i32,
        out_cap: usize,
    ) -> usize {
        let hand = if hand_ptr.is_null() || hand_len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(hand_ptr, hand_len) }
        };
        let table = if table_ptr.is_null() || table_len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(table_ptr, table_len) }
        };
        let mv = tienlen::choose_bot_move(hand, table);
        let n = mv.len().min(out_cap);
        if !out_ptr.is_null() && n > 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(mv.as_ptr(), out_ptr, n);
            }
        }
        n
    }

    #[no_mangle]
    pub extern "C" fn rust_free_string(ptr: *mut c_char) {
        if !ptr.is_null() {
            unsafe {
                let _ = CString::from_raw(ptr);
            }
        }
    }
}
