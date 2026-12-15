pub mod auth;
pub mod doden;
pub mod firestore;
pub mod security;
pub mod smtp;
pub mod social;
pub mod tienlen;
pub mod utils;
pub mod wallet;

pub const ENGINE_VERSION: &str = "Chat Online Rust Core v3.5.2-rust";

// =========================================================================
// Android JNI Exports (libchat_online_rust.so)
// =========================================================================
#[cfg(target_os = "android")]
mod android_jni {
    use super::{auth, doden, firestore, security, smtp, social, tienlen, utils, wallet, ENGINE_VERSION};
    use jni::objects::{JClass, JIntArray, JString};
    use jni::sys::{jboolean, jdouble, jint, jintArray, jlong, jstring, JNI_FALSE, JNI_TRUE};
    use jni::JNIEnv;

    fn jstr(env: &mut JNIEnv, s: &JString) -> String {
        env.get_string(s).map(|v| v.into()).unwrap_or_default()
    }

    fn out_str(env: &JNIEnv, s: impl AsRef<str>) -> jstring {
        env.new_string(s.as_ref())
            .map(|v| v.into_raw())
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

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeEngineVersion(
        env: JNIEnv,
        _class: JClass,
    ) -> jstring {
        out_str(&env, ENGINE_VERSION)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeVerifyTotp(
        mut env: JNIEnv,
        _class: JClass,
        secret: JString,
        code: JString,
    ) -> jboolean {
        let sec = jstr(&mut env, &secret);
        let cod = jstr(&mut env, &code);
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
        let to = jstr(&mut env, &to_email);
        let cod = jstr(&mut env, &code);
        let purp = jstr(&mut env, &purpose);
        let rname = jstr(&mut env, &recipient_name);
        let out = match smtp::send_otp_email(&to, &cod, &purp, &rname) {
            Ok(()) => String::new(),
            Err(e) => e,
        };
        out_str(&env, out)
    }

    // --- Auth & Crypto ---
    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeSha256Hex(
        mut env: JNIEnv,
        _class: JClass,
        input: JString,
    ) -> jstring {
        let s = jstr(&mut env, &input);
        out_str(&env, auth::sha256_hex(&s))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeGenerateOtp(
        env: JNIEnv,
        _class: JClass,
        seed_ms: jlong,
    ) -> jstring {
        out_str(&env, auth::generate_otp(seed_ms))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeGenerateTotpSecret(
        env: JNIEnv,
        _class: JClass,
        seed_ms: jlong,
    ) -> jstring {
        out_str(&env, auth::generate_totp_secret(seed_ms))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeValidateRegister(
        mut env: JNIEnv,
        _class: JClass,
        username: JString,
        display_name: JString,
        email: JString,
        password: JString,
        require_email: jboolean,
    ) -> jstring {
        let u = jstr(&mut env, &username);
        let d = jstr(&mut env, &display_name);
        let e = jstr(&mut env, &email);
        let p = jstr(&mut env, &password);
        let res = match auth::validate_register(&u, &d, &e, &p, require_email != 0) {
            Ok(ok_json) => format!("{{\"ok\":true,\"data\":{}}}", ok_json),
            Err(err) => serde_json::json!({ "ok": false, "error": err }).to_string(),
        };
        out_str(&env, res)
    }

    // --- Wallet & Voucher ---
    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativePlanCoinTransfer(
        mut env: JNIEnv,
        _class: JClass,
        sender_id: JString,
        sender_name: JString,
        sender_balance: jdouble,
        target_id: JString,
        target_name: JString,
        amount: jdouble,
        note: JString,
        now_ms: jlong,
    ) -> jstring {
        let sid = jstr(&mut env, &sender_id);
        let sn = jstr(&mut env, &sender_name);
        let tid = jstr(&mut env, &target_id);
        let tn = jstr(&mut env, &target_name);
        let nt = jstr(&mut env, &note);
        out_str(&env, wallet::plan_coin_transfer(&sid, &sn, sender_balance, &tid, &tn, amount, &nt, now_ms))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeGetMembershipPlans(
        env: JNIEnv,
        _class: JClass,
    ) -> jstring {
        out_str(&env, wallet::get_membership_plans_json())
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativePlanMembershipPurchase(
        mut env: JNIEnv,
        _class: JClass,
        user_id: JString,
        username: JString,
        current_tier: JString,
        target_tier: JString,
        duration_months: jint,
        current_balance: jdouble,
        now_ms: jlong,
    ) -> jstring {
        let uid = jstr(&mut env, &user_id);
        let uname = jstr(&mut env, &username);
        let ctier = jstr(&mut env, &current_tier);
        let ttier = jstr(&mut env, &target_tier);
        out_str(&env, wallet::plan_membership_purchase(&uid, &uname, &ctier, &ttier, duration_months, current_balance, now_ms))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeFormatMembershipExpiry(
        mut env: JNIEnv,
        _class: JClass,
        tier: JString,
        expires_at_ms: jlong,
        now_ms: jlong,
    ) -> jstring {
        let t = jstr(&mut env, &tier);
        out_str(&env, wallet::format_membership_expiry_json(&t, expires_at_ms, now_ms))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativePlanMembershipCancel(
        mut env: JNIEnv,
        _class: JClass,
        user_id: JString,
        username: JString,
        current_tier: JString,
        now_ms: jlong,
    ) -> jstring {
        let uid = jstr(&mut env, &user_id);
        let uname = jstr(&mut env, &username);
        let ctier = jstr(&mut env, &current_tier);
        out_str(&env, wallet::plan_membership_cancel(&uid, &uname, &ctier, now_ms))
    }

    // --- Games: Đỏ Đen & Tiến Lên ---
    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeDoDenRoundState(
        env: JNIEnv,
        _class: JClass,
        now_ms: jlong,
    ) -> jstring {
        out_str(&env, doden::round_state_json(now_ms))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeDoDenSettleBet(
        mut env: JNIEnv,
        _class: JClass,
        bet_side: JString,
        bet_amount: jdouble,
        d1: jint,
        d2: jint,
        d3: jint,
        player_name: JString,
    ) -> jstring {
        let side = jstr(&mut env, &bet_side);
        let pname = jstr(&mut env, &player_name);
        out_str(&env, doden::settle_bet_json(&side, bet_amount, d1, d2, d3, &pname))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeTienLenDealHands(
        env: JNIEnv,
        _class: JClass,
        num_players: jint,
        seed_ms: jlong,
    ) -> jstring {
        out_str(&env, tienlen::deal_hands_json(num_players.max(2) as usize, seed_ms as u64))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeTienLenCalcPayouts(
        env: JNIEnv,
        _class: JClass,
        bet_amount: jdouble,
        num_players: jint,
    ) -> jstring {
        out_str(&env, tienlen::calc_rank_payouts_json(bet_amount, num_players.max(2) as usize))
    }

    // --- Social, Admin & Utils ---
    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeMakePrivateChatId(
        mut env: JNIEnv,
        _class: JClass,
        uid_a: JString,
        uid_b: JString,
    ) -> jstring {
        let a = jstr(&mut env, &uid_a);
        let b = jstr(&mut env, &uid_b);
        out_str(&env, social::make_private_chat_id(&a, &b))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeCheckAccessPolicy(
        mut env: JNIEnv,
        _class: JClass,
        role: JString,
        is_banned: jboolean,
        maint: jboolean,
        maint_msg: JString,
    ) -> jstring {
        let r = jstr(&mut env, &role);
        let mm = jstr(&mut env, &maint_msg);
        out_str(&env, social::check_access_policy(&r, is_banned != 0, maint != 0, &mm))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeBuildVietQrUrl(
        mut env: JNIEnv,
        _class: JClass,
        bank_bin: JString,
        account_no: JString,
        account_name: JString,
        amount: jlong,
        add_info: JString,
    ) -> jstring {
        let bin = jstr(&mut env, &bank_bin);
        let acc = jstr(&mut env, &account_no);
        let name = jstr(&mut env, &account_name);
        let info = jstr(&mut env, &add_info);
        out_str(&env, utils::build_vietqr_url(&bin, &acc, &name, amount, &info))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeFormatCoin(
        env: JNIEnv,
        _class: JClass,
        amount: jlong,
    ) -> jstring {
        out_str(&env, utils::format_coin(amount))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeSolarToLunar(
        env: JNIEnv,
        _class: JClass,
        dd: jint,
        mm: jint,
        yy: jint,
    ) -> jstring {
        out_str(&env, utils::solar_to_lunar_json(dd, mm, yy))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeCheckGithubUpdate(
        mut env: JNIEnv,
        _class: JClass,
        repo: JString,
        current_version: JString,
        platform: JString,
    ) -> jstring {
        let r = jstr(&mut env, &repo);
        let cv = jstr(&mut env, &current_version);
        let pl = jstr(&mut env, &platform);
        out_str(&env, utils::check_github_update_json(&r, &cv, &pl))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_chatonline_io_data_RustCoreBridge_nativeFirestoreGetDoc(
        mut env: JNIEnv,
        _class: JClass,
        project_id: JString,
        api_key: JString,
        doc_path: JString,
    ) -> jstring {
        let pid = jstr(&mut env, &project_id);
        let key = jstr(&mut env, &api_key);
        let path = jstr(&mut env, &doc_path);
        let out = firestore::fs_get_doc(&pid, &key, &path).unwrap_or_else(|e| serde_json::json!({ "error": e }).to_string());
        out_str(&env, out)
    }
}

// =========================================================================
// Universal C-ABI FFI Exports for iOS (libchat_online_rust.a) & Native DLLs
// =========================================================================
#[cfg(not(target_os = "android"))]
mod native_ffi {
    use super::{auth, doden, firestore, security, smtp, social, tienlen, utils, wallet, ENGINE_VERSION};
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;
    use std::panic::catch_unwind;

    fn cstr(ptr: *const c_char) -> String {
        if ptr.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
    }

    fn ret_str(s: String) -> *mut c_char {
        CString::new(s)
            .unwrap_or_else(|_| CString::new("").unwrap())
            .into_raw()
    }

    #[no_mangle]
    pub extern "C" fn rust_engine_version() -> *mut c_char {
        ret_str(ENGINE_VERSION.to_string())
    }

    #[no_mangle]
    pub extern "C" fn rust_free_string(ptr: *mut c_char) {
        if !ptr.is_null() {
            unsafe {
                let _ = CString::from_raw(ptr);
            }
        }
    }

    // --- Auth & Security ---
    #[no_mangle]
    pub extern "C" fn rust_sha256_hex(input: *const c_char) -> *mut c_char {
        let s = cstr(input);
        ret_str(catch_unwind(|| auth::sha256_hex(&s)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_verify_totp(secret: *const c_char, code: *const c_char) -> bool {
        let s = cstr(secret);
        let c = cstr(code);
        catch_unwind(|| security::verify_totp(&s, &c)).unwrap_or(false)
    }

    #[no_mangle]
    pub extern "C" fn rust_generate_otp(seed_ms: i64) -> *mut c_char {
        ret_str(catch_unwind(|| auth::generate_otp(seed_ms)).unwrap_or_else(|_| "000000".to_string()))
    }

    #[no_mangle]
    pub extern "C" fn rust_generate_totp_secret(seed_ms: i64) -> *mut c_char {
        ret_str(catch_unwind(|| auth::generate_totp_secret(seed_ms)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_validate_register(
        username: *const c_char,
        display_name: *const c_char,
        email: *const c_char,
        password: *const c_char,
        require_email: bool,
    ) -> *mut c_char {
        let (u, d, e, p) = (cstr(username), cstr(display_name), cstr(email), cstr(password));
        let out = catch_unwind(|| match auth::validate_register(&u, &d, &e, &p, require_email) {
            Ok(ok_json) => format!("{{\"ok\":true,\"data\":{}}}", ok_json),
            Err(err) => serde_json::json!({ "ok": false, "error": err }).to_string(),
        })
        .unwrap_or_else(|_| "{\"ok\":false,\"error\":\"Rust panic\"}".to_string());
        ret_str(out)
    }

    #[no_mangle]
    pub extern "C" fn rust_create_guest_profile(now_ms: i64) -> *mut c_char {
        ret_str(catch_unwind(|| auth::create_guest_profile_json(now_ms)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_send_otp_email(
        to_email: *const c_char,
        code: *const c_char,
        purpose: *const c_char,
        recipient_name: *const c_char,
    ) -> *mut c_char {
        let (to, c, p, r) = (cstr(to_email), cstr(code), cstr(purpose), cstr(recipient_name));
        let res = catch_unwind(|| smtp::send_otp_email(&to, &c, &p, &r))
            .unwrap_or_else(|_| Err("Rust SMTP panic".to_string()));
        match res {
            Ok(()) => ret_str(String::new()),
            Err(e) => ret_str(e),
        }
    }

    // --- Wallet & Voucher ---
    #[no_mangle]
    pub extern "C" fn rust_plan_coin_transfer(
        sender_id: *const c_char,
        sender_name: *const c_char,
        sender_balance: f64,
        target_id: *const c_char,
        target_name: *const c_char,
        amount: f64,
        note: *const c_char,
        now_ms: i64,
    ) -> *mut c_char {
        let (sid, sn, tid, tn, nt) = (cstr(sender_id), cstr(sender_name), cstr(target_id), cstr(target_name), cstr(note));
        let out = catch_unwind(|| wallet::plan_coin_transfer(&sid, &sn, sender_balance, &tid, &tn, amount, &nt, now_ms))
            .unwrap_or_else(|_| "{\"ok\":false,\"error\":\"Rust panic\"}".to_string());
        ret_str(out)
    }

    #[no_mangle]
    pub extern "C" fn rust_get_membership_plans() -> *mut c_char {
        ret_str(catch_unwind(wallet::get_membership_plans_json).unwrap_or_else(|_| "[]".to_string()))
    }

    #[no_mangle]
    pub extern "C" fn rust_plan_membership_purchase(
        user_id: *const c_char,
        username: *const c_char,
        current_tier: *const c_char,
        target_tier: *const c_char,
        duration_months: i32,
        current_balance: f64,
        now_ms: i64,
    ) -> *mut c_char {
        let (uid, uname, ctier, ttier) = (cstr(user_id), cstr(username), cstr(current_tier), cstr(target_tier));
        let out = catch_unwind(|| wallet::plan_membership_purchase(&uid, &uname, &ctier, &ttier, duration_months, current_balance, now_ms))
            .unwrap_or_else(|_| "{\"ok\":false,\"error\":\"Rust panic\"}".to_string());
        ret_str(out)
    }

    #[no_mangle]
    pub extern "C" fn rust_format_membership_expiry(
        tier: *const c_char,
        expires_at_ms: i64,
        now_ms: i64,
    ) -> *mut c_char {
        let t = cstr(tier);
        let out = catch_unwind(|| wallet::format_membership_expiry_json(&t, expires_at_ms, now_ms))
            .unwrap_or_else(|_| "{\"status\":\"FREE\",\"remainingText\":\"Vĩnh viễn (Gói FREE)\"}".to_string());
        ret_str(out)
    }

    #[no_mangle]
    pub extern "C" fn rust_plan_membership_cancel(
        user_id: *const c_char,
        username: *const c_char,
        current_tier: *const c_char,
        now_ms: i64,
    ) -> *mut c_char {
        let (uid, uname, ctier) = (cstr(user_id), cstr(username), cstr(current_tier));
        let out = catch_unwind(|| wallet::plan_membership_cancel(&uid, &uname, &ctier, now_ms))
            .unwrap_or_else(|_| "{\"ok\":false,\"error\":\"Rust panic\"}".to_string());
        ret_str(out)
    }

    // --- Games: Đỏ Đen & Tiến Lên ---
    #[no_mangle]
    pub extern "C" fn rust_doden_round_state(now_ms: i64) -> *mut c_char {
        ret_str(catch_unwind(|| doden::round_state_json(now_ms)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_doden_settle_bet(
        bet_side: *const c_char,
        bet_amount: f64,
        d1: i32,
        d2: i32,
        d3: i32,
        player_name: *const c_char,
    ) -> *mut c_char {
        let (side, pname) = (cstr(bet_side), cstr(player_name));
        ret_str(catch_unwind(|| doden::settle_bet_json(&side, bet_amount, d1, d2, d3, &pname)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_tienlen_can_beat(
        play_ptr: *const i32,
        play_len: usize,
        table_ptr: *const i32,
        table_len: usize,
    ) -> bool {
        let play = if play_ptr.is_null() || play_len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(play_ptr, play_len) } };
        let table = if table_ptr.is_null() || table_len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(table_ptr, table_len) } };
        catch_unwind(|| tienlen::can_beat(play, table)).unwrap_or(false)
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
        let hand = if hand_ptr.is_null() || hand_len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(hand_ptr, hand_len) } };
        let table = if table_ptr.is_null() || table_len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(table_ptr, table_len) } };
        let mv = catch_unwind(|| tienlen::choose_bot_move(hand, table)).unwrap_or_default();
        let n = mv.len().min(out_cap);
        if !out_ptr.is_null() && n > 0 {
            unsafe { std::ptr::copy_nonoverlapping(mv.as_ptr(), out_ptr, n); }
        }
        n
    }

    #[no_mangle]
    pub extern "C" fn rust_tienlen_deal_hands(num_players: i32, seed_ms: i64) -> *mut c_char {
        ret_str(catch_unwind(|| tienlen::deal_hands_json(num_players.max(2) as usize, seed_ms as u64)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_tienlen_calc_payouts(bet_amount: f64, num_players: i32) -> *mut c_char {
        ret_str(catch_unwind(|| tienlen::calc_rank_payouts_json(bet_amount, num_players.max(2) as usize)).unwrap_or_default())
    }

    // --- Social, Admin & Utils ---
    #[no_mangle]
    pub extern "C" fn rust_make_private_chat_id(uid_a: *const c_char, uid_b: *const c_char) -> *mut c_char {
        let (a, b) = (cstr(uid_a), cstr(uid_b));
        ret_str(catch_unwind(|| social::make_private_chat_id(&a, &b)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_check_access_policy(
        role: *const c_char,
        is_banned: bool,
        maint: bool,
        maint_msg: *const c_char,
    ) -> *mut c_char {
        let (r, mm) = (cstr(role), cstr(maint_msg));
        ret_str(catch_unwind(|| social::check_access_policy(&r, is_banned, maint, &mm)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_build_vietqr_url(
        bank_bin: *const c_char,
        account_no: *const c_char,
        account_name: *const c_char,
        amount: i64,
        add_info: *const c_char,
    ) -> *mut c_char {
        let (bin, acc, name, info) = (cstr(bank_bin), cstr(account_no), cstr(account_name), cstr(add_info));
        ret_str(catch_unwind(|| utils::build_vietqr_url(&bin, &acc, &name, amount, &info)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_format_coin(amount: i64) -> *mut c_char {
        ret_str(catch_unwind(|| utils::format_coin(amount)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_solar_to_lunar(dd: i32, mm: i32, yy: i32) -> *mut c_char {
        ret_str(catch_unwind(|| utils::solar_to_lunar_json(dd, mm, yy)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_check_github_update(
        repo: *const c_char,
        current_version: *const c_char,
        platform: *const c_char,
    ) -> *mut c_char {
        let (r, cv, pl) = (cstr(repo), cstr(current_version), cstr(platform));
        ret_str(catch_unwind(|| utils::check_github_update_json(&r, &cv, &pl)).unwrap_or_default())
    }

    #[no_mangle]
    pub extern "C" fn rust_firestore_get_doc(
        project_id: *const c_char,
        api_key: *const c_char,
        doc_path: *const c_char,
    ) -> *mut c_char {
        let (pid, key, path) = (cstr(project_id), cstr(api_key), cstr(doc_path));
        let out = catch_unwind(|| firestore::fs_get_doc(&pid, &key, &path).unwrap_or_else(|e| serde_json::json!({ "error": e }).to_string()))
            .unwrap_or_else(|_| "{\"error\":\"Rust panic\"}".to_string());
        ret_str(out)
    }
}
