use crate::firestore as fs;
use crate::games;
use crate::social;
use crate::state::{state, take_flash, UserSession};
use crate::wallet;
use serde_json::Value;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn base_css() -> &'static str {
    r#"
*{box-sizing:border-box;margin:0;padding:0;-webkit-tap-highlight-color:transparent}
body{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;background:#0F172A;color:#F8FAFC;line-height:1.45;padding-bottom:74px}
a{color:inherit;text-decoration:none}
.topbar{position:sticky;top:0;z-index:40;background:rgba(15,23,42,.95);backdrop-filter:blur(10px);border-bottom:1px solid #1E293B;padding:10px 14px;display:flex;align-items:center;justify-content:space-between;gap:8px}
.brand{font-weight:800;font-size:18px;color:#3B82F6;letter-spacing:-.3px}
.pill{background:#1E293B;border:1px solid #334155;border-radius:999px;padding:5px 11px;font-size:12px;font-weight:700;color:#FBBF24;display:inline-flex;align-items:center;gap:5px}
.btn-icon{background:#1E293B;border:1px solid #334155;color:#F8FAFC;border-radius:10px;padding:7px 11px;font-size:16px;cursor:pointer;font-weight:700}
.container{max-width:640px;margin:0 auto;padding:12px}
.card{background:#1E293B;border:1px solid #334155;border-radius:16px;padding:14px;margin-bottom:12px}
.card-title{font-size:15px;font-weight:800;margin-bottom:8px;display:flex;align-items:center;justify-content:space-between}
.muted{color:#94A3B8;font-size:12px}
.input,select,textarea{width:100%;background:#0F172A;border:1px solid #334155;color:#F8FAFC;border-radius:11px;padding:10px 12px;font-size:14px;margin-bottom:8px;outline:none}
.input:focus,textarea:focus{border-color:#3B82F6}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:6px;width:100%;background:#2563EB;color:#fff;border:none;border-radius:11px;padding:11px 14px;font-size:14px;font-weight:700;cursor:pointer;text-align:center}
.btn-sm{width:auto;padding:7px 12px;font-size:12px;border-radius:9px}
.btn-green{background:#059669}
.btn-red{background:#DC2626}
.btn-amber{background:#D97706}
.btn-outline{background:transparent;border:1px solid #334155;color:#E2E8F0}
.row{display:flex;gap:8px;align-items:center}
.row-wrap{display:flex;gap:6px;flex-wrap:wrap}
.grid2{display:grid;grid-template-columns:1fr 1fr;gap:8px}
.grid3{display:grid;grid-template-columns:1fr 1fr 1fr;gap:8px}
.flash{padding:11px 14px;border-radius:12px;margin-bottom:12px;font-size:13px;font-weight:600}
.flash-ok{background:rgba(16,185,129,.16);border:1px solid #10B981;color:#6EE7B7}
.flash-err{background:rgba(239,68,68,.16);border:1px solid #EF4444;color:#FCA5A5}
.warn-box{background:rgba(245,158,11,.14);border:1px solid #F59E0B;color:#FDE68A;padding:10px 12px;border-radius:12px;font-size:12px;font-weight:600;margin-bottom:12px}
.tabs{display:flex;gap:6px;overflow-x:auto;padding-bottom:6px;margin-bottom:10px}
.tab{white-space:nowrap;padding:7px 13px;border-radius:999px;background:#1E293B;border:1px solid #334155;font-size:12px;font-weight:700;color:#CBD5E1}
.tab.active{background:#2563EB;border-color:#2563EB;color:#fff}
.bottom-nav{position:fixed;bottom:0;left:0;right:0;z-index:50;background:#0F172A;border-top:1px solid #1E293B;display:grid;grid-template-columns:repeat(5,1fr);padding:6px 4px}
.bnav{display:flex;flex-direction:column;align-items:center;font-size:11px;color:#94A3B8;gap:2px;padding:4px}
.bnav.active{color:#3B82F6;font-weight:700}
.bnav span{font-size:18px}
.avatar{width:36px;height:36px;border-radius:50%;background:linear-gradient(135deg,#2563EB,#7C3AED);display:inline-flex;align-items:center;justify-content:center;font-weight:800;font-size:14px;flex-shrink:0}
.post-img{width:100%;max-height:320px;object-fit:cover;border-radius:12px;margin-top:8px}
.story-strip{display:flex;gap:8px;overflow-x:auto;padding-bottom:6px;margin-bottom:10px}
.story-card{min-width:96px;height:132px;border-radius:14px;padding:10px;display:flex;flex-direction:column;justify-content:space-between;color:#fff;font-size:12px;font-weight:700;flex-shrink:0}
.chat-box{max-height:320px;overflow-y:auto;display:flex;flex-direction:column;gap:8px;margin-bottom:10px;padding:6px 2px}
.msg{background:#0F172A;border:1px solid #334155;border-radius:12px;padding:8px 11px;font-size:13px}
.msg.me{background:#1D4ED8;border-color:#2563EB;margin-left:24px}
.dice-row{display:flex;justify-content:center;gap:12px;margin:12px 0}
.dice{width:54px;height:54px;border-radius:14px;background:#F8FAFC;color:#0F172A;font-size:26px;font-weight:900;display:flex;align-items:center;justify-content:center;box-shadow:0 6px 18px rgba(0,0,0,.35)}
.card-chip{display:inline-flex;align-items:center;justify-content:center;padding:8px 10px;border-radius:10px;background:#F8FAFC;color:#0F172A;font-weight:800;font-size:14px;border:2px solid #94A3B8;cursor:pointer;min-width:44px}
.card-chip.red{color:#DC2626}
.card-chip input{margin-right:4px}
.marquee{background:linear-gradient(90deg,#92400E,#B45309);border:1px solid #F59E0B;border-radius:12px;padding:8px 12px;font-size:12px;font-weight:700;color:#FEF3C7;margin-bottom:10px}
.menu-item{display:flex;align-items:center;gap:12px;padding:12px;background:#0F172A;border:1px solid #334155;border-radius:13px;margin-bottom:8px;font-weight:700;font-size:14px}
"#
}

fn flash_html() -> String {
    match take_flash() {
        Some((true, m)) => format!(r#"<div class="flash flash-ok">✅ {}</div>"#, esc(&m)),
        Some((false, m)) => format!(r#"<div class="flash flash-err">⚠️ {}</div>"#, esc(&m)),
        None => String::new(),
    }
}

pub fn render_auth(tab: &str) -> String {
    let (p_email, p_user, p_name, p_femail) = state()
        .read()
        .map(|s| {
            (
                s.pending_reg_email.clone(),
                s.pending_reg_user.clone(),
                s.pending_reg_name.clone(),
                s.pending_forgot_email.clone(),
            )
        })
        .unwrap_or_default();

    let body = match tab {
        "register" => format!(
            r#"
            <form method="POST" action="/action/send-otp" style="margin-bottom:12px">
              <input type="hidden" name="purpose" value="register" />
              <label class="muted">Tên đăng nhập</label>
              <input class="input" name="username" value="{u}" placeholder="vd: ngocnam" required />
              <label class="muted">Tên hiển thị</label>
              <input class="input" name="displayName" value="{n}" placeholder="vd: Ngọc Nam" required />
              <label class="muted">Email nhận mã xác nhận (bắt buộc)</label>
              <input class="input" type="email" name="email" value="{e}" placeholder="email@gmail.com" required />
              <button class="btn btn-amber" type="submit">📧 Gửi mã xác nhận về Email</button>
            </form>
            <form method="POST" action="/action/register">
              <input type="hidden" name="username" value="{u}" />
              <input type="hidden" name="displayName" value="{n}" />
              <input type="hidden" name="email" value="{e}" />
              <label class="muted">Mã OTP 6 số trong Email</label>
              <input class="input" name="otp" placeholder="Nhập 6 chữ số OTP" required />
              <label class="muted">Mật khẩu (tối thiểu 6 ký tự)</label>
              <input class="input" type="password" name="password" placeholder="••••••••" required />
              <button class="btn btn-green" type="submit">🚀 Hoàn tất đăng ký</button>
            </form>
            "#,
            u = esc(&p_user),
            n = esc(&p_name),
            e = esc(&p_email)
        ),
        "forgot" => format!(
            r#"
            <form method="POST" action="/action/send-otp" style="margin-bottom:12px">
              <input type="hidden" name="purpose" value="forgot" />
              <label class="muted">Email đã đăng ký</label>
              <input class="input" type="email" name="email" value="{fe}" placeholder="email@gmail.com" required />
              <button class="btn btn-amber" type="submit">📧 Gửi mã khôi phục về Email</button>
            </form>
            <form method="POST" action="/action/reset-password">
              <input type="hidden" name="email" value="{fe}" />
              <label class="muted">Mã OTP 6 số</label>
              <input class="input" name="otp" placeholder="Nhập 6 chữ số" required />
              <label class="muted">Mật khẩu mới</label>
              <input class="input" type="password" name="password" placeholder="••••••••" required />
              <button class="btn" type="submit">🔑 Đổi mật khẩu</button>
            </form>
            "#,
            fe = esc(&p_femail)
        ),
        _ => r#"
            <form method="POST" action="/action/login">
              <label class="muted">Tên đăng nhập</label>
              <input class="input" name="username" placeholder="Nhập tên đăng nhập" required />
              <label class="muted">Mật khẩu</label>
              <input class="input" type="password" name="password" placeholder="••••••••" required />
              <button class="btn" type="submit">🔐 Đăng nhập</button>
            </form>
            <div style="text-align:right;margin-top:10px">
              <a href="/auth?tab=forgot" style="color:#60A5FA;font-size:13px;font-weight:600">Quên mật khẩu?</a>
            </div>
        "#
        .to_string(),
    };

    format!(
        r#"<!DOCTYPE html><html lang="vi"><head><meta charset="UTF-8" />
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no" />
<title>Chat Online Rust • v2.0-rust</title><style>{css}</style></head>
<body>
<div class="container" style="padding-top:30px">
  {flash}
  <div class="card">
    <div style="text-align:center;margin-bottom:16px">
      <div style="font-size:40px">💬</div>
      <div style="font-size:24px;font-weight:900;color:#3B82F6">Chat Online Rust</div>
      <div class="muted">com.chatonline.io • v2.0-rust • Pure Rust Engine</div>
    </div>
    <div class="grid2" style="margin-bottom:14px">
      <a class="btn {a1}" href="/auth?tab=login">Đăng nhập</a>
      <a class="btn {a2}" href="/auth?tab=register">Đăng ký</a>
    </div>
    {body}
    <div style="text-align:center;margin:14px 0" class="muted">— hoặc —</div>
    <form method="POST" action="/action/guest">
      <button class="btn btn-outline" type="submit" style="border-color:#10B981;color:#34D399">🧭 Vào nhanh bằng chế độ Khách (Guest)</button>
    </form>
  </div>
</div></body></html>"#,
        css = base_css(),
        flash = flash_html(),
        a1 = if tab == "login" { "" } else { "btn-outline" },
        a2 = if tab == "register" { "" } else { "btn-outline" },
        body = body
    )
}

fn layout(user: &UserSession, active: &str, refresh_sec: Option<u32>, content: &str) -> String {
    let w = wallet::get_wallet(&user.id);
    let bal = fs::i64_field(&w, "balanceVnd");
    let meta_refresh = refresh_sec
        .map(|s| format!(r#"<meta http-equiv="refresh" content="{}" />"#, s))
        .unwrap_or_default();

    format!(
        r#"<!DOCTYPE html><html lang="vi"><head><meta charset="UTF-8" />
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no" />
{meta_refresh}
<title>Chat Online Rust • v2.0-rust</title><style>{css}</style></head>
<body>
<div class="topbar">
  <a href="/feed" class="brand">Chat Online</a>
  <div class="row">
    <a href="/orders" class="pill">🪙 {bal}</a>
    <a href="/menu" class="btn-icon">☰</a>
  </div>
</div>
<div class="container">
  {flash}
  {content}
</div>
<nav class="bottom-nav">
  <a class="bnav {c_feed}" href="/feed"><span>🏠</span>Bảng tin</a>
  <a class="bnav {c_chat}" href="/chat"><span>💬</span>Chat</a>
  <a class="bnav {c_groups}" href="/groups"><span>👥</span>Cộng đồng</a>
  <a class="bnav {c_games}" href="/games"><span>🎮</span>Trò chơi</a>
  <a class="bnav {c_orders}" href="/orders"><span>🪙</span>Ví Coin</a>
</nav>
</body></html>"#,
        meta_refresh = meta_refresh,
        css = base_css(),
        bal = esc(&wallet::format_coin(bal)),
        flash = flash_html(),
        content = content,
        c_feed = if active == "feed" { "active" } else { "" },
        c_chat = if active == "chat" { "active" } else { "" },
        c_groups = if active == "groups" { "active" } else { "" },
        c_games = if active == "games" { "active" } else { "" },
        c_orders = if active == "orders" { "active" } else { "" },
    )
}

pub fn render_menu(user: &UserSession) -> String {
    let admin_link = if user.role == "ADMIN" {
        r#"<a class="menu-item" href="/admin" style="border-color:#F59E0B;color:#FBBF24">🛡️ Quản trị Hệ thống (Admin 5 Tab)</a>"#
    } else {
        ""
    };
    let html = format!(
        r#"
        <div class="card">
          <div class="row">
            <div class="avatar">{init}</div>
            <div>
              <div style="font-weight:800;font-size:16px">{name}</div>
              <div class="muted">@{uname} • {role} • v2.0-rust</div>
            </div>
          </div>
        </div>
        <a class="menu-item" href="/feed">🏠 Bảng tin & Stories</a>
        <a class="menu-item" href="/reels">🎬 Reels Video</a>
        <a class="menu-item" href="/saved">🔖 Bài viết đã lưu</a>
        <a class="menu-item" href="/friends">🤝 Bạn bè & Tìm kiếm</a>
        <a class="menu-item" href="/chat">💬 Tin nhắn Chat Online</a>
        <a class="menu-item" href="/groups">👥 Hội nhóm Cộng đồng</a>
        <a class="menu-item" href="/pages">📢 Trang & Quảng cáo</a>
        <a class="menu-item" href="/games">🎮 Trò chơi (Đỏ Đen & Tiến Lên)</a>
        <a class="menu-item" href="/orders">🪙 Đơn hàng & Thanh toán (Coin)</a>
        <a class="menu-item" href="/security">🔐 Trung tâm Bảo mật (2FA)</a>
        <a class="menu-item" href="/donate">❤️ Ủng hộ (Donate VietQR & VCB)</a>
        {admin_link}
        <a class="menu-item" href="/download">⬇️ Tải App Android (GitHub)</a>
        <form method="POST" action="/action/logout" style="margin-top:10px">
          <button class="btn btn-red" type="submit">🚪 Đăng xuất</button>
        </form>
        "#,
        init = esc(user.display_name.chars().next().unwrap_or('U').to_string().as_str()),
        name = esc(&user.display_name),
        uname = esc(&user.username),
        role = esc(&user.role),
        admin_link = admin_link
    );
    layout(user, "menu", None, &html)
}

pub fn render_feed(user: &UserSession) -> String {
    let stories = social::sort_desc_ts(fs::list_docs("stories", 15).unwrap_or_default());
    let posts = social::sort_desc_ts(fs::list_docs("social_posts", 25).unwrap_or_default());

    let mut story_html = String::new();
    for st in stories.iter().take(10) {
        let bg = fs::str_field(st, "bgColorHex");
        let bg = if bg.is_empty() { "#2563EB" } else { bg };
        story_html.push_str(&format!(
            r#"<div class="story-card" style="background:{bg}"><div>{txt}</div><div style="font-size:11px;opacity:.9">{auth}</div></div>"#,
            bg = esc(bg),
            txt = esc(fs::str_field(st, "textContent")),
            auth = esc(fs::str_field(st, "authorName"))
        ));
    }

    let mut posts_html = String::new();
    for p in &posts {
        let pid = fs::str_field(p, "_id");
        let likes = fs::str_vec_field(p, "likedBy").len() as i64 + fs::i64_field(p, "boostedLikes");
        let img = fs::str_field(p, "imageUrl");
        let img_tag = if !img.is_empty() {
            format!(r#"<img class="post-img" src="{}" />"#, esc(img))
        } else {
            String::new()
        };
        posts_html.push_str(&format!(
            r#"<div class="card">
              <div class="row" style="margin-bottom:8px">
                <div class="avatar">{init}</div>
                <div><div style="font-weight:700">{auth}</div><div class="muted">Chat Online Rust</div></div>
              </div>
              <div style="white-space:pre-wrap;font-size:14px">{content}</div>
              {img_tag}
              <div class="row" style="margin-top:10px">
                <form method="POST" action="/action/like-post" style="flex:1">
                  <input type="hidden" name="postId" value="{pid}" />
                  <button class="btn btn-outline btn-sm" style="width:100%">👍 Thích ({likes})</button>
                </form>
                <form method="POST" action="/action/save-post" style="flex:1">
                  <input type="hidden" name="postId" value="{pid}" />
                  <button class="btn btn-outline btn-sm" style="width:100%">🔖 Lưu</button>
                </form>
              </div>
            </div>"#,
            init = esc(fs::str_field(p, "authorName").chars().next().unwrap_or('U').to_string().as_str()),
            auth = esc(fs::str_field(p, "authorName")),
            content = esc(fs::str_field(p, "content")),
            img_tag = img_tag,
            pid = esc(pid),
            likes = likes
        ));
    }

    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">✨ Đăng Story nhanh</div>
          <form method="POST" action="/action/create-story" class="row">
            <input class="input" name="text" placeholder="Chia sẻ khoảnh khắc 24h..." style="margin:0;flex:1" />
            <button class="btn btn-sm" type="submit">Đăng</button>
          </form>
        </div>
        {stories_wrap}
        <div class="card">
          <div class="card-title">📝 Bạn đang nghĩ gì?</div>
          <form method="POST" action="/action/create-post">
            <textarea class="input" name="content" rows="2" placeholder="Viết bài đăng mới..."></textarea>
            <input class="input" name="imageUrl" placeholder="URL hình ảnh (tùy chọn)" />
            <button class="btn" type="submit">Đăng bài viết</button>
          </form>
        </div>
        {posts_html}
        "#,
        stories_wrap = if story_html.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="story-strip">{}</div>"#, story_html)
        },
        posts_html = if posts_html.is_empty() {
            r#"<div class="card muted" style="text-align:center">Chưa có bài viết nào. Hãy là người đầu tiên đăng bài!</div>"#.to_string()
        } else {
            posts_html
        }
    );
    layout(user, "feed", None, &html)
}

pub fn render_chat(user: &UserSession) -> String {
    let mut msgs = social::sort_desc_ts(fs::list_docs("global_chat", 30).unwrap_or_default());
    msgs.reverse();
    let mut list = String::new();
    for m in &msgs {
        let mine = fs::str_field(m, "senderId") == user.id;
        list.push_str(&format!(
            r#"<div class="msg {cls}"><div style="font-size:11px;font-weight:700;opacity:.85">{sender}</div><div>{txt}</div></div>"#,
            cls = if mine { "me" } else { "" },
            sender = esc(fs::str_field(m, "senderName")),
            txt = esc(fs::str_field(m, "content"))
        ));
    }
    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">💬 Phòng Chat Tổng (Realtime Rust) <a class="btn btn-outline btn-sm" href="/chat">🔄 Làm mới</a></div>
          <div class="chat-box">{list}</div>
          <form method="POST" action="/action/send-chat" class="row">
            <input class="input" name="content" placeholder="Nhập tin nhắn..." style="margin:0;flex:1" required />
            <button class="btn btn-sm" type="submit">Gửi</button>
          </form>
        </div>
        "#,
        list = if list.is_empty() {
            r#"<div class="muted" style="text-align:center">Chưa có tin nhắn nào.</div>"#.to_string()
        } else {
            list
        }
    );
    layout(user, "chat", Some(6), &html)
}

pub fn render_groups(user: &UserSession, group_id: Option<&str>) -> String {
    if let Some(gid) = group_id {
        let g = fs::get_doc(&format!("community_groups/{}", gid)).ok().flatten();
        if let Some(group) = g {
            let gname = fs::str_field(&group, "name");
            let members = fs::str_vec_field(&group, "memberIds");
            let joined = members.contains(&user.id);
            let posts = social::sort_desc_ts(
                fs::query_eq("community_group_posts", "groupId", &serde_json::json!(gid)).unwrap_or_default(),
            );
            let mut post_cards = String::new();
            for p in &posts {
                post_cards.push_str(&format!(
                    r#"<div class="card"><div style="font-weight:700">{a}</div><div style="margin-top:6px;white-space:pre-wrap">{c}</div></div>"#,
                    a = esc(fs::str_field(p, "authorName")),
                    c = esc(fs::str_field(p, "content"))
                ));
            }
            let join_btn = if joined {
                r#"<span class="pill" style="color:#34D399">✅ Đã tham gia</span>"#.to_string()
            } else {
                format!(
                    r#"<form method="POST" action="/action/join-group"><input type="hidden" name="groupId" value="{}" /><button class="btn btn-sm">➕ Tham gia nhóm</button></form>"#,
                    esc(gid)
                )
            };
            let html = format!(
                r#"
                <div class="card" style="background:linear-gradient(135deg,#1E3A8A,#1E293B)">
                  <a href="/groups" class="muted">← Quay lại Hội nhóm</a>
                  <div style="font-size:30px;margin-top:6px">{emoji}</div>
                  <div style="font-size:20px;font-weight:900">{gname}</div>
                  <div class="muted" style="margin:4px 0 10px">{desc} • {mc} thành viên</div>
                  {join_btn}
                </div>
                <div class="card">
                  <form method="POST" action="/action/group-post">
                    <input type="hidden" name="groupId" value="{gid}" />
                    <input type="hidden" name="groupName" value="{gname}" />
                    <textarea class="input" name="content" rows="2" placeholder="Viết gì đó trong nhóm..."></textarea>
                    <button class="btn" type="submit">Đăng vào nhóm</button>
                  </form>
                </div>
                {post_cards}
                "#,
                emoji = esc(fs::str_field(&group, "coverEmoji")),
                gname = esc(gname),
                desc = esc(fs::str_field(&group, "description")),
                mc = members.len(),
                join_btn = join_btn,
                gid = esc(gid),
                post_cards = if post_cards.is_empty() {
                    r#"<div class="card muted" style="text-align:center">Chưa có bài viết trong nhóm này.</div>"#.to_string()
                } else {
                    post_cards
                }
            );
            return layout(user, "groups", None, &html);
        }
    }

    let groups = social::sort_desc_ts(fs::list_docs("community_groups", 30).unwrap_or_default());
    let mut cards = String::new();
    for g in &groups {
        let gid = fs::str_field(g, "_id");
        let mc = fs::str_vec_field(g, "memberIds").len();
        cards.push_str(&format!(
            r#"<a class="menu-item" href="/groups?id={gid}">
              <span style="font-size:26px">{emoji}</span>
              <div style="flex:1"><div>{name}</div><div class="muted">{desc} • {mc} thành viên</div></div>
              <span>›</span>
            </a>"#,
            gid = esc(gid),
            emoji = esc(fs::str_field(g, "coverEmoji")),
            name = esc(fs::str_field(g, "name")),
            desc = esc(fs::str_field(g, "description")),
            mc = mc
        ));
    }
    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">👥 Tạo Hội nhóm Cộng đồng</div>
          <form method="POST" action="/action/create-group">
            <input class="input" name="name" placeholder="Tên hội nhóm..." required />
            <input class="input" name="description" placeholder="Mô tả nhóm..." />
            <input class="input" name="emoji" placeholder="Icon emoji (vd: 🔥, 🎮, 💬)" value="👥" />
            <button class="btn" type="submit">Tạo Hội nhóm</button>
          </form>
        </div>
        {cards}
        "#,
        cards = if cards.is_empty() {
            r#"<div class="card muted" style="text-align:center">Chưa có hội nhóm nào.</div>"#.to_string()
        } else {
            cards
        }
    );
    layout(user, "groups", None, &html)
}

pub fn render_orders(user: &UserSession, tab: &str) -> String {
    let w = wallet::get_wallet(&user.id);
    let bal = fs::i64_field(&w, "balanceVnd");
    let debt = fs::i64_field(&w, "debtVnd");

    let tab_body = match tab {
        "transfer" => r#"
            <div class="card">
              <div class="card-title">💸 Chuyển Coin cho người dùng khác</div>
              <form method="POST" action="/action/transfer">
                <label class="muted">Tên đăng nhập người nhận (@username)</label>
                <input class="input" name="toUsername" placeholder="vd: nam2006" required />
                <label class="muted">Số Coin muốn chuyển</label>
                <input class="input" type="number" name="amount" placeholder="10000" min="1" required />
                <label class="muted">Lời nhắn</label>
                <input class="input" name="note" placeholder="Chuyển khoản nội bộ" />
                <button class="btn btn-green" type="submit">💸 Xác nhận chuyển Coin</button>
              </form>
            </div>
        "#
        .to_string(),
        "history" => {
            let txs = wallet::list_my_transactions(&user.id);
            let mut rows = String::new();
            for tx in &txs {
                let amt = fs::i64_field(tx, "amountVnd");
                let color = if amt >= 0 { "#34D399" } else { "#F87171" };
                let sign = if amt >= 0 { "+" } else { "" };
                rows.push_str(&format!(
                    r#"<div class="card">
                      <div class="row" style="justify-content:space-between">
                        <div style="font-weight:700">{t}</div>
                        <div style="font-weight:800;color:{color}">{sign}{a}</div>
                      </div>
                      <div class="muted">{n} • Số dư sau: {after}</div>
                    </div>"#,
                    t = esc(fs::str_field(tx, "title")),
                    color = color,
                    sign = sign,
                    a = esc(&wallet::format_coin(amt)),
                    n = esc(fs::str_field(tx, "note")),
                    after = esc(&wallet::format_coin(fs::i64_field(tx, "balanceAfterVnd")))
                ));
            }
            if rows.is_empty() {
                r#"<div class="card muted" style="text-align:center">Chưa có lịch sử giao dịch nào.</div>"#.to_string()
            } else {
                rows
            }
        }
        "installment" => format!(
            r#"
            <div class="card">
              <div class="card-title">💳 Quản lý Trả góp</div>
              <div style="font-size:18px;font-weight:800;color:#F87171;margin-bottom:8px">Dư nợ hiện tại: {debt}</div>
              <form method="POST" action="/action/repay-debt">
                <input class="input" type="number" name="amount" placeholder="Số Coin muốn trả nợ" min="1" required />
                <button class="btn btn-amber" type="submit">Thanh toán dư nợ</button>
              </form>
            </div>
            "#,
            debt = esc(&wallet::format_coin(debt))
        ),
        _ => r#"
            <div class="card">
              <div class="card-title">🛒 Đặt dịch vụ / Nâng cấp tài khoản</div>
              <form method="POST" action="/action/create-order">
                <label class="muted">Gói dịch vụ</label>
                <select name="serviceDetail">
                  <option value="Gói VIP Tích Xanh (50.000 Coin)">Gói VIP Tích Xanh — 50.000 Coin</option>
                  <option value="Gói Buff 1.000 Follower (30.000 Coin)">Gói Buff 1.000 Follower — 30.000 Coin</option>
                  <option value="Gói Quảng cáo Trang (100.000 Coin)">Gói Quảng cáo Trang — 100.000 Coin</option>
                </select>
                <label class="muted">Số Coin thanh toán</label>
                <input class="input" type="number" name="amount" value="50000" min="1000" required />
                <label class="muted">Hình thức</label>
                <select name="paymentMode">
                  <option value="INSTANT">Thanh toán ngay bằng Coin</option>
                  <option value="INSTALLMENT">Trả góp (3 tháng — lãi 2.5%)</option>
                </select>
                <button class="btn" type="submit">Xác nhận đặt đơn</button>
              </form>
            </div>
        "#
        .to_string(),
    };

    let html = format!(
        r#"
        <div class="warn-box">⚠️ Cảnh báo: đây là tiền ảo không liên quan đến tiền thật, nếu mất tiền chúng tôi không chịu trách nhiệm.</div>
        <div class="card" style="background:linear-gradient(135deg,#1D4ED8,#0F172A)">
          <div class="muted" style="color:#BFDBFE">Số dư Ví Coin hiện tại</div>
          <div style="font-size:28px;font-weight:900;color:#FBBF24;margin:4px 0">{bal}</div>
          <div class="muted" style="color:#CBD5E1">Dư nợ trả góp: {debt}</div>
        </div>
        <div class="tabs">
          <a class="tab {t1}" href="/orders?tab=shop">🛒 Đơn hàng</a>
          <a class="tab {t2}" href="/orders?tab=transfer">💸 Chuyển tiền</a>
          <a class="tab {t3}" href="/orders?tab=history">📜 Lịch sử</a>
          <a class="tab {t4}" href="/orders?tab=installment">💳 Trả góp</a>
        </div>
        {tab_body}
        "#,
        bal = esc(&wallet::format_coin(bal)),
        debt = esc(&wallet::format_coin(debt)),
        t1 = if tab == "shop" { "active" } else { "" },
        t2 = if tab == "transfer" { "active" } else { "" },
        t3 = if tab == "history" { "active" } else { "" },
        t4 = if tab == "installment" { "active" } else { "" },
        tab_body = tab_body
    );
    layout(user, "orders", None, &html)
}

pub fn render_games_hub(user: &UserSession) -> String {
    let html = r#"
        <div class="card">
          <div class="card-title">🎮 Kho Trò Chơi Chat Online Rust</div>
          <a class="menu-item" href="/games/doden">
            <span style="font-size:28px">🎲</span>
            <div style="flex:1">
              <div>Đỏ Đen (Tài Xỉu Multiplayer 20s)</div>
              <div class="muted">Kết nối chung toàn server • Thông báo thắng ≥ 50tr Coin • Chat live</div>
            </div>
            <span>›</span>
          </a>
          <a class="menu-item" href="/games/tienlen">
            <span style="font-size:28px">🃏</span>
            <div style="flex:1">
              <div>Tiến Lên Miền Nam (2/3/4 người + Bot AI)</div>
              <div class="muted">Phân hạng Nhất 70% / Nhì 30% / Ba hoàn 50% / Bét mất 100% • Chat phòng</div>
            </div>
            <span>›</span>
          </a>
        </div>
    "#;
    layout(user, "games", None, html)
}

pub fn render_doden(user: &UserSession) -> String {
    games::settle_pending_doden_bets(user);
    let (round_id, remaining) = games::current_doden_round();
    let prev_dice = games::dice_for_round(round_id - 1);
    let prev_sum = prev_dice[0] + prev_dice[1] + prev_dice[2];
    let prev_res = if prev_sum >= 11 { "TÀI 🔴" } else { "XỈU ⚫" };

    let anns = social::sort_desc_ts(fs::list_docs("doden_announcements", 5).unwrap_or_default());
    let ann_html = anns
        .first()
        .map(|a| format!(r#"<div class="marquee">{}</div>"#, esc(fs::str_field(a, "message"))))
        .unwrap_or_default();

    let bets = state().read().map(|s| s.doden_bets.clone()).unwrap_or_default();
    let mut bet_rows = String::new();
    for b in bets.iter().take(10) {
        let status = if !b.settled {
            "⏳ Đang chờ mở bát".to_string()
        } else if b.won {
            format!("✅ THẮNG +{}", wallet::format_coin(b.payout))
        } else {
            format!("❌ THUA ({}-{}-{})", b.dice[0], b.dice[1], b.dice[2])
        };
        bet_rows.push_str(&format!(
            r#"<div class="msg"><strong>Phiên #{}</strong> • Cửa <strong>{}</strong> • {} • {}</div>"#,
            b.round_id,
            esc(&b.side),
            esc(&wallet::format_coin(b.amount)),
            esc(&status)
        ));
    }

    let mut chat_msgs = social::sort_desc_ts(fs::list_docs("doden_chat", 15).unwrap_or_default());
    chat_msgs.reverse();
    let mut chat_html = String::new();
    for m in &chat_msgs {
        chat_html.push_str(&format!(
            r#"<div class="msg"><strong>{}:</strong> {}</div>"#,
            esc(fs::str_field(m, "senderName")),
            esc(fs::str_field(m, "content"))
        ));
    }

    let html = format!(
        r#"
        {ann_html}
        <div class="card" style="text-align:center">
          <div class="row" style="justify-content:space-between">
            <a href="/games" class="muted">← Kho game</a>
            <span class="pill">⏱️ Còn {rem}s • Phiên #{rid}</span>
          </div>
          <div style="margin-top:10px" class="muted">Kết quả phiên trước (#{prev_id}): <strong>{prev_res} ({prev_sum} điểm)</strong></div>
          <div class="dice-row">
            <div class="dice">{d1}</div>
            <div class="dice">{d2}</div>
            <div class="dice">{d3}</div>
          </div>
          <form method="POST" action="/action/doden-bet">
            <input class="input" type="number" name="amount" value="10000" min="1" placeholder="Nhập số Coin cược" />
            <div class="grid2" style="margin-bottom:8px">
              <button class="btn btn-red" type="submit" name="side" value="TAI">🔴 Cược TÀI (11-18)</button>
              <button class="btn" type="submit" name="side" value="XIU" style="background:#334155">⚫ Cược XỈU (3-10)</button>
            </div>
            <div class="grid2">
              <button class="btn btn-amber btn-sm" style="width:100%" type="submit" name="allin" value="TAI">🔥 ALL-IN TÀI</button>
              <button class="btn btn-amber btn-sm" style="width:100%" type="submit" name="allin" value="XIU">🔥 ALL-IN XỈU</button>
            </div>
          </form>
        </div>
        <div class="card">
          <div class="card-title">📜 Lịch sử đặt cược của bạn</div>
          {bet_rows}
        </div>
        <div class="card">
          <div class="card-title">💬 Chat trực tiếp Đỏ Đen</div>
          <div class="chat-box" style="max-height:180px">{chat_html}</div>
          <form method="POST" action="/action/doden-chat" class="row">
            <input class="input" name="content" placeholder="Chat với người chơi khác..." style="margin:0;flex:1" required />
            <button class="btn btn-sm" type="submit">Gửi</button>
          </form>
        </div>
        "#,
        ann_html = ann_html,
        rem = remaining,
        rid = round_id,
        prev_id = round_id - 1,
        prev_res = prev_res,
        prev_sum = prev_sum,
        d1 = prev_dice[0],
        d2 = prev_dice[1],
        d3 = prev_dice[2],
        bet_rows = if bet_rows.is_empty() {
            r#"<div class="muted">Chưa có lượt cược nào.</div>"#.to_string()
        } else {
            bet_rows
        },
        chat_html = if chat_html.is_empty() {
            r#"<div class="muted">Chưa có tin nhắn.</div>"#.to_string()
        } else {
            chat_html
        }
    );
    layout(user, "games", Some(4), &html)
}

pub fn render_tienlen(user: &UserSession, room_id: Option<&str>) -> String {
    if let Some(rid) = room_id {
        if let Ok(Some(room)) = fs::get_doc(&format!("tienlen_rooms/{}", rid)) {
            let status = fs::str_field(&room, "status");
            let bet = fs::i64_field(&room, "betAmountVnd");
            let turn_idx = fs::i64_field(&room, "currentTurnIndex") as usize;
            let players = room["players"].as_array().cloned().unwrap_or_default();

            let mut players_html = String::new();
            let mut my_cards: Vec<i32> = Vec::new();
            let mut my_turn = false;
            for (i, p) in players.iter().enumerate() {
                let pid = fs::str_field(p, "id");
                let pname = fs::str_field(p, "name");
                let cnt = p["cards"].as_array().map(|a| a.len()).unwrap_or(0);
                let rank = fs::i64_field(p, "rank");
                let is_turn = status == "PLAYING" && i == turn_idx;
                if pid == user.id {
                    my_turn = is_turn;
                    my_cards = p["cards"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect())
                        .unwrap_or_default();
                }
                let badge = if rank > 0 {
                    format!("🏆 Hạng #{}", rank)
                } else if is_turn {
                    "⚡ Đang đánh".to_string()
                } else {
                    format!("🃏 {} lá", cnt)
                };
                players_html.push_str(&format!(
                    r#"<div class="msg" style="border-color:{}"><strong>{}</strong> — {}</div>"#,
                    if is_turn { "#F59E0B" } else { "#334155" },
                    esc(pname),
                    esc(&badge)
                ));
            }

            let table_cards: Vec<i32> = room["tableCards"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect())
                .unwrap_or_default();
            let table_html = if table_cards.is_empty() {
                r#"<div class="muted">Bàn trống — đánh bộ bài bất kỳ!</div>"#.to_string()
            } else {
                table_cards
                    .iter()
                    .map(|&c| {
                        let red = c % 4 >= 2;
                        format!(
                            r#"<span class="card-chip {}">{}</span>"#,
                            if red { "red" } else { "" },
                            esc(&games::card_label(c))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            };

            let mut hand_html = String::new();
            for &c in &my_cards {
                let red = c % 4 >= 2;
                hand_html.push_str(&format!(
                    r#"<label class="card-chip {}"><input type="checkbox" name="card" value="{}" />{}</label>"#,
                    if red { "red" } else { "" },
                    c,
                    esc(&games::card_label(c))
                ));
            }

            let action_area = if status == "WAITING" || status == "FINISHED" {
                format!(
                    r#"<form method="POST" action="/action/tienlen-start">
                      <input type="hidden" name="roomId" value="{}" />
                      <button class="btn btn-green" type="submit">▶️ Bắt đầu ván mới</button>
                    </form>"#,
                    esc(rid)
                )
            } else if my_turn {
                format!(
                    r#"<form method="POST" action="/action/tienlen-play">
                      <input type="hidden" name="roomId" value="{rid}" />
                      <div class="row-wrap" style="margin-bottom:10px">{hand}</div>
                      <div class="grid2">
                        <button class="btn btn-green" type="submit" name="act" value="play">🃏 Đánh bài đã chọn</button>
                        <button class="btn btn-red" type="submit" name="act" value="pass">⏭️ Bỏ lượt</button>
                      </div>
                    </form>"#,
                    rid = esc(rid),
                    hand = hand_html
                )
            } else {
                format!(
                    r#"<div class="row-wrap" style="margin-bottom:8px">{hand}</div><div class="muted">Đang chờ người chơi khác đánh...</div>"#,
                    hand = hand_html
                )
            };

            let mut rchat = social::sort_desc_ts(
                fs::list_docs(&format!("tienlen_rooms/{}/chat", rid), 15).unwrap_or_default(),
            );
            rchat.reverse();
            let rchat_html = rchat
                .iter()
                .map(|m| {
                    format!(
                        r#"<div class="msg"><strong>{}:</strong> {}</div>"#,
                        esc(fs::str_field(m, "senderName")),
                        esc(fs::str_field(m, "content"))
                    )
                })
                .collect::<Vec<_>>()
                .join("");

            let html = format!(
                r#"
                <div class="card">
                  <div class="row" style="justify-content:space-between;margin-bottom:8px">
                    <a href="/games/tienlen" class="muted">← Danh sách phòng</a>
                    <span class="pill">🪙 Cược {bet} • {status}</span>
                  </div>
                  <div style="font-weight:800;font-size:17px;margin-bottom:8px">🃏 {rname} (#{code})</div>
                  <div class="muted" style="margin-bottom:8px">Thưởng phân hạng: Nhất 70% • Nhì 30% • Hạng 3 hoàn 50% • Hạng bét mất 100%</div>
                  <div style="display:flex;flex-direction:column;gap:6px;margin-bottom:10px">{players_html}</div>
                  <div class="card" style="background:#0F172A;text-align:center">
                    <div class="muted" style="margin-bottom:6px">{tlabel}</div>
                    <div class="row-wrap" style="justify-content:center">{table_html}</div>
                  </div>
                  {action_area}
                </div>
                <div class="card">
                  <div class="card-title">💬 Chat riêng phòng #{code}</div>
                  <div class="chat-box" style="max-height:160px">{rchat_html}</div>
                  <form method="POST" action="/action/tienlen-chat" class="row">
                    <input type="hidden" name="roomId" value="{rid}" />
                    <input class="input" name="content" placeholder="Chat trong phòng..." style="margin:0;flex:1" required />
                    <button class="btn btn-sm" type="submit">Gửi</button>
                  </form>
                </div>
                "#,
                bet = esc(&wallet::format_coin(bet)),
                status = esc(status),
                rname = esc(fs::str_field(&room, "roomName")),
                code = esc(fs::str_field(&room, "roomCode")),
                players_html = players_html,
                tlabel = esc(fs::str_field(&room, "tableLabel")),
                table_html = table_html,
                action_area = action_area,
                rchat_html = if rchat_html.is_empty() {
                    r#"<div class="muted">Chưa có tin nhắn trong phòng.</div>"#.to_string()
                } else {
                    rchat_html
                },
                rid = esc(rid)
            );
            return layout(user, "games", if my_turn { None } else { Some(5) }, &html);
        }
    }

    let rooms = social::sort_desc_ts(fs::list_docs("tienlen_rooms", 20).unwrap_or_default());
    let mut room_list = String::new();
    for r in &rooms {
        let rid = fs::str_field(r, "_id");
        let pcnt = r["players"].as_array().map(|a| a.len()).unwrap_or(0);
        let maxp = fs::i64_field(r, "maxPlayers");
        let bet = fs::i64_field(r, "betAmountVnd");
        room_list.push_str(&format!(
            r#"<div class="card">
              <div class="row" style="justify-content:space-between">
                <div><strong>🃏 {name}</strong> <span class="muted">(#{code})</span></div>
                <span class="pill">{pcnt}/{maxp} • {bet}</span>
              </div>
              <form method="POST" action="/action/tienlen-join" style="margin-top:8px">
                <input type="hidden" name="roomId" value="{rid}" />
                <button class="btn btn-sm" type="submit">Vào phòng</button>
              </form>
            </div>"#,
            name = esc(fs::str_field(r, "roomName")),
            code = esc(fs::str_field(r, "roomCode")),
            pcnt = pcnt,
            maxp = maxp,
            bet = esc(&wallet::format_coin(bet)),
            rid = esc(rid)
        ));
    }

    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">🃏 Tạo Phòng Tiến Lên Miền Nam</div>
          <form method="POST" action="/action/tienlen-create">
            <input class="input" name="roomName" placeholder="Tên phòng..." />
            <div class="grid2">
              <div>
                <label class="muted">Số người chơi</label>
                <select name="maxPlayers"><option value="4">4 người</option><option value="3">3 người</option><option value="2">2 người</option></select>
              </div>
              <div>
                <label class="muted">Số Bot AI</label>
                <select name="botCount"><option value="3">3 Bot</option><option value="2">2 Bot</option><option value="1">1 Bot</option><option value="0">0 Bot (Người thật)</option></select>
              </div>
            </div>
            <label class="muted">Tiền cược mỗi ván (Coin)</label>
            <input class="input" type="number" name="betAmount" value="10000" min="1000" required />
            <button class="btn btn-green" type="submit">➕ Tạo & Vào phòng ngay</button>
          </form>
        </div>
        {room_list}
        "#,
        room_list = if room_list.is_empty() {
            r#"<div class="card muted" style="text-align:center">Chưa có phòng nào. Hãy tạo phòng mới!</div>"#.to_string()
        } else {
            room_list
        }
    );
    layout(user, "games", None, &html)
}

pub fn render_pages(user: &UserSession) -> String {
    let pages = social::sort_desc_ts(fs::list_docs("fanpages", 20).unwrap_or_default());
    let ads = social::sort_desc_ts(fs::list_docs("fanpage_ads", 15).unwrap_or_default());
    let mut plist = String::new();
    for p in &pages {
        plist.push_str(&format!(
            r#"<div class="card"><strong>📢 {}</strong> <span class="muted">• {}</span><div class="muted" style="margin-top:4px">{}</div></div>"#,
            esc(fs::str_field(p, "name")),
            esc(fs::str_field(p, "category")),
            esc(fs::str_field(p, "bio"))
        ));
    }
    let mut adlist = String::new();
    for a in &ads {
        adlist.push_str(&format!(
            r#"<div class="card" style="border-color:#F59E0B"><strong>📣 {}</strong> <span class="pill">{}</span><div class="muted" style="margin-top:4px">{}</div></div>"#,
            esc(fs::str_field(a, "headline")),
            esc(&wallet::format_coin(fs::i64_field(a, "budgetVnd"))),
            esc(fs::str_field(a, "bodyText"))
        ));
    }
    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">📢 Tạo Trang (Fanpage)</div>
          <form method="POST" action="/action/create-page">
            <input class="input" name="name" placeholder="Tên Trang..." required />
            <input class="input" name="category" placeholder="Danh mục (vd: Giải trí, Công nghệ)" />
            <input class="input" name="bio" placeholder="Mô tả ngắn..." />
            <button class="btn" type="submit">Tạo Trang</button>
          </form>
        </div>
        <div class="card">
          <div class="card-title">📣 Tạo Chiến dịch Quảng cáo</div>
          <form method="POST" action="/action/create-ad">
            <input class="input" name="pageName" placeholder="Tên Trang chạy QC" required />
            <input class="input" name="headline" placeholder="Tiêu đề quảng cáo" required />
            <input class="input" name="bodyText" placeholder="Nội dung quảng cáo" required />
            <input class="input" type="number" name="budget" value="20000" min="10000" required />
            <button class="btn btn-amber" type="submit">Chạy Quảng cáo (Trừ Coin)</button>
          </form>
        </div>
        {plist}{adlist}
        "#
    );
    layout(user, "menu", None, &html)
}

pub fn render_donate(user: &UserSession) -> String {
    let qr = "https://img.vietqr.io/image/VCB-1028379177-compact2.png?addInfo=UNG%20HO%20CHAT%20ONLINE&accountName=HO%20NGOC%20NAM";
    let html = format!(
        r#"
        <div class="card" style="text-align:center">
          <div style="font-size:20px;font-weight:900;margin-bottom:6px">❤️ Ủng hộ phát triển Chat Online</div>
          <div class="muted" style="margin-bottom:12px">Quét mã VietQR hoặc bấm nút bên dưới để mở trực tiếp ứng dụng Vietcombank</div>
          <img src="{qr}" style="width:100%;max-width:300px;border-radius:14px;background:#fff;padding:6px;margin-bottom:12px" />
          <div style="font-weight:700;margin-bottom:10px">Vietcombank • STK: 1028379177 • HO NGOC NAM</div>
          <a class="btn btn-green" href="vcb://open">
            <img src="/assets/ic_vcb.png" style="width:22px;height:22px;border-radius:6px" /> Chuyển khoản qua App Vietcombank
          </a>
        </div>
        "#
    );
    layout(user, "menu", None, &html)
}

pub fn render_simple_section(user: &UserSession, section: &str) -> String {
    let html = match section {
        "reels" => {
            let reels = social::sort_desc_ts(fs::list_docs("reels_videos", 15).unwrap_or_default());
            let mut list = String::new();
            for r in &reels {
                list.push_str(&format!(
                    r#"<div class="card"><strong>🎬 {}</strong><div style="margin:6px 0">{}</div><a href="{}" style="color:#60A5FA;font-size:13px">{}</a></div>"#,
                    esc(fs::str_field(r, "authorName")),
                    esc(fs::str_field(r, "caption")),
                    esc(fs::str_field(r, "videoUrl")),
                    esc(fs::str_field(r, "videoUrl"))
                ));
            }
            format!(
                r#"<div class="card"><div class="card-title">🎬 Đăng Reel mới</div>
                <form method="POST" action="/action/create-reel">
                  <input class="input" name="caption" placeholder="Mô tả video..." required />
                  <input class="input" name="videoUrl" placeholder="Link video MP4 / YouTube..." required />
                  <button class="btn" type="submit">Đăng Reel</button>
                </form></div>{}"#,
                if list.is_empty() { r#"<div class="card muted">Chưa có Reel nào.</div>"#.to_string() } else { list }
            )
        }
        "saved" => {
            let udoc = fs::get_doc(&format!("users/{}", user.id)).ok().flatten();
            let saved_ids = udoc.as_ref().map(|d| fs::str_vec_field(d, "bookmarkedPostIds")).unwrap_or_default();
            if saved_ids.is_empty() {
                r#"<div class="card muted" style="text-align:center">Bạn chưa lưu bài viết nào.</div>"#.to_string()
            } else {
                let mut out = String::new();
                for pid in saved_ids {
                    if let Ok(Some(p)) = fs::get_doc(&format!("social_posts/{}", pid)) {
                        out.push_str(&format!(
                            r#"<div class="card"><strong>{}</strong><div style="margin-top:6px">{}</div></div>"#,
                            esc(fs::str_field(&p, "authorName")),
                            esc(fs::str_field(&p, "content"))
                        ));
                    }
                }
                out
            }
        }
        "friends" => {
            let users = fs::list_docs("users", 30).unwrap_or_default();
            let mut out = String::from(r#"<div class="card"><div class="card-title">🤝 Cộng đồng thành viên</div></div>"#);
            for u in &users {
                out.push_str(&format!(
                    r#"<div class="card"><div class="row"><div class="avatar">{}</div><div><strong>{}</strong><div class="muted">@{} • {}</div></div></div></div>"#,
                    esc(fs::str_field(u, "displayName").chars().next().unwrap_or('U').to_string().as_str()),
                    esc(fs::str_field(u, "displayName")),
                    esc(fs::str_field(u, "username")),
                    esc(fs::str_field(u, "role"))
                ));
            }
            out
        }
        "security" => format!(
            r#"<div class="card">
              <div class="card-title">🔐 Trung tâm Bảo mật (Rust RFC-6238 TOTP)</div>
              <div class="muted" style="margin-bottom:10px">Tài khoản: <strong>{}</strong> ({})</div>
              <form method="POST" action="/action/verify-totp">
                <input class="input" name="secret" placeholder="Mã Secret Base32 (vd: JBSWY3DPEHPK3PXP)" required />
                <input class="input" name="code" placeholder="Nhập mã 6 số từ Authenticator" required />
                <button class="btn btn-green" type="submit">Xác thực 2FA bằng Rust</button>
              </form>
            </div>"#,
            esc(&user.username),
            esc(&user.email)
        ),
        "download" => r#"<div class="card" style="text-align:center">
            <div style="font-size:40px">🦀</div>
            <div style="font-size:20px;font-weight:900;margin:6px 0">Chat Online Rust • v2.0-rust</div>
            <div class="muted" style="margin-bottom:14px">Phiên bản Android viết thuần bằng Rust (com.chatonline.io)</div>
            <a class="btn" href="https://github.com/NgocNam2006/chat_online_rust/releases/latest">⬇️ Tải bản mới nhất trên GitHub</a>
        </div>"#.to_string(),
        "admin" => {
            if user.role != "ADMIN" {
                r#"<div class="card flash-err">⛔ Chỉ Quản trị viên mới có quyền truy cập trang này!</div>"#.to_string()
            } else {
                let users = fs::list_docs("users", 30).unwrap_or_default();
                let mut urows = String::new();
                for u in &users {
                    let uid = fs::str_field(u, "_id");
                    let banned = fs::bool_field(u, "isBanned");
                    urows.push_str(&format!(
                        r#"<div class="card">
                          <div><strong>{}</strong> (@{}) • {}</div>
                          <div class="row" style="margin-top:8px">
                            <form method="POST" action="/action/admin-coin" class="row" style="flex:1">
                              <input type="hidden" name="targetUid" value="{uid}" />
                              <input class="input" type="number" name="delta" value="100000" style="margin:0;width:110px" />
                              <button class="btn btn-green btn-sm" type="submit">+Coin</button>
                            </form>
                            <form method="POST" action="/action/admin-ban">
                              <input type="hidden" name="targetUid" value="{uid}" />
                              <input type="hidden" name="ban" value="{next_ban}" />
                              <button class="btn btn-red btn-sm" type="submit">{ban_lbl}</button>
                            </form>
                          </div>
                        </div>"#,
                        esc(fs::str_field(u, "displayName")),
                        esc(fs::str_field(u, "username")),
                        esc(fs::str_field(u, "role")),
                        uid = esc(uid),
                        next_ban = if banned { "0" } else { "1" },
                        ban_lbl = if banned { "Mở khóa" } else { "Khóa" }
                    ));
                }
                format!(
                    r#"<div class="card"><div class="card-title">🛡️ Admin Control Panel (Pure Rust)</div><div class="muted">Tổng người dùng: {}</div></div>{}"#,
                    users.len(),
                    urows
                )
            }
        }
        _ => String::new(),
    };
    layout(user, "menu", None, &html)
}
