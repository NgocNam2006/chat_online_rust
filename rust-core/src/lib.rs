pub mod security;
pub mod server;
pub mod smtp;
pub mod tienlen;
pub mod wallet;

use jni::objects::JClass;
use jni::sys::jint;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_chatonline_io_RustBridge_startServer(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    server::start_embedded_server() as jint
}
