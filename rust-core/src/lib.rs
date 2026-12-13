pub mod auth;
pub mod firestore;
pub mod games;
pub mod security;
pub mod server;
pub mod smtp;
pub mod social;
pub mod state;
pub mod tienlen;
pub mod ui;
pub mod wallet;

use jni::objects::JClass;
use jni::sys::jint;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_chatonline_io_MainActivity_startRustEngine(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    server::start_embedded_server() as jint
}
