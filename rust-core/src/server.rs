use crate::auth;
use crate::games;
use crate::security;
use crate::social;
use crate::state::{current_user, set_flash, state, toggle_dark_mode};
use crate::ui;
use crate::wallet;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::thread;
use tiny_http::{Header, Method, Response, Server, StatusCode};

static SERVER_PORT: OnceLock<u16> = OnceLock::new();
static IC_VCB_PNG: &[u8] = include_bytes!("../ic_vcb.png");

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}

fn respond_html(html: String) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_data(html.into_bytes())
        .with_status_code(StatusCode(200))
        .with_header(header("Content-Type", "text/html; charset=utf-8"))
        .with_header(header("Cache-Control", "no-cache, no-store, must-revalidate"))
}

fn redirect(location: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_data(Vec::<u8>::new())
        .with_status_code(StatusCode(303))
        .with_header(header("Location", location))
}

fn parse_query(raw: &str) -> HashMap<String, String> {
    url::form_urlencoded::parse(raw.as_bytes())
        .into_owned()
        .collect()
}

fn parse_form_multi(raw: &str) -> (HashMap<String, String>, Vec<(String, String)>) {
    let pairs: Vec<(String, String)> = url::form_urlencoded::parse(raw.as_bytes())
        .into_owned()
        .collect();
    let mut map = HashMap::new();
    for (k, v) in &pairs {
        map.insert(k.clone(), v.clone());
    }
    (map, pairs)
}

fn get_str<'a>(m: &'a HashMap<String, String>, k: &str) -> &'a str {
    m.get(k).map(|s| s.as_str()).unwrap_or("")
}

pub fn start_embedded_server() -> u16 {
    *SERVER_PORT.get_or_init(|| {
        let server = Server::http("127.0.0.1:0").expect("Failed to bind Rust HTTP server");
        let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(46281);

        thread::spawn(move || {
            for mut req in server.incoming_requests() {
                let raw_url = req.url().to_string();
                let mut parts = raw_url.splitn(2, '?');
                let path = parts.next().unwrap_or("/");
                let query_str = parts.next().unwrap_or("");
                let query = parse_query(query_str);
                let method = req.method().clone();

                let mut body = String::new();
                if method == Method::Post {
                    let _ = req.as_reader().read_to_string(&mut body);
                }
                let (form, form_pairs) = parse_form_multi(&body);

                let resp = handle_request(method, path, &query, &form, &form_pairs);
                let _ = req.respond(resp);
            }
        });

        port
    })
}

fn handle_request(
    method: Method,
    path: &str,
    query: &HashMap<String, String>,
    form: &HashMap<String, String>,
    form_pairs: &[(String, String)],
) -> Response<std::io::Cursor<Vec<u8>>> {
    if method == Method::Get && path == "/assets/ic_vcb.png" {
        return Response::from_data(IC_VCB_PNG.to_vec())
            .with_status_code(StatusCode(200))
            .with_header(header("Content-Type", "image/png"));
    }

    if method == Method::Post {
        match path {
            "/action/send-otp" => {
                let purpose = get_str(form, "purpose");
                let email = get_str(form, "email");
                let uname = get_str(form, "username");
                let dname = get_str(form, "displayName");
                if let Ok(mut s) = state().write() {
                    if purpose == "forgot" {
                        s.pending_forgot_email = email.to_string();
                    } else {
                        s.pending_reg_email = email.to_string();
                        s.pending_reg_user = uname.to_string();
                        s.pending_reg_name = dname.to_string();
                    }
                }
                match auth::send_email_otp(email, purpose, dname) {
                    Ok(()) => set_flash(true, format!("Đã gửi mã OTP 6 số tới {}!", email)),
                    Err(e) => set_flash(false, e),
                }
                return redirect(if purpose == "forgot" { "/auth?tab=forgot" } else { "/auth?tab=register" });
            }
            "/action/register" => {
                match auth::register_user(
                    get_str(form, "username"),
                    get_str(form, "displayName"),
                    get_str(form, "email"),
                    get_str(form, "password"),
                    get_str(form, "otp"),
                ) {
                    Ok(u) => {
                        set_flash(true, format!("Chào mừng {} đến với Chat Online!", u.display_name));
                        return redirect("/feed");
                    }
                    Err(e) => {
                        set_flash(false, e);
                        return redirect("/auth?tab=register");
                    }
                }
            }
            "/action/login" => {
                match auth::login_user(get_str(form, "username"), get_str(form, "password")) {
                    Ok(u) => {
                        set_flash(true, format!("Xin chào {}!", u.display_name));
                        return redirect("/feed");
                    }
                    Err(e) => {
                        set_flash(false, e);
                        return redirect("/auth?tab=login");
                    }
                }
            }
            "/action/guest" => {
                auth::login_guest();
                set_flash(true, "Đã vào chế độ Khách (Guest).");
                return redirect("/feed");
            }
            "/action/reset-password" => {
                match auth::reset_password(get_str(form, "email"), get_str(form, "otp"), get_str(form, "password")) {
                    Ok(()) => {
                        set_flash(true, "Đổi mật khẩu thành công! Hãy đăng nhập lại.");
                        return redirect("/auth?tab=login");
                    }
                    Err(e) => {
                        set_flash(false, e);
                        return redirect("/auth?tab=forgot");
                    }
                }
            }
            "/action/logout" => {
                auth::logout();
                set_flash(true, "Đã đăng xuất!");
                return redirect("/auth?tab=login");
            }
            _ => {}
        }
    }

    let Some(user) = current_user() else {
        let tab = get_str(query, "tab");
        return respond_html(ui::render_auth(if tab.is_empty() { "login" } else { tab }));
    };

    if method == Method::Post {
        match path {
            "/action/toggle-theme" => {
                let dark = toggle_dark_mode();
                set_flash(true, if dark { "Đã chuyển sang chế độ Tối!" } else { "Đã chuyển sang chế độ Sáng!" });
                return redirect("/menu");
            }
            "/action/create-post" => {
                match social::create_post(&user, get_str(form, "content"), get_str(form, "imageUrl")) {
                    Ok(()) => set_flash(true, "Đã đăng bài viết mới!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/feed");
            }
            "/action/comment-post" => {
                match social::comment_post(&user, get_str(form, "postId"), get_str(form, "content")) {
                    Ok(()) => set_flash(true, "Đã gửi bình luận!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/feed");
            }
            "/action/like-post" => {
                if let Err(e) = social::toggle_like_post(&user, get_str(form, "postId")) {
                    set_flash(false, e);
                }
                return redirect("/feed");
            }
            "/action/save-post" => {
                match social::toggle_bookmark_post(&user, get_str(form, "postId")) {
                    Ok(()) => set_flash(true, "Đã cập nhật bài viết đã lưu!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/feed");
            }
            "/action/create-story" => {
                match social::create_story(&user, get_str(form, "text"), "#1877F2") {
                    Ok(()) => set_flash(true, "Đã đăng Story 24h!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/feed");
            }
            "/action/create-reel" => {
                match social::create_reel(&user, get_str(form, "caption"), get_str(form, "videoUrl")) {
                    Ok(()) => set_flash(true, "Đã đăng Reels mới!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/reels");
            }
            "/action/send-chat" => {
                if let Err(e) = social::send_global_chat(&user, get_str(form, "content")) {
                    set_flash(false, e);
                }
                return redirect("/chat?sub=global");
            }
            "/action/send-private" => {
                let pid = get_str(form, "partnerId");
                if let Err(e) = social::send_private_chat(&user, pid, get_str(form, "content")) {
                    set_flash(false, e);
                }
                return redirect(&format!("/chat?sub=private&partner={}", pid));
            }
            "/action/create-gc" => {
                match social::create_group_chat(&user, get_str(form, "name"), "💬") {
                    Ok(gid) => return redirect(&format!("/chat?sub=group&gc={}", gid)),
                    Err(e) => {
                        set_flash(false, e);
                        return redirect("/chat?sub=group");
                    }
                }
            }
            "/action/send-gc" => {
                let gcid = get_str(form, "gcId");
                if let Err(e) = social::send_group_chat_msg(&user, gcid, get_str(form, "content")) {
                    set_flash(false, e);
                }
                return redirect(&format!("/chat?sub=group&gc={}", gcid));
            }
            "/action/friend-add" => {
                match social::send_friend_request(&user, get_str(form, "toUid")) {
                    Ok(()) => set_flash(true, "Đã gửi lời mời kết bạn!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/notifications");
            }
            "/action/friend-respond" => {
                let acc = get_str(form, "accept") == "1";
                match social::respond_friend_request(&user, get_str(form, "reqId"), acc) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/notifications");
            }
            "/action/update-profile" => {
                match social::update_profile(
                    &user,
                    get_str(form, "displayName"),
                    get_str(form, "avatarUrl"),
                    get_str(form, "bio"),
                    get_str(form, "thoughtNote"),
                    get_str(form, "gender"),
                    get_str(form, "birthday"),
                    get_str(form, "city"),
                ) {
                    Ok(()) => set_flash(true, "Đã cập nhật hồ sơ cá nhân!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/settings");
            }
            "/action/change-password" => {
                match social::change_password(&user, get_str(form, "oldPass"), get_str(form, "newPass")) {
                    Ok(()) => set_flash(true, "Đổi mật khẩu thành công!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/settings");
            }
            "/action/request-verify" => {
                match social::request_verification(&user, "") {
                    Ok(()) => set_flash(true, "Đã gửi yêu cầu cấp Tích Xanh tới Quản trị viên!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/settings");
            }
            "/action/check-update" => {
                match social::check_github_update() {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/settings");
            }
            "/action/redeem-voucher" => {
                match wallet::redeem_voucher(&user.id, &user.display_name, get_str(form, "code")) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/voucher");
            }
            "/action/create-group" => {
                match social::create_group(&user, get_str(form, "name"), get_str(form, "description"), get_str(form, "emoji")) {
                    Ok(()) => set_flash(true, "Đã tạo Hội nhóm!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/groups");
            }
            "/action/join-group" => {
                let gid = get_str(form, "groupId");
                match social::join_group(&user, gid) {
                    Ok(()) => set_flash(true, "Đã tham gia hội nhóm!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect(&format!("/groups?id={}", gid));
            }
            "/action/group-post" => {
                let gid = get_str(form, "groupId");
                match social::create_group_post(&user, gid, get_str(form, "groupName"), get_str(form, "content")) {
                    Ok(()) => set_flash(true, "Đã đăng bài vào nhóm!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect(&format!("/groups?id={}", gid));
            }
            "/action/create-page" => {
                match social::create_fanpage(&user, get_str(form, "name"), get_str(form, "category"), get_str(form, "bio")) {
                    Ok(()) => set_flash(true, "Đã tạo Trang mới!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/pages");
            }
            "/action/create-ad" => {
                let budget = get_str(form, "budget").parse::<i64>().unwrap_or(20000);
                match social::create_ad(&user, "page_rust", get_str(form, "pageName"), get_str(form, "headline"), get_str(form, "bodyText"), budget) {
                    Ok(()) => set_flash(true, "Đã khởi chạy quảng cáo!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/pages");
            }
            "/action/transfer" => {
                let amt = get_str(form, "amount").parse::<i64>().unwrap_or(0);
                match wallet::transfer_coin(&user.id, &user.display_name, get_str(form, "toUsername"), amt, get_str(form, "note")) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/orders?tab=transfer");
            }
            "/action/create-order" => {
                let amt = get_str(form, "amount").parse::<i64>().unwrap_or(0);
                match wallet::create_order(&user.id, &user.display_name, get_str(form, "serviceDetail"), amt, get_str(form, "paymentMode"), 3) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/orders?tab=history");
            }
            "/action/repay-debt" => {
                let amt = get_str(form, "amount").parse::<i64>().unwrap_or(0);
                match wallet::repay_debt(&user.id, &user.display_name, amt) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/orders?tab=installment");
            }
            "/action/doden-bet" => {
                let allin_side = get_str(form, "allin");
                let (side, all_in) = if !allin_side.is_empty() { (allin_side, true) } else { (get_str(form, "side"), false) };
                let amt = get_str(form, "amount").parse::<i64>().unwrap_or(0);
                match games::place_doden_bet(&user, side, amt, all_in) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/games/doden");
            }
            "/action/doden-chat" => {
                if let Err(e) = games::send_doden_chat(&user, get_str(form, "content")) {
                    set_flash(false, e);
                }
                return redirect("/games/doden");
            }
            "/action/tienlen-create" => {
                let mp = get_str(form, "maxPlayers").parse::<i64>().unwrap_or(4);
                let bots = get_str(form, "botCount").parse::<i64>().unwrap_or(3);
                let bet = get_str(form, "betAmount").parse::<i64>().unwrap_or(10000);
                match games::create_tienlen_room(&user, get_str(form, "roomName"), mp, bots, bet) {
                    Ok(rid) => return redirect(&format!("/games/tienlen?room={}", rid)),
                    Err(e) => {
                        set_flash(false, e);
                        return redirect("/games/tienlen");
                    }
                }
            }
            "/action/tienlen-join" => {
                let rid = get_str(form, "roomId");
                match games::join_tienlen_room(&user, rid) {
                    Ok(()) => return redirect(&format!("/games/tienlen?room={}", rid)),
                    Err(e) => {
                        set_flash(false, e);
                        return redirect("/games/tienlen");
                    }
                }
            }
            "/action/tienlen-start" => {
                let rid = get_str(form, "roomId");
                match games::start_tienlen_room(&user, rid) {
                    Ok(()) => set_flash(true, "Ván bài đã bắt đầu!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect(&format!("/games/tienlen?room={}", rid));
            }
            "/action/tienlen-play" => {
                let rid = get_str(form, "roomId");
                let pass = get_str(form, "act") == "pass";
                let cards: Vec<i32> = form_pairs
                    .iter()
                    .filter(|(k, _)| k == "card")
                    .filter_map(|(_, v)| v.parse::<i32>().ok())
                    .collect();
                match games::play_tienlen_move(&user, rid, cards, pass) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect(&format!("/games/tienlen?room={}", rid));
            }
            "/action/tienlen-chat" => {
                let rid = get_str(form, "roomId");
                if let Err(e) = games::send_tienlen_chat(&user, rid, get_str(form, "content")) {
                    set_flash(false, e);
                }
                return redirect(&format!("/games/tienlen?room={}", rid));
            }
            "/action/verify-totp" => {
                if security::verify_totp(get_str(form, "secret"), get_str(form, "code")) {
                    set_flash(true, "Mã 2FA TOTP hợp lệ!");
                } else {
                    set_flash(false, "Mã 2FA TOTP không hợp lệ!");
                }
                return redirect("/security");
            }
            "/action/admin-coin" => {
                let delta = get_str(form, "delta").parse::<i64>().unwrap_or(0);
                match social::admin_grant_coin(&user, get_str(form, "targetUid"), delta) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/admin?tab=users");
            }
            "/action/admin-ban" => {
                let ban = get_str(form, "ban") == "1";
                match social::admin_toggle_ban(&user, get_str(form, "targetUid"), ban) {
                    Ok(()) => set_flash(true, if ban { "Đã khóa tài khoản!" } else { "Đã mở khóa tài khoản!" }),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/admin?tab=users");
            }
            "/action/admin-verify" => {
                match social::admin_set_verified(&user, get_str(form, "targetUid"), true) {
                    Ok(()) => set_flash(true, "Đã cấp Tích Xanh cho tài khoản!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/admin?tab=users");
            }
            "/action/admin-voucher" => {
                let val = get_str(form, "value").parse::<i64>().unwrap_or(50000);
                let max = get_str(form, "maxUses").parse::<i64>().unwrap_or(50);
                match wallet::create_voucher(&user.display_name, get_str(form, "code"), val, max, get_str(form, "desc")) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/admin?tab=verify");
            }
            "/action/admin-system" => {
                let maint = get_str(form, "maintenance") == "1";
                match social::admin_update_system(&user, get_str(form, "announcement"), maint, get_str(form, "maintenanceMsg")) {
                    Ok(()) => set_flash(true, "Đã lưu cấu hình hệ thống!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/admin?tab=system");
            }
            _ => return redirect("/feed"),
        }
    }

    match path {
        "/" | "/feed" => respond_html(ui::render_feed(&user, get_str(query, "q"), get_str(query, "search") == "1")),
        "/menu" => respond_html(ui::render_menu(&user)),
        "/chat" => {
            let sub = get_str(query, "sub");
            respond_html(ui::render_chat(
                &user,
                if sub.is_empty() { "global" } else { sub },
                query.get("partner").map(|s| s.as_str()),
                query.get("gc").map(|s| s.as_str()),
            ))
        }
        "/notifications" => respond_html(ui::render_notifications(&user)),
        "/donate" => respond_html(ui::render_donate(&user)),
        "/settings" => respond_html(ui::render_settings(&user)),
        "/profile" => respond_html(ui::render_profile(&user)),
        "/admin" => {
            let tab = get_str(query, "tab");
            respond_html(ui::render_admin(&user, if tab.is_empty() { "overview" } else { tab }))
        }
        "/voucher" => respond_html(ui::render_voucher(&user)),
        "/orders" => {
            let tab = get_str(query, "tab");
            respond_html(ui::render_orders(&user, if tab.is_empty() { "shop" } else { tab }))
        }
        "/groups" => respond_html(ui::render_groups(&user, query.get("id").map(|s| s.as_str()))),
        "/games" => respond_html(ui::render_games_hub(&user)),
        "/games/doden" => respond_html(ui::render_doden(&user)),
        "/games/tienlen" => respond_html(ui::render_tienlen(&user, query.get("room").map(|s| s.as_str()))),
        "/pages" => respond_html(ui::render_pages(&user)),
        "/reels" => respond_html(ui::render_extra(&user, "reels")),
        "/saved" => respond_html(ui::render_extra(&user, "saved")),
        "/security" => respond_html(ui::render_extra(&user, "security")),
        _ => redirect("/feed"),
    }
}
