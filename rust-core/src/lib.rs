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
        env.new_string("Chat Online Rust Core v3.2-rust")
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
        if len == 0 { return Vec::new(); }
        let mut buf = vec![0i32; len];
        let _ = env.get_int_array_region(arr, 0, &mut buf);
        buf
    }
}

// =========================================================================
// iOS C-ABI FFI + Embedded Rust Local HTTP Server
// =========================================================================
#[cfg(target_os = "ios")]
mod ios_ffi {
    use super::smtp;
    use serde::Deserialize;
    use serde_json::json;
    use std::ffi::CStr;
    use std::os::raw::c_char;
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use std::thread;
    use tiny_http::{Header, Method, Response, Server, StatusCode};

    static IOS_PORT: OnceLock<u16> = OnceLock::new();

    #[derive(Deserialize)]
    struct OtpReq {
        email: String,
        #[serde(alias = "otp")]
        code: String,
        #[serde(default)]
        purpose: String,
        #[serde(rename = "recipientName", default)]
        recipient_name: String,
    }

    fn cstr_to_string(ptr: *const c_char) -> String {
        if ptr.is_null() { return String::new(); }
        unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
    }

    fn hdr(k: &str, v: &str) -> Header {
        Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
    }

    fn respond_bytes(data: Vec<u8>, ct: &str, status: u16) -> Response<std::io::Cursor<Vec<u8>>> {
        Response::from_data(data)
            .with_status_code(StatusCode(status))
            .with_header(hdr("Content-Type", ct))
            .with_header(hdr("Cache-Control", "no-cache"))
            .with_header(hdr("Access-Control-Allow-Origin", "*"))
    }

    fn mime_for(path: &str) -> &'static str {
        if path.ends_with(".html") { "text/html; charset=utf-8" }
        else if path.ends_with(".js") { "application/javascript; charset=utf-8" }
        else if path.ends_with(".css") { "text/css; charset=utf-8" }
        else if path.ends_with(".png") { "image/png" }
        else if path.ends_with(".json") { "application/json; charset=utf-8" }
        else { "application/octet-stream" }
    }

    #[no_mangle]
    pub extern "C" fn rust_start_ios_server(
        assets_dir: *const c_char,
        firebase_api_key: *const c_char,
    ) -> u16 {
        let dir = PathBuf::from(cstr_to_string(assets_dir));
        let api_key = cstr_to_string(firebase_api_key);
        *IOS_PORT.get_or_init(|| {
            let server = Server::http("127.0.0.1:46281")
                .or_else(|_| Server::http("127.0.0.1:0"))
                .expect("Failed to bind iOS local Rust server");
            let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(46281);

            thread::spawn(move || {
                for mut req in server.incoming_requests() {
                    let raw = req.url().to_string();
                    let path = raw.split('?').next().unwrap_or("/");
                    let method = req.method().clone();

                    if method == Method::Options {
                        let _ = req.respond(
                            Response::from_data(Vec::<u8>::new())
                                .with_status_code(StatusCode(204))
                                .with_header(hdr("Access-Control-Allow-Origin", "*"))
                                .with_header(hdr("Access-Control-Allow-Methods", "GET, POST, OPTIONS"))
                                .with_header(hdr("Access-Control-Allow-Headers", "Content-Type")),
                        );
                        continue;
                    }

                    let resp = match (method, path) {
                        (Method::Get, "/config.js") => {
                            let pkg = option_env!("APP_PACKAGE_ID").unwrap_or("com.chatonline.io").trim();
                            let proj = option_env!("FIREBASE_PROJECT_ID").unwrap_or("chat-online-rust-747").trim();
                            let sender = option_env!("FIREBASE_SENDER_ID").unwrap_or("573246024457").trim();
                            let web_app_id = option_env!("FIREBASE_WEB_APP_ID").unwrap_or("1:573246024457:web:ac67a5a62b40206956c1d8").trim();
                            let cfg = format!(
                                "window.CHAT_ONLINE_CONFIG = {{ siteDomain: {:?}, appVersion: \"3.2-rust\", firebase: {{ apiKey: {:?}, authDomain: {:?}, projectId: {:?}, storageBucket: {:?}, messagingSenderId: {:?}, appId: {:?} }} }};",
                                pkg, api_key, format!("{}.firebaseapp.com", proj), proj, format!("{}.firebasestorage.app", proj), sender, web_app_id
                            );
                            respond_bytes(cfg.into_bytes(), "application/javascript; charset=utf-8", 200)
                        }
                        (Method::Post, "/api/send-otp.php") | (Method::Post, "/api/send-otp") => {
                            let mut body = String::new();
                            let _ = req.as_reader().read_to_string(&mut body);
                            match serde_json::from_str::<OtpReq>(&body) {
                                Ok(p) => match smtp::send_otp_email(&p.email, &p.code, &p.purpose, &p.recipient_name) {
                                    Ok(()) => respond_bytes(json!({"ok": true}).to_string().into_bytes(), "application/json", 200),
                                    Err(e) => respond_bytes(json!({"ok": false, "error": e}).to_string().into_bytes(), "application/json", 500),
                                },
                                Err(e) => respond_bytes(json!({"ok": false, "error": e.to_string()}).to_string().into_bytes(), "application/json", 400),
                            }
                        }
                        (Method::Get, rel) => {
                            let clean = if rel == "/" { "index.html" } else { rel.trim_start_matches('/') };
                            let target = dir.join(clean);
                            match std::fs::read(&target) {
                                Ok(bytes) => respond_bytes(bytes, mime_for(clean), 200),
                                Err(_) => respond_bytes(b"Not Found".to_vec(), "text/plain", 404),
                            }
                        }
                        _ => respond_bytes(b"Method Not Allowed".to_vec(), "text/plain", 405),
                    };
                    let _ = req.respond(resp);
                }
            });
            port
        })
    }
}
