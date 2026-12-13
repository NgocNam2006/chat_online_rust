use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

async fn tauri_call<T: for<'de> Deserialize<'de>>(cmd: &str, args: Value) -> Result<T, String> {
    let js_args = serde_wasm_bindgen::to_value(&args).map_err(|e| e.to_string())?;
    let res = invoke(cmd, js_args)
        .await
        .map_err(|e| e.as_string().unwrap_or_else(|| format!("{:?}", e)))?;
    serde_wasm_bindgen::from_value(res).map_err(|e| e.to_string())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct UserSession {
    id: String,
    username: String,
    display_name: String,
    email: String,
    role: String,
    avatar_url: String,
    is_guest: bool,
}

fn sfield(v: &Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn ifield(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(|x| x.as_i64()).unwrap_or(0)
}

fn format_coin(n: i64) -> String {
    let neg = n < 0;
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { out.push('.'); }
        out.push(c);
    }
    let f: String = out.chars().rev().collect();
    if neg { format!("-{} Coin", f) } else { format!("{} Coin", f) }
}

fn main() {
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (user, set_user) = signal(Option::<UserSession>::None);
    let (dark, set_dark) = signal(false);
    let (tab, set_tab) = signal("feed".to_string());
    let (toast, set_toast) = signal(Option::<String>::None);
    let (balance, set_balance) = signal(0i64);

    // Auth form signals
    let (is_reg, set_is_reg) = signal(false);
    let (uname, set_uname) = signal(String::new());
    let (dname, set_dname) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (pass, set_pass) = signal(String::new());
    let (otp, set_otp) = signal(String::new());

    // Feature data signals
    let (posts, set_posts) = signal(Vec::<Value>::new());
    let (new_post, set_new_post) = signal(String::new());
    let (chats, set_chats) = signal(Vec::<Value>::new());
    let (new_chat, set_new_chat) = signal(String::new());
    let (groups, set_groups) = signal(Vec::<Value>::new());
    let (pages, set_pages) = signal(Vec::<Value>::new());
    let (users_list, set_users_list) = signal(Vec::<Value>::new());
    let (tx_to, set_tx_to) = signal(String::new());
    let (tx_amt, set_tx_amt) = signal("10000".to_string());
    let (tx_note, set_tx_note) = signal(String::new());
    let (voucher_code, set_voucher_code) = signal(String::new());
    let (doden_amt, set_doden_amt) = signal("10000".to_string());
    let (doden_res, set_doden_res) = signal("Sẵn sàng lắc xí ngầu 20s...".to_string());
    let (totp_sec, set_totp_sec) = signal(String::new());
    let (totp_code, set_totp_code) = signal(String::new());

    let notify = move |msg: String| {
        set_toast.set(Some(msg));
    };

    let refresh_all = move |uid: String| {
        spawn_local(async move {
            if let Ok(w) = tauri_call::<Value>("get_wallet", json!({ "uid": uid })).await {
                set_balance.set(ifield(&w, "balanceVnd"));
            }
            if let Ok(p) = tauri_call::<Vec<Value>>("list_collection", json!({ "name": "social_posts", "limit": 25 })).await {
                set_posts.set(p);
            }
            if let Ok(c) = tauri_call::<Vec<Value>>("list_collection", json!({ "name": "global_chat", "limit": 30 })).await {
                set_chats.set(c);
            }
            if let Ok(g) = tauri_call::<Vec<Value>>("list_collection", json!({ "name": "community_groups", "limit": 25 })).await {
                set_groups.set(g);
            }
            if let Ok(pg) = tauri_call::<Vec<Value>>("list_collection", json!({ "name": "fanpages", "limit": 25 })).await {
                set_pages.set(pg);
            }
            if let Ok(us) = tauri_call::<Vec<Value>>("list_collection", json!({ "name": "users", "limit": 30 })).await {
                set_users_list.set(us);
            }
        });
    };

    // Restore persistent session on launch
    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(Some(u)) = tauri_call::<Option<UserSession>>("get_session", json!({})).await {
                let uid = u.id.clone();
                set_user.set(Some(u));
                refresh_all(uid);
            }
        });
    });

    view! {
        <div class=move || if dark.get() { "dark-root" } else { "light-root" }>
            {move || toast.get().map(|m| view! {
                <div class="toast" on:click=move |_| set_toast.set(None)>{m}</div>
            })}

            {move || match user.get() {
                None => view! {
                    <div class="auth-bg">
                        <div class="auth-box">
                            <div style="text-align:center;margin-bottom:16px">
                                <div style="font-size:40px">"💬"</div>
                                <div style="font-size:26px;font-weight:900;color:#0F172A">"Chat Online Rust"</div>
                                <div class="muted">"Tauri v2 + Leptos Pure Rust • v3.1-rust"</div>
                            </div>
                            <div class="grid2" style="margin-bottom:12px">
                                <button class=move || if !is_reg.get() { "btn btn-indigo" } else { "btn btn-outline" }
                                    on:click=move |_| set_is_reg.set(false)>"Đăng nhập"</button>
                                <button class=move || if is_reg.get() { "btn btn-indigo" } else { "btn btn-outline" }
                                    on:click=move |_| set_is_reg.set(true)>"Đăng ký mới"</button>
                            </div>
                            {move || if is_reg.get() {
                                view! {
                                    <div>
                                        <input class="input" placeholder="Tên hiển thị"
                                            prop:value=move || dname.get()
                                            on:input=move |ev| set_dname.set(event_target_value(&ev)) />
                                        <input class="input" placeholder="Email nhận mã OTP (bắt buộc)"
                                            prop:value=move || email.get()
                                            on:input=move |ev| set_email.set(event_target_value(&ev)) />
                                        <input class="input" placeholder="Tên đăng nhập"
                                            prop:value=move || uname.get()
                                            on:input=move |ev| set_uname.set(event_target_value(&ev)) />
                                        <button class="btn btn-amber" style="width:100%;margin-bottom:8px" on:click=move |_| {
                                            let em = email.get();
                                            let dn = dname.get();
                                            spawn_local(async move {
                                                match tauri_call::<String>("send_otp", json!({ "email": em, "purpose": "register", "recipientName": dn })).await {
                                                    Ok(m) => notify(m),
                                                    Err(e) => notify(format!("Lỗi OTP: {}", e)),
                                                }
                                            });
                                        }>"📧 Gửi mã xác nhận về Email"</button>
                                        <input class="input" placeholder="Nhập mã OTP 6 chữ số"
                                            prop:value=move || otp.get()
                                            on:input=move |ev| set_otp.set(event_target_value(&ev)) />
                                        <input class="input" type="password" placeholder="Mật khẩu (>= 6 ký tự)"
                                            prop:value=move || pass.get()
                                            on:input=move |ev| set_pass.set(event_target_value(&ev)) />
                                        <button class="btn btn-indigo" style="width:100%" on:click=move |_| {
                                            let (u, d, e, p, o) = (uname.get(), dname.get(), email.get(), pass.get(), otp.get());
                                            spawn_local(async move {
                                                match tauri_call::<UserSession>("register_user", json!({ "username": u, "displayName": d, "email": e, "password": p, "otp": o })).await {
                                                    Ok(sess) => { let id = sess.id.clone(); set_user.set(Some(sess)); refresh_all(id); notify("Đăng ký thành công!".into()); }
                                                    Err(err) => notify(err),
                                                }
                                            });
                                        }>"🚀 Hoàn tất đăng ký"</button>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div>
                                        <input class="input" placeholder="Tên đăng nhập"
                                            prop:value=move || uname.get()
                                            on:input=move |ev| set_uname.set(event_target_value(&ev)) />
                                        <input class="input" type="password" placeholder="Mật khẩu"
                                            prop:value=move || pass.get()
                                            on:input=move |ev| set_pass.set(event_target_value(&ev)) />
                                        <button class="btn btn-indigo" style="width:100%" on:click=move |_| {
                                            let (u, p) = (uname.get(), pass.get());
                                            spawn_local(async move {
                                                match tauri_call::<UserSession>("login_user", json!({ "username": u, "password": p })).await {
                                                    Ok(sess) => { let id = sess.id.clone(); set_user.set(Some(sess)); refresh_all(id); notify("Đăng nhập thành công!".into()); }
                                                    Err(err) => notify(err),
                                                }
                                            });
                                        }>"🔐 Đăng nhập"</button>
                                    </div>
                                }.into_any()
                            }}
                            <div style="text-align:center;margin:12px 0" class="muted">"— hoặc —"</div>
                            <button class="btn btn-outline" style="width:100%;border-color:#10B981;color:#059669" on:click=move |_| {
                                spawn_local(async move {
                                    if let Ok(sess) = tauri_call::<UserSession>("login_guest", json!({})).await {
                                        let id = sess.id.clone();
                                        set_user.set(Some(sess));
                                        refresh_all(id);
                                    }
                                });
                            }>"🧭 Vào nhanh bằng chế độ Khách (Guest)"</button>
                        </div>
                    </div>
                }.into_any(),
                Some(_) => {
                    let cur_uid = move || user.get().map(|x| x.id).unwrap_or_default();
                    let cur_name = move || user.get().map(|x| x.display_name).unwrap_or_default();
                    let cur_role = move || user.get().map(|x| x.role).unwrap_or_default();
                    view! {
                        <div>
                            <div class="top-bar">
                                <div class="top-row">
                                    <div class="brand">"Chat Online Rust"</div>
                                    <div class="row">
                                        <span style="font-weight:800;color:#D97706">{move || format!("🪙 {}", format_coin(balance.get()))}</span>
                                        <button class="btn btn-outline" on:click=move |_| set_dark.update(|d| *d = !*d)>
                                            {move || if dark.get() { "☀️ Sáng" } else { "🌙 Tối" }}
                                        </button>
                                        <button class="btn btn-outline" on:click=move |_| refresh_all(cur_uid())>"🔄"</button>
                                        <button class="btn btn-red" on:click=move |_| {
                                            spawn_local(async move { let _ = tauri_call::<()>("logout", json!({})).await; });
                                            set_user.set(None);
                                        }>"Đăng xuất"</button>
                                    </div>
                                </div>
                                <div class="tabs">
                                    <button class=move || if tab.get()=="feed" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("feed".into())>"🏠 Bảng tin"</button>
                                    <button class=move || if tab.get()=="chat" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("chat".into())>"💬 Chat"</button>
                                    <button class=move || if tab.get()=="groups" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("groups".into())>"👥 Cộng đồng"</button>
                                    <button class=move || if tab.get()=="pages" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("pages".into())>"🚩 Trang"</button>
                                    <button class=move || if tab.get()=="orders" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("orders".into())>"🪙 Đơn hàng & Ví"</button>
                                    <button class=move || if tab.get()=="games" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("games".into())>"🎮 Trò chơi"</button>
                                    <button class=move || if tab.get()=="donate" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("donate".into())>"❤️ Donate"</button>
                                    <button class=move || if tab.get()=="settings" {"tab active"} else {"tab"} on:click=move |_| set_tab.set("settings".into())>"⚙️ Bảo mật & Hồ sơ"</button>
                                </div>
                            </div>

                            <div class="wrap">
                                {move || match tab.get().as_str() {
                                    "chat" => view! {
                                        <div class="card">
                                            <h3 style="margin-bottom:10px">"💬 Phòng Chat Tổng (Firebase chat-online-rust-747)"</h3>
                                            <div style="max-height:380px;overflow-y:auto;margin-bottom:10px">
                                                <For each={move || chats.get().into_iter().rev().collect::<Vec<_>>()} key=|m| sfield(m, "_id") let:m>
                                                    <div class="msg"><strong>{sfield(&m, "senderName")}": "</strong>{sfield(&m, "content")}</div>
                                                </For>
                                            </div>
                                            <div class="row">
                                                <input class="input" style="margin:0;flex:1" placeholder="Nhập tin nhắn..."
                                                    prop:value=move || new_chat.get()
                                                    on:input=move |ev| set_new_chat.set(event_target_value(&ev)) />
                                                <button class="btn" on:click=move |_| {
                                                    let txt = new_chat.get();
                                                    let uid = cur_uid();
                                                    spawn_local(async move {
                                                        match tauri_call::<String>("send_chat", json!({ "content": txt })).await {
                                                            Ok(_) => { set_new_chat.set(String::new()); refresh_all(uid); }
                                                            Err(e) => notify(e),
                                                        }
                                                    });
                                                }>"Gửi"</button>
                                            </div>
                                        </div>
                                    }.into_any(),
                                    "orders" => view! {
                                        <div>
                                            <div class="warn">"⚠️ Cảnh báo: đây là tiền ảo không liên quan đến tiền thật, nếu mất tiền chúng tôi không chịu trách nhiệm."</div>
                                            <div class="card">
                                                <h3>{move || format!("🪙 Số dư hiện tại: {}", format_coin(balance.get()))}</h3>
                                                <div class="muted" style="margin:6px 0 12px">"Chuyển Coin cho người dùng khác (tự động ghi lịch sử)"</div>
                                                <input class="input" placeholder="Username người nhận (@username)" prop:value=move || tx_to.get() on:input=move |ev| set_tx_to.set(event_target_value(&ev)) />
                                                <input class="input" placeholder="Số Coin chuyển" prop:value=move || tx_amt.get() on:input=move |ev| set_tx_amt.set(event_target_value(&ev)) />
                                                <input class="input" placeholder="Lời nhắn" prop:value=move || tx_note.get() on:input=move |ev| set_tx_note.set(event_target_value(&ev)) />
                                                <button class="btn btn-green" on:click=move |_| {
                                                    let (to, amt_s, note) = (tx_to.get(), tx_amt.get(), tx_note.get());
                                                    let amt = amt_s.parse::<i64>().unwrap_or(0);
                                                    let uid = cur_uid();
                                                    spawn_local(async move {
                                                        match tauri_call::<String>("transfer_coin", json!({ "toUsername": to, "amount": amt, "note": note })).await {
                                                            Ok(m) => { notify(m); refresh_all(uid); }
                                                            Err(e) => notify(e),
                                                        }
                                                    });
                                                }>"💸 Chuyển Coin"</button>
                                            </div>
                                            <div class="card">
                                                <h3 style="margin-bottom:8px">"🎟️ Nhập mã Voucher"</h3>
                                                <div class="row">
                                                    <input class="input" style="margin:0;flex:1" placeholder="Nhập mã Voucher..." prop:value=move || voucher_code.get() on:input=move |ev| set_voucher_code.set(event_target_value(&ev)) />
                                                    <button class="btn btn-indigo" on:click=move |_| {
                                                        let c = voucher_code.get();
                                                        let uid = cur_uid();
                                                        spawn_local(async move {
                                                            match tauri_call::<String>("redeem_voucher", json!({ "code": c })).await {
                                                                Ok(m) => { notify(m); refresh_all(uid); }
                                                                Err(e) => notify(e),
                                                            }
                                                        });
                                                    }>"Áp dụng"</button>
                                                </div>
                                            </div>
                                        </div>
                                    }.into_any(),
                                    "games" => view! {
                                        <div>
                                            <div class="card">
                                                <h3>"🎲 Đỏ Đen (Tài Xỉu Rust Native)"</h3>
                                                <p style="margin:8px 0;font-weight:700">{move || doden_res.get()}</p>
                                                <input class="input" placeholder="Số Coin cược" prop:value=move || doden_amt.get() on:input=move |ev| set_doden_amt.set(event_target_value(&ev)) />
                                                <div class="grid2">
                                                    <button class="btn btn-red" on:click=move |_| {
                                                        let amt = doden_amt.get().parse::<i64>().unwrap_or(0);
                                                        let uid = cur_uid();
                                                        spawn_local(async move {
                                                            match tauri_call::<String>("play_doden", json!({ "side": "TAI", "amount": amt })).await {
                                                                Ok(m) => { set_doden_res.set(m); refresh_all(uid); }
                                                                Err(e) => notify(e),
                                                            }
                                                        });
                                                    }>"🔴 Cược TÀI"</button>
                                                    <button class="btn" style="background:#334155" on:click=move |_| {
                                                        let amt = doden_amt.get().parse::<i64>().unwrap_or(0);
                                                        let uid = cur_uid();
                                                        spawn_local(async move {
                                                            match tauri_call::<String>("play_doden", json!({ "side": "XIU", "amount": amt })).await {
                                                                Ok(m) => { set_doden_res.set(m); refresh_all(uid); }
                                                                Err(e) => notify(e),
                                                            }
                                                        });
                                                    }>"⚫ Cược XỈU"</button>
                                                </div>
                                            </div>
                                            <div class="card">
                                                <h3>"🃏 Tiến Lên Miền Nam (Rust AI Engine)"</h3>
                                                <p class="muted" style="margin:6px 0 10px">"Chạy trực tiếp trên crate chat_online_rust::tienlen"</p>
                                                <button class="btn btn-green" on:click=move |_| {
                                                    spawn_local(async move {
                                                        if let Ok(mv) = tauri_call::<Vec<i32>>("tienlen_bot_demo", json!({ "hand": [0, 4, 8, 12, 16], "table": [1] })).await {
                                                            notify(format!("Rust Bot AI chọn đánh: {:?}", mv));
                                                        }
                                                    });
                                                }>"🤖 Kiểm tra Rust Bot AI"</button>
                                            </div>
                                        </div>
                                    }.into_any(),
                                    "groups" => view! {
                                        <div class="card">
                                            <h3 style="margin-bottom:10px">"👥 Hội nhóm cộng đồng"</h3>
                                            <For each=move || groups.get() key=|g| sfield(g, "_id") let:g>
                                                <div class="msg"><strong>{sfield(&g, "coverEmoji")}" "{sfield(&g, "name")}</strong><div class="muted">{sfield(&g, "description")}</div></div>
                                            </For>
                                        </div>
                                    }.into_any(),
                                    "pages" => view! {
                                        <div class="card">
                                            <h3 style="margin-bottom:10px">"🚩 Trang & Quảng cáo"</h3>
                                            <For each=move || pages.get() key=|p| sfield(p, "_id") let:p>
                                                <div class="msg"><strong>"🚩 "{sfield(&p, "name")}</strong>" • "<span class="muted">{sfield(&p, "category")}</span></div>
                                            </For>
                                        </div>
                                    }.into_any(),
                                    "donate" => view! {
                                        <div class="card" style="text-align:center">
                                            <h3>"❤️ Ủng hộ phát triển Chat Online Rust"</h3>
                                            <img src="https://img.vietqr.io/image/VCB-1028379177-compact2.png?addInfo=UNG%20HO%20CHAT%20ONLINE&accountName=HO%20NGOC%20NAM" style="max-width:280px;border-radius:14px;margin:12px auto;display:block" />
                                            <div style="font-weight:800">"Vietcombank • STK: 1028379177 • HO NGOC NAM"</div>
                                        </div>
                                    }.into_any(),
                                    "settings" => view! {
                                        <div>
                                            <div class="card">
                                                <h3>"👤 Hồ sơ: "{cur_name}" ("{cur_role}")"</h3>
                                                <div class="muted">"Phiên bản: Chat Online Rust v3.1-rust (Tauri v2 + Leptos WASM Pure Rust)"</div>
                                                <div class="muted">"Thành viên đã đồng bộ: "{move || users_list.get().len()}</div>
                                            </div>
                                            <div class="card">
                                                <h3 style="margin-bottom:8px">"🔐 Xác thực 2FA TOTP (Native Rust)"</h3>
                                                <input class="input" placeholder="Secret Base32" prop:value=move || totp_sec.get() on:input=move |ev| set_totp_sec.set(event_target_value(&ev)) />
                                                <input class="input" placeholder="Mã 6 số Authenticator" prop:value=move || totp_code.get() on:input=move |ev| set_totp_code.set(event_target_value(&ev)) />
                                                <button class="btn btn-green" on:click=move |_| {
                                                    let (s, c) = (totp_sec.get(), totp_code.get());
                                                    spawn_local(async move {
                                                        if let Ok(ok) = tauri_call::<bool>("verify_totp_rust", json!({ "secret": s, "code": c })).await {
                                                            notify(if ok { "✅ Mã 2FA hợp lệ!".into() } else { "❌ Mã 2FA không hợp lệ!".into() });
                                                        }
                                                    });
                                                }>"Xác thực 2FA"</button>
                                            </div>
                                        </div>
                                    }.into_any(),
                                    _ => view! {
                                        <div>
                                            <div class="card">
                                                <div class="row">
                                                    <input class="input" style="margin:0;flex:1" placeholder="Bạn đang nghĩ gì?"
                                                        prop:value=move || new_post.get()
                                                        on:input=move |ev| set_new_post.set(event_target_value(&ev)) />
                                                    <button class="btn" on:click=move |_| {
                                                        let txt = new_post.get();
                                                        let uid = cur_uid();
                                                        spawn_local(async move {
                                                            match tauri_call::<String>("create_post", json!({ "content": txt })).await {
                                                                Ok(m) => { set_new_post.set(String::new()); notify(m); refresh_all(uid); }
                                                                Err(e) => notify(e),
                                                            }
                                                        });
                                                    }>"Đăng bài"</button>
                                                </div>
                                            </div>
                                            <For each=move || posts.get() key=|p| sfield(p, "_id") let:p>
                                                <div class="card">
                                                    <div style="font-weight:800;margin-bottom:4px">{sfield(&p, "authorName")}</div>
                                                    <div style="white-space:pre-wrap">{sfield(&p, "content")}</div>
                                                </div>
                                            </For>
                                        </div>
                                    }.into_any(),
                                }}
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
