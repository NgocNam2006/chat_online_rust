pub mod security;
pub mod smtp;
pub mod tienlen;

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
    if security::verify_totp(&sec, &cod) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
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
    if tienlen::can_beat(&play, &table) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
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
