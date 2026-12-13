use crate::auth;
use crate::games;
use crate::security;
use crate::social;
use crate::state::{current_user, set_flash, state};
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

    // Auth POST actions (public)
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
                return redirect(if purpose == "forgot" {
                    "/auth?tab=forgot"
                } else {
                    "/auth?tab=register"
                });
            }
            "/action/register" => {
                let res = auth::register_user(
                    get_str(form, "username"),
                    get_str(form, "displayName"),
                    get_str(form, "email"),
                    get_str(form, "password"),
                    get_str(form, "otp"),
                );
                match res {
                    Ok(u) => {
                        set_flash(true, format!("Chào mừng {} đến với Chat Online Rust!", u.display_name));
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
                        set_flash(true, format!("Đăng nhập thành công! Xin chào {}", u.display_name));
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
                match auth::reset_password(
                    get_str(form, "email"),
                    get_str(form, "otp"),
                    get_str(form, "password"),
                ) {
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
            "/action/create-post" => {
                match social::create_post(&user, get_str(form, "content"), get_str(form, "imageUrl")) {
                    Ok(()) => set_flash(true, "Đã đăng bài viết mới!"),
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
                    Ok(()) => set_flash(true, "Đã cập nhật danh sách bài viết đã lưu!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/feed");
            }
            "/action/create-story" => {
                match social::create_story(&user, get_str(form, "text"), "#2563EB") {
                    Ok(()) => set_flash(true, "Đã đăng Story 24h!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/feed");
            }
            "/action/create-reel" => {
                match social::create_reel(&user, get_str(form, "caption"), get_str(form, "videoUrl")) {
                    Ok(()) => set_flash(true, "Đã đăng Reel mới!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/reels");
            }
            "/action/send-chat" => {
                if let Err(e) = social::send_global_chat(&user, get_str(form, "content")) {
                    set_flash(false, e);
                }
                return redirect("/chat");
            }
            "/action/create-group" => {
                match social::create_group(
                    &user,
                    get_str(form, "name"),
                    get_str(form, "description"),
                    get_str(form, "emoji"),
                ) {
                    Ok(()) => set_flash(true, "Đã tạo Hội nhóm cộng đồng!"),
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
                match social::create_group_post(
                    &user,
                    gid,
                    get_str(form, "groupName"),
                    get_str(form, "content"),
                ) {
                    Ok(()) => set_flash(true, "Đã đăng bài vào nhóm!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect(&format!("/groups?id={}", gid));
            }
            "/action/create-page" => {
                match social::create_fanpage(
                    &user,
                    get_str(form, "name"),
                    get_str(form, "category"),
                    get_str(form, "bio"),
                ) {
                    Ok(()) => set_flash(true, "Đã tạo Trang mới!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/pages");
            }
            "/action/create-ad" => {
                let budget = get_str(form, "budget").parse::<i64>().unwrap_or(20000);
                match social::create_ad(
                    &user,
                    "page_rust",
                    get_str(form, "pageName"),
                    get_str(form, "headline"),
                    get_str(form, "bodyText"),
                    budget,
                ) {
                    Ok(()) => set_flash(true, "Đã khởi chạy chiến dịch quảng cáo!"),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/pages");
            }
            "/action/transfer" => {
                let amt = get_str(form, "amount").parse::<i64>().unwrap_or(0);
                match wallet::transfer_coin(
                    &user.id,
                    &user.display_name,
                    get_str(form, "toUsername"),
                    amt,
                    get_str(form, "note"),
                ) {
                    Ok(m) => set_flash(true, m),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/orders?tab=transfer");
            }
            "/action/create-order" => {
                let amt = get_str(form, "amount").parse::<i64>().unwrap_or(0);
                match wallet::create_order(
                    &user.id,
                    &user.display_name,
                    get_str(form, "serviceDetail"),
                    amt,
                    get_str(form, "paymentMode"),
                    3,
                ) {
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
                let (side, all_in) = if !allin_side.is_empty() {
                    (allin_side, true)
                } else {
                    (get_str(form, "side"), false)
                };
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
                    Ok(rid) => {
                        set_flash(true, "Đã tạo phòng Tiến Lên!");
                        return redirect(&format!("/games/tienlen?room={}", rid));
                    }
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
                    Ok(()) => set_flash(true, "Ván Tiến Lên đã bắt đầu!"),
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
                    set_flash(true, "Mã 2FA TOTP hợp lệ (xác thực bởi Rust Native)!");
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
                return redirect("/admin");
            }
            "/action/admin-ban" => {
                let ban = get_str(form, "ban") == "1";
                match social::admin_toggle_ban(&user, get_str(form, "targetUid"), ban) {
                    Ok(()) => set_flash(true, if ban { "Đã khóa tài khoản!" } else { "Đã mở khóa tài khoản!" }),
                    Err(e) => set_flash(false, e),
                }
                return redirect("/admin");
            }
            _ => return redirect("/feed"),
        }
    }

    // Authenticated GET routes
    match path {
        "/" | "/feed" => respond_html(ui::render_feed(&user)),
        "/menu" => respond_html(ui::render_menu(&user)),
        "/chat" => respond_html(ui::render_chat(&user)),
        "/groups" => respond_html(ui::render_groups(&user, query.get("id").map(|s| s.as_str()))),
        "/orders" => {
            let tab = get_str(query, "tab");
            respond_html(ui::render_orders(&user, if tab.is_empty() { "shop" } else { tab }))
        }
        "/games" => respond_html(ui::render_games_hub(&user)),
        "/games/doden" => respond_html(ui::render_doden(&user)),
        "/games/tienlen" => respond_html(ui::render_tienlen(&user, query.get("room").map(|s| s.as_str()))),
        "/pages" => respond_html(ui::render_pages(&user)),
        "/donate" => respond_html(ui::render_donate(&user)),
        "/reels" => respond_html(ui::render_simple_section(&user, "reels")),
        "/saved" => respond_html(ui::render_simple_section(&user, "saved")),
        "/friends" => respond_html(ui::render_simple_section(&user, "friends")),
        "/security" => respond_html(ui::render_simple_section(&user, "security")),
        "/download" => respond_html(ui::render_simple_section(&user, "download")),
        "/admin" => respond_html(ui::render_simple_section(&user, "admin")),
        _ => redirect("/feed"),
    }
}
