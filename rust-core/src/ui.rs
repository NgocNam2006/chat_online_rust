use crate::firestore as fs;
use crate::games;
use crate::social;
use crate::state::{is_dark_mode, state, take_flash, UserSession};
use crate::wallet;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn theme_css() -> String {
    let dark = is_dark_mode();
    let (bg, surface, border, text, muted, input_bg, msg_bg) = if dark {
        ("#18191A", "#242526", "#3E4042", "#E4E6EB", "#B0B3B8", "#3A3B3C", "#3A3B3C")
    } else {
        ("#F0F2F5", "#FFFFFF", "#E4E6EB", "#0F172A", "#64748B", "#F8FAFC", "#F1F5F9")
    };
    format!(
        r#"
*{{box-sizing:border-box;margin:0;padding:0;-webkit-tap-highlight-color:transparent}}
body{{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;background:{bg};color:{text};line-height:1.45;padding-bottom:24px}}
a{{color:inherit;text-decoration:none}}
.top-wrap{{position:sticky;top:0;z-index:50;background:{surface};border-bottom:1px solid {border}}}
.top-row1{{display:flex;align-items:center;gap:6px;padding:8px 10px 4px}}
.top-title{{flex:1;font-size:24px;font-weight:900;letter-spacing:-.5px;color:#1877F2;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.icon-btn{{width:36px;height:36px;border-radius:50%;background:{input_bg};border:1px solid {border};display:inline-flex;align-items:center;justify-content:center;font-size:17px;color:{text};flex-shrink:0}}
.top-tabs{{display:flex;overflow-x:auto;border-top:1px solid {border}}}
.top-tab{{flex:1;min-width:62px;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:8px 4px;font-size:11px;font-weight:700;color:{muted};border-bottom:3px solid transparent;gap:2px;white-space:nowrap}}
.top-tab.active{{color:#1877F2;border-bottom-color:#1877F2}}
.top-tab span{{font-size:18px;line-height:1}}
.container{{max-width:640px;margin:0 auto;padding:10px 12px}}
.card{{background:{surface};border:1px solid {border};border-radius:16px;padding:14px;margin-bottom:10px;box-shadow:0 1px 3px rgba(0,0,0,.05)}}
.card-title{{font-size:15px;font-weight:800;margin-bottom:8px;display:flex;align-items:center;justify-content:space-between;gap:8px}}
.muted{{color:{muted};font-size:12px}}
.input,select,textarea{{width:100%;background:{input_bg};border:1px solid {border};color:{text};border-radius:12px;padding:10px 12px;font-size:14px;margin-bottom:8px;outline:none}}
.input:focus,textarea:focus{{border-color:#1877F2}}
.btn{{display:inline-flex;align-items:center;justify-content:center;gap:6px;width:100%;background:#1877F2;color:#fff;border:none;border-radius:12px;padding:10px 14px;font-size:14px;font-weight:700;cursor:pointer;text-align:center}}
.btn-indigo{{background:#4F46E5}}
.btn-green{{background:#10B981}}
.btn-red{{background:#EF4444}}
.btn-amber{{background:#F59E0B;color:#fff}}
.btn-outline{{background:transparent;border:1px solid {border};color:{text}}}
.btn-sm{{width:auto;padding:7px 11px;font-size:12px;border-radius:10px}}
.row{{display:flex;gap:8px;align-items:center}}
.row-wrap{{display:flex;gap:6px;flex-wrap:wrap}}
.grid2{{display:grid;grid-template-columns:1fr 1fr;gap:8px}}
.grid3{{display:grid;grid-template-columns:1fr 1fr 1fr;gap:8px}}
.pill{{background:{input_bg};border:1px solid {border};border-radius:999px;padding:4px 10px;font-size:12px;font-weight:700;color:#D97706;display:inline-flex;align-items:center;gap:4px}}
.flash{{padding:10px 13px;border-radius:12px;margin-bottom:10px;font-size:13px;font-weight:600}}
.flash-ok{{background:rgba(16,185,129,.15);border:1px solid #10B981;color:#059669}}
.flash-err{{background:rgba(239,68,68,.15);border:1px solid #EF4444;color:#DC2626}}
.banner{{background:#EEF2FF;border:1px solid #818CF8;color:#3730A3;padding:9px 12px;border-radius:12px;font-size:12px;font-weight:700;margin-bottom:10px}}
.warn-box{{background:rgba(245,158,11,.15);border:1px solid #F59E0B;color:#B45309;padding:10px 12px;border-radius:12px;font-size:12px;font-weight:700;margin-bottom:10px}}
.tabs{{display:flex;gap:6px;overflow-x:auto;padding-bottom:6px;margin-bottom:10px}}
.tab{{white-space:nowrap;padding:7px 13px;border-radius:999px;background:{surface};border:1px solid {border};font-size:12px;font-weight:700;color:{muted}}}
.tab.active{{background:#1877F2;border-color:#1877F2;color:#fff}}
.avatar{{width:40px;height:40px;border-radius:50%;background:linear-gradient(135deg,#1877F2,#4F46E5);color:#fff;display:inline-flex;align-items:center;justify-content:center;font-weight:800;font-size:16px;flex-shrink:0}}
.post-img{{width:100%;max-height:320px;object-fit:cover;border-radius:12px;margin-top:8px}}
.story-strip{{display:flex;gap:8px;overflow-x:auto;padding-bottom:6px;margin-bottom:10px}}
.story-card{{min-width:94px;height:130px;border-radius:14px;padding:10px;display:flex;flex-direction:column;justify-content:space-between;color:#fff;font-size:12px;font-weight:700;flex-shrink:0}}
.chat-box{{max-height:330px;overflow-y:auto;display:flex;flex-direction:column;gap:8px;margin-bottom:10px;padding:4px 2px}}
.msg{{background:{msg_bg};border:1px solid {border};border-radius:13px;padding:8px 11px;font-size:13px}}
.msg.me{{background:#1877F2;border-color:#1877F2;color:#fff;margin-left:28px}}
.dice-row{{display:flex;justify-content:center;gap:12px;margin:12px 0}}
.dice{{width:54px;height:54px;border-radius:14px;background:#fff;color:#0F172A;border:2px solid #CBD5E1;font-size:26px;font-weight:900;display:flex;align-items:center;justify-content:center;box-shadow:0 4px 12px rgba(0,0,0,.15)}}
.card-chip{{display:inline-flex;align-items:center;justify-content:center;padding:8px 9px;border-radius:10px;background:#fff;color:#0F172A;font-weight:800;font-size:14px;border:2px solid #94A3B8;cursor:pointer;min-width:42px}}
.card-chip.red{{color:#DC2626}}
.card-chip input{{margin-right:4px}}
.marquee{{background:linear-gradient(90deg,#B45309,#D97706);border-radius:12px;padding:9px 12px;font-size:12px;font-weight:700;color:#FEF3C7;margin-bottom:10px}}
.menu-item{{display:flex;align-items:center;gap:12px;padding:12px;background:{surface};border:1px solid {border};border-radius:14px;margin-bottom:8px;font-weight:700;font-size:14px}}
.badge-v{{display:inline-flex;align-items:center;justify-content:center;width:16px;height:16px;border-radius:50%;background:#1877F2;color:#fff;font-size:10px;margin-left:4px}}
"#
    )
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
              <label class="muted">Tên hiển thị</label>
              <input class="input" name="displayName" value="{n}" placeholder="vd: Ngọc Nam" required />
              <label class="muted">Email (bắt buộc để nhận mã xác nhận)</label>
              <input class="input" type="email" name="email" value="{e}" placeholder="example@gmail.com" required />
              <label class="muted">Tên đăng nhập</label>
              <input class="input" name="username" value="{u}" placeholder="vd: ngocnam" required />
              <button class="btn btn-amber" type="submit">📧 Gửi mã xác nhận về Email</button>
            </form>
            <form method="POST" action="/action/register">
              <input type="hidden" name="username" value="{u}" />
              <input type="hidden" name="displayName" value="{n}" />
              <input type="hidden" name="email" value="{e}" />
              <label class="muted">Mã xác nhận OTP (6 chữ số)</label>
              <input class="input" name="otp" placeholder="Nhập 6 chữ số trong Email" required />
              <label class="muted">Mật khẩu (tối thiểu 6 ký tự)</label>
              <input class="input" type="password" name="password" placeholder="••••••••" required />
              <button class="btn btn-indigo" type="submit">Đăng ký tài khoản</button>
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
              <label class="muted">Email đã đăng ký tài khoản</label>
              <input class="input" type="email" name="email" value="{fe}" placeholder="example@gmail.com" required />
              <button class="btn btn-amber" type="submit">📧 Gửi mã OTP khôi phục</button>
            </form>
            <form method="POST" action="/action/reset-password">
              <input type="hidden" name="email" value="{fe}" />
              <label class="muted">Mã OTP 6 chữ số</label>
              <input class="input" name="otp" placeholder="Nhập 6 chữ số" required />
              <label class="muted">Mật khẩu mới</label>
              <input class="input" type="password" name="password" placeholder="••••••••" required />
              <button class="btn btn-indigo" type="submit">🔑 Đổi mật khẩu</button>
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
              <button class="btn btn-indigo" type="submit">Đăng nhập</button>
            </form>
            <div style="text-align:right;margin-top:10px">
              <a href="/auth?tab=forgot" style="color:#4F46E5;font-size:13px;font-weight:700">Quên mật khẩu?</a>
            </div>
        "#
        .to_string(),
    };

    format!(
        r#"<!DOCTYPE html><html lang="vi"><head><meta charset="UTF-8" />
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no" />
<title>Chat Online</title><style>{css}
body{{background:linear-gradient(180deg,#EEF2FF 0%,#F0FDFA 55%,#F8FAFC 100%)!important;color:#0F172A!important}}
.auth-card{{background:#FFFFFF;border-radius:24px;padding:22px;box-shadow:0 10px 30px rgba(79,70,229,.1);border:1px solid #E2E8F0}}
</style></head>
<body>
<div class="container" style="padding-top:34px">
  {flash}
  <div style="text-align:center;margin-bottom:20px">
    <div style="width:74px;height:74px;border-radius:50%;background:rgba(79,70,229,.14);color:#4F46E5;font-size:36px;display:inline-flex;align-items:center;justify-content:center;margin-bottom:10px">💬</div>
    <div style="font-size:28px;font-weight:900;color:#0F172A">Chat Online</div>
    <div style="font-size:13px;color:#64748B">Mạng xã hội &amp; Trò chuyện cộng đồng trực tuyến</div>
  </div>
  <div class="auth-card">
    <div class="grid2" style="margin-bottom:14px">
      <a class="btn {a1}" href="/auth?tab=login">Đăng nhập</a>
      <a class="btn {a2}" href="/auth?tab=register">Đăng ký mới</a>
    </div>
    {body}
    <div style="text-align:center;margin:14px 0;color:#64748B;font-size:12px">— hoặc —</div>
    <form method="POST" action="/action/guest">
      <button class="btn btn-outline" type="submit" style="border-color:#10B981;color:#059669">🧭 Vào nhanh bằng chế độ Khách (Guest)</button>
    </form>
  </div>
</div></body></html>"#,
        css = theme_css(),
        flash = flash_html(),
        a1 = if tab == "login" { "btn-indigo" } else { "btn-outline" },
        a2 = if tab == "register" { "btn-indigo" } else { "btn-outline" },
        body = body
    )
}

fn tab_label(route: &str) -> &'static str {
    match route {
        "feed" => "Bảng tin",
        "chat" => "Chat",
        "notifications" => "Thông báo",
        "donate" => "Donate",
        "settings" => "Cài đặt",
        "admin" => "Admin",
        "profile" => "Cá nhân",
        "orders" => "Đơn hàng & Thanh toán",
        "voucher" => "Nhập Voucher",
        "games" => "Trò chơi",
        "groups" => "Hội nhóm",
        "pages" => "Trang",
        "reels" => "Reels",
        "saved" => "Đã lưu",
        "security" => "Trung tâm Bảo mật",
        _ => "Chat Online",
    }
}

fn layout(user: &UserSession, route: &str, refresh_sec: Option<u32>, content: &str) -> String {
    let sys = social::get_system_config();
    let ann = fs::str_field(&sys, "announcement");
    let ann_html = if !ann.is_empty() {
        format!(r#"<div class="banner">📢 Thông báo hệ thống: {}</div>"#, esc(ann))
    } else {
        String::new()
    };
    let admin_tab = if user.role == "ADMIN" || user.role == "COLLABORATOR" {
        format!(
            r#"<a class="top-tab {}" href="/admin"><span>🛡️</span>{}</a>"#,
            if route == "admin" { "active" } else { "" },
            if user.role == "ADMIN" { "Admin" } else { "CTV" }
        )
    } else {
        String::new()
    };
    let meta_refresh = refresh_sec
        .map(|s| format!(r#"<meta http-equiv="refresh" content="{}" />"#, s))
        .unwrap_or_default();

    format!(
        r#"<!DOCTYPE html><html lang="vi"><head><meta charset="UTF-8" />
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no" />
{meta_refresh}
<title>Chat Online</title><style>{css}</style></head>
<body>
<div class="top-wrap">
  <div class="top-row1">
    <a class="icon-btn" href="/menu">☰</a>
    <div class="top-title">{title}</div>
    <a class="icon-btn" href="/feed?compose=1">➕</a>
    <a class="icon-btn" href="/feed?search=1">🔍</a>
    <a class="icon-btn" href="/chat">💬</a>
  </div>
  <div class="top-tabs">
    <a class="top-tab {c_feed}" href="/feed"><span>🏠</span>Bảng tin</a>
    <a class="top-tab {c_chat}" href="/chat"><span>💬</span>Chat</a>
    <a class="top-tab {c_notif}" href="/notifications"><span>🔔</span>Thông báo</a>
    <a class="top-tab {c_donate}" href="/donate"><span>❤️</span>Donate</a>
    <a class="top-tab {c_set}" href="/settings"><span>⚙️</span>Cài đặt</a>
    {admin_tab}
    <a class="top-tab {c_prof}" href="/profile"><span>👤</span>Cá nhân</a>
  </div>
</div>
<div class="container">
  {ann_html}
  {flash}
  {content}
</div>
</body></html>"#,
        meta_refresh = meta_refresh,
        css = theme_css(),
        title = tab_label(route),
        c_feed = if route == "feed" { "active" } else { "" },
        c_chat = if route == "chat" { "active" } else { "" },
        c_notif = if route == "notifications" { "active" } else { "" },
        c_donate = if route == "donate" { "active" } else { "" },
        c_set = if route == "settings" { "active" } else { "" },
        admin_tab = admin_tab,
        c_prof = if route == "profile" { "active" } else { "" },
        ann_html = ann_html,
        flash = flash_html(),
        content = content
    )
}

pub fn render_menu(user: &UserSession) -> String {
    let dark = is_dark_mode();
    let theme_lbl = if dark { "☀️ Chuyển chế độ Sáng" } else { "🌙 Chuyển chế độ Tối" };
    let html = format!(
        r#"
        <div class="card">
          <div class="row">
            <div class="avatar">{init}</div>
            <div>
              <div style="font-weight:800;font-size:16px">{name}</div>
              <div class="muted">@{uname} • {role} • v3.0-rust</div>
            </div>
          </div>
        </div>
        <form method="POST" action="/action/toggle-theme">
          <button class="menu-item" style="width:100%;cursor:pointer;text-align:left" type="submit">{theme_lbl}</button>
        </form>
        <a class="menu-item" href="/reels">🎬 Reels • Video ngắn</a>
        <a class="menu-item" href="/pages">🚩 Trang</a>
        <a class="menu-item" href="/orders">💰 Đơn hàng và thanh toán</a>
        <a class="menu-item" href="/voucher">🎟️ Nhập Voucher</a>
        <a class="menu-item" href="/games">🎮 Trò chơi</a>
        <a class="menu-item" href="/groups">👥 Hội nhóm cộng đồng</a>
        <a class="menu-item" href="/saved">🔖 Bài viết đã lưu</a>
        <a class="menu-item" href="/settings">⚙️ Cài đặt &amp; Bảo mật</a>
        <form method="POST" action="/action/logout" style="margin-top:8px">
          <button class="btn btn-red" type="submit">🚪 Đăng xuất ({name})</button>
        </form>
        "#,
        init = esc(user.display_name.chars().next().unwrap_or('U').to_string().as_str()),
        name = esc(&user.display_name),
        uname = esc(&user.username),
        role = esc(&user.role),
        theme_lbl = theme_lbl
    );
    layout(user, "menu", None, &html)
}

pub fn render_feed(user: &UserSession, search_q: &str, show_search: bool) -> String {
    let stories = social::sort_desc_ts(fs::list_docs("stories", 15).unwrap_or_default());
    let mut posts = social::sort_desc_ts(fs::list_docs("social_posts", 30).unwrap_or_default());
    let q_low = search_q.trim().to_ascii_lowercase();
    if !q_low.is_empty() {
        posts.retain(|p| {
            fs::str_field(p, "content").to_ascii_lowercase().contains(&q_low)
                || fs::str_field(p, "authorName").to_ascii_lowercase().contains(&q_low)
        });
    }

    let search_bar = if show_search || !q_low.is_empty() {
        format!(
            r#"<div class="card"><form method="GET" action="/feed" class="row">
              <input class="input" name="q" value="{}" placeholder="Tìm bài viết hoặc tác giả..." style="margin:0;flex:1" />
              <button class="btn btn-sm" type="submit">Tìm</button>
            </form></div>"#,
            esc(search_q)
        )
    } else {
        String::new()
    };

    let mut story_html = String::new();
    for st in stories.iter().take(10) {
        let bg = fs::str_field(st, "bgColorHex");
        let bg = if bg.is_empty() { "#1877F2" } else { bg };
        story_html.push_str(&format!(
            r#"<div class="story-card" style="background:{bg}"><div>{txt}</div><div style="font-size:11px;opacity:.92">{auth}</div></div>"#,
            bg = esc(bg),
            txt = esc(fs::str_field(st, "textContent")),
            auth = esc(fs::str_field(st, "authorName"))
        ));
    }

    let mut posts_html = String::new();
    for p in &posts {
        let pid = fs::str_field(p, "_id");
        let likes = fs::str_vec_field(p, "likedBy").len() as i64 + fs::i64_field(p, "boostedLikes");
        let cmt_cnt = fs::i64_field(p, "commentCount");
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
                <div><div style="font-weight:800">{auth}</div><div class="muted">Bảng tin cộng đồng</div></div>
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
              <form method="POST" action="/action/comment-post" class="row" style="margin-top:8px">
                <input type="hidden" name="postId" value="{pid}" />
                <input class="input" name="content" placeholder="Viết bình luận ({cmt_cnt})..." style="margin:0;flex:1;padding:7px 10px;font-size:13px" />
                <button class="btn btn-sm" type="submit">Gửi</button>
              </form>
            </div>"#,
            init = esc(fs::str_field(p, "authorName").chars().next().unwrap_or('U').to_string().as_str()),
            auth = esc(fs::str_field(p, "authorName")),
            content = esc(fs::str_field(p, "content")),
            img_tag = img_tag,
            pid = esc(pid),
            likes = likes,
            cmt_cnt = cmt_cnt
        ));
    }

    let html = format!(
        r#"
        {search_bar}
        <div class="card">
          <div class="card-title">✨ Story 24h</div>
          <form method="POST" action="/action/create-story" class="row">
            <input class="input" name="text" placeholder="Chia sẻ khoảnh khắc..." style="margin:0;flex:1" />
            <button class="btn btn-sm" type="submit">Đăng</button>
          </form>
        </div>
        {stories_wrap}
        <div class="card">
          <div class="card-title">📝 Tạo bài viết mới</div>
          <form method="POST" action="/action/create-post">
            <textarea class="input" name="content" rows="2" placeholder="Bạn đang nghĩ gì thế?"></textarea>
            <input class="input" name="imageUrl" placeholder="URL hình ảnh đính kèm (tùy chọn)" />
            <button class="btn" type="submit">Đăng bài viết</button>
          </form>
        </div>
        {posts_html}
        "#,
        search_bar = search_bar,
        stories_wrap = if story_html.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="story-strip">{}</div>"#, story_html)
        },
        posts_html = if posts_html.is_empty() {
            r#"<div class="card muted" style="text-align:center">Chưa có bài viết nào.</div>"#.to_string()
        } else {
            posts_html
        }
    );
    layout(user, "feed", None, &html)
}

pub fn render_chat(user: &UserSession, sub: &str, partner: Option<&str>, group_chat_id: Option<&str>) -> String {
    let sub_tabs = format!(
        r#"<div class="tabs">
          <a class="tab {t1}" href="/chat?sub=global">🌐 Chat Chung</a>
          <a class="tab {t2}" href="/chat?sub=private">🔒 Chat Riêng</a>
          <a class="tab {t3}" href="/chat?sub=group">👥 Chat Nhóm</a>
        </div>"#,
        t1 = if sub == "global" { "active" } else { "" },
        t2 = if sub == "private" { "active" } else { "" },
        t3 = if sub == "group" { "active" } else { "" },
    );

    let body = match sub {
        "private" => {
            if let Some(pid) = partner {
                let room = social::private_room_id(&user.id, pid);
                let mut msgs = social::sort_desc_ts(
                    fs::list_docs(&format!("private_chats/{}/messages", room), 30).unwrap_or_default(),
                );
                msgs.reverse();
                let list = msgs
                    .iter()
                    .map(|m| {
                        let mine = fs::str_field(m, "senderId") == user.id;
                        format!(
                            r#"<div class="msg {cls}"><div style="font-size:11px;font-weight:700;opacity:.85">{s}</div><div>{c}</div></div>"#,
                            cls = if mine { "me" } else { "" },
                            s = esc(fs::str_field(m, "senderName")),
                            c = esc(fs::str_field(m, "content"))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("");
                format!(
                    r#"<div class="card">
                      <div class="card-title"><a href="/chat?sub=private">← Chọn người chat</a><span>🔒 Chat Riêng</span></div>
                      <div class="chat-box">{list}</div>
                      <form method="POST" action="/action/send-private" class="row">
                        <input type="hidden" name="partnerId" value="{pid}" />
                        <input class="input" name="content" placeholder="Nhập tin nhắn riêng..." style="margin:0;flex:1" required />
                        <button class="btn btn-sm" type="submit">Gửi</button>
                      </form>
                    </div>"#,
                    list = if list.is_empty() { r#"<div class="muted">Hãy bắt đầu cuộc trò chuyện!</div>"#.to_string() } else { list },
                    pid = esc(pid)
                )
            } else {
                let users = fs::list_docs("users", 30).unwrap_or_default();
                let mut rows = String::new();
                for u in &users {
                    let uid = fs::str_field(u, "_id");
                    if uid == user.id {
                        continue;
                    }
                    rows.push_str(&format!(
                        r#"<a class="menu-item" href="/chat?sub=private&partner={uid}">
                          <div class="avatar">{init}</div>
                          <div style="flex:1"><div>{name}</div><div class="muted">@{uname}</div></div>
                          <span>💬</span>
                        </a>"#,
                        uid = esc(uid),
                        init = esc(fs::str_field(u, "displayName").chars().next().unwrap_or('U').to_string().as_str()),
                        name = esc(fs::str_field(u, "displayName")),
                        uname = esc(fs::str_field(u, "username"))
                    ));
                }
                if rows.is_empty() {
                    r#"<div class="card muted">Chưa có thành viên khác để nhắn tin riêng.</div>"#.to_string()
                } else {
                    rows
                }
            }
        }
        "group" => {
            if let Some(gcid) = group_chat_id {
                let mut msgs = social::sort_desc_ts(
                    fs::list_docs(&format!("group_chats/{}/messages", gcid), 30).unwrap_or_default(),
                );
                msgs.reverse();
                let list = msgs
                    .iter()
                    .map(|m| {
                        let mine = fs::str_field(m, "senderId") == user.id;
                        format!(
                            r#"<div class="msg {cls}"><div style="font-size:11px;font-weight:700;opacity:.85">{s}</div><div>{c}</div></div>"#,
                            cls = if mine { "me" } else { "" },
                            s = esc(fs::str_field(m, "senderName")),
                            c = esc(fs::str_field(m, "content"))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("");
                format!(
                    r#"<div class="card">
                      <div class="card-title"><a href="/chat?sub=group">← Danh sách nhóm</a><span>👥 Chat Nhóm</span></div>
                      <div class="chat-box">{list}</div>
                      <form method="POST" action="/action/send-gc" class="row">
                        <input type="hidden" name="gcId" value="{gcid}" />
                        <input class="input" name="content" placeholder="Nhắn vào nhóm..." style="margin:0;flex:1" required />
                        <button class="btn btn-sm" type="submit">Gửi</button>
                      </form>
                    </div>"#,
                    list = if list.is_empty() { r#"<div class="muted">Chưa có tin nhắn.</div>"#.to_string() } else { list },
                    gcid = esc(gcid)
                )
            } else {
                let gcs = fs::list_docs("group_chats", 20).unwrap_or_default();
                let mut rows = String::new();
                for g in &gcs {
                    let gid = fs::str_field(g, "_id");
                    rows.push_str(&format!(
                        r#"<a class="menu-item" href="/chat?sub=group&gc={gid}">
                          <span style="font-size:24px">{emoji}</span>
                          <div style="flex:1"><div>{name}</div><div class="muted">{last}</div></div>
                          <span>›</span>
                        </a>"#,
                        gid = esc(gid),
                        emoji = esc(fs::str_field(g, "avatarEmoji")),
                        name = esc(fs::str_field(g, "name")),
                        last = esc(fs::str_field(g, "lastMessage"))
                    ));
                }
                format!(
                    r#"<div class="card"><div class="card-title">➕ Tạo Nhóm Chat mới</div>
                    <form method="POST" action="/action/create-gc" class="row">
                      <input class="input" name="name" placeholder="Tên nhóm chat..." style="margin:0;flex:1" required />
                      <button class="btn btn-sm" type="submit">Tạo</button>
                    </form></div>{}"#,
                    if rows.is_empty() { r#"<div class="card muted">Chưa có nhóm chat nào.</div>"#.to_string() } else { rows }
                )
            }
        }
        _ => {
            let mut msgs = social::sort_desc_ts(fs::list_docs("global_chat", 30).unwrap_or_default());
            msgs.reverse();
            let list = msgs
                .iter()
                .map(|m| {
                    let mine = fs::str_field(m, "senderId") == user.id;
                    format!(
                        r#"<div class="msg {cls}"><div style="font-size:11px;font-weight:700;opacity:.85">{s}</div><div>{c}</div></div>"#,
                        cls = if mine { "me" } else { "" },
                        s = esc(fs::str_field(m, "senderName")),
                        c = esc(fs::str_field(m, "content"))
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            format!(
                r#"<div class="card">
                  <div class="card-title">🌐 Phòng Chat Chung <a class="btn btn-outline btn-sm" href="/chat?sub=global">🔄</a></div>
                  <div class="chat-box">{list}</div>
                  <form method="POST" action="/action/send-chat" class="row">
                    <input class="input" name="content" placeholder="Nhập tin nhắn cộng đồng..." style="margin:0;flex:1" required />
                    <button class="btn btn-sm" type="submit">Gửi</button>
                  </form>
                </div>"#,
                list = if list.is_empty() { r#"<div class="muted">Chưa có tin nhắn nào.</div>"#.to_string() } else { list }
            )
        }
    };

    layout(user, "chat", Some(7), &format!("{}{}", sub_tabs, body))
}

pub fn render_notifications(user: &UserSession) -> String {
    let reqs = fs::query_eq("friend_requests", "toUserId", &serde_json::json!(user.id)).unwrap_or_default();
    let pending: Vec<_> = reqs.into_iter().filter(|r| fs::str_field(r, "status") == "PENDING").collect();
    let notifs = social::sort_desc_ts(
        fs::list_docs(&format!("users/{}/notifications", user.id), 20).unwrap_or_default(),
    );
    let users = fs::list_docs("users", 20).unwrap_or_default();

    let mut req_html = String::new();
    for r in &pending {
        let rid = fs::str_field(r, "_id");
        req_html.push_str(&format!(
            r#"<div class="card">
              <div style="font-weight:700;margin-bottom:8px">🤝 {} muốn kết bạn với bạn</div>
              <div class="grid2">
                <form method="POST" action="/action/friend-respond"><input type="hidden" name="reqId" value="{rid}" /><input type="hidden" name="accept" value="1" /><button class="btn btn-sm" style="width:100%">Chấp nhận</button></form>
                <form method="POST" action="/action/friend-respond"><input type="hidden" name="reqId" value="{rid}" /><input type="hidden" name="accept" value="0" /><button class="btn btn-outline btn-sm" style="width:100%">Từ chối</button></form>
              </div>
            </div>"#,
            esc(fs::str_field(r, "fromUserName")),
            rid = esc(rid)
        ));
    }

    let mut notif_html = String::new();
    for n in &notifs {
        notif_html.push_str(&format!(
            r#"<div class="card"><strong>🔔 {}</strong><div class="muted" style="margin-top:4px">{}</div></div>"#,
            esc(fs::str_field(n, "title")),
            esc(fs::str_field(n, "body"))
        ));
    }

    let mut suggest_html = String::new();
    for u in users.iter().take(10) {
        let uid = fs::str_field(u, "_id");
        if uid == user.id {
            continue;
        }
        suggest_html.push_str(&format!(
            r#"<div class="card"><div class="row" style="justify-content:space-between">
              <div><strong>{}</strong> <span class="muted">@{}</span></div>
              <form method="POST" action="/action/friend-add"><input type="hidden" name="toUid" value="{}" /><button class="btn btn-sm">➕ Kết bạn</button></form>
            </div></div>"#,
            esc(fs::str_field(u, "displayName")),
            esc(fs::str_field(u, "username")),
            esc(uid)
        ));
    }

    let html = format!(
        r#"
        <div class="card"><div class="card-title">🤝 Lời mời kết bạn ({})</div></div>
        {}
        <div class="card"><div class="card-title">🔔 Thông báo hoạt động</div></div>
        {}
        <div class="card"><div class="card-title">✨ Gợi ý kết bạn</div></div>
        {}
        "#,
        pending.len(),
        if req_html.is_empty() { r#"<div class="card muted">Không có lời mời kết bạn mới.</div>"#.to_string() } else { req_html },
        if notif_html.is_empty() { r#"<div class="card muted">Chưa có thông báo nào.</div>"#.to_string() } else { notif_html },
        suggest_html
    );
    layout(user, "notifications", None, &html)
}

pub fn render_profile(user: &UserSession) -> String {
    let udoc = fs::get_doc(&format!("users/{}", user.id)).ok().flatten();
    let meta = fs::get_doc(&format!("user_social_meta/{}", user.id)).ok().flatten();
    let verified = meta.as_ref().map(|m| fs::bool_field(m, "isVerified")).unwrap_or(false);
    let bio = udoc.as_ref().map(|d| fs::str_field(d, "bio")).unwrap_or("Thành viên Chat Online");
    let thought = udoc.as_ref().map(|d| fs::str_field(d, "thoughtNote")).unwrap_or("");
    let city = udoc.as_ref().map(|d| fs::str_field(d, "currentCity")).unwrap_or("");
    let friends = udoc.as_ref().map(|d| fs::str_vec_field(d, "friendIds").len()).unwrap_or(0);
    let my_posts = social::sort_desc_ts(
        fs::query_eq("social_posts", "authorId", &serde_json::json!(user.id)).unwrap_or_default(),
    );

    let mut plist = String::new();
    for p in &my_posts {
        plist.push_str(&format!(
            r#"<div class="card"><strong>{}</strong><div style="margin-top:6px;white-space:pre-wrap">{}</div></div>"#,
            esc(&user.display_name),
            esc(fs::str_field(p, "content"))
        ));
    }

    let html = format!(
        r#"
        <div class="card" style="padding:0;overflow:hidden">
          <div style="height:96px;background:linear-gradient(135deg,#1877F2,#4F46E5)"></div>
          <div style="padding:0 16px 16px;margin-top:-32px">
            <div class="avatar" style="width:68px;height:68px;font-size:26px;border:4px solid #fff">{init}</div>
            <div style="font-size:20px;font-weight:900;margin-top:8px">{name}{vbadge}</div>
            <div class="muted">@{uname} • {friends} bạn bè • {role}</div>
            {thought_html}
            <div style="margin-top:8px;font-size:14px">{bio}</div>
            {city_html}
            <div class="grid2" style="margin-top:12px">
              <a class="btn btn-sm" style="width:100%" href="/settings">✏️ Chỉnh sửa hồ sơ</a>
              <a class="btn btn-outline btn-sm" style="width:100%" href="/orders">🪙 Ví Coin</a>
            </div>
          </div>
        </div>
        <div class="card"><div class="card-title">📝 Bài viết của bạn ({pcnt})</div></div>
        {plist}
        "#,
        init = esc(user.display_name.chars().next().unwrap_or('U').to_string().as_str()),
        name = esc(&user.display_name),
        vbadge = if verified { r#"<span class="badge-v">✓</span>"# } else { "" },
        uname = esc(&user.username),
        friends = friends,
        role = esc(&user.role),
        thought_html = if thought.is_empty() { String::new() } else { format!(r#"<div class="pill" style="margin-top:6px">💭 {}</div>"#, esc(thought)) },
        bio = esc(bio),
        city_html = if city.is_empty() { String::new() } else { format!(r#"<div class="muted" style="margin-top:4px">📍 Sống tại {}</div>"#, esc(city)) },
        pcnt = my_posts.len(),
        plist = if plist.is_empty() { r#"<div class="card muted" style="text-align:center">Bạn chưa đăng bài viết nào.</div>"#.to_string() } else { plist }
    );
    layout(user, "profile", None, &html)
}

pub fn render_settings(user: &UserSession) -> String {
    let udoc = fs::get_doc(&format!("users/{}", user.id)).ok().flatten();
    let bio = udoc.as_ref().map(|d| fs::str_field(d, "bio")).unwrap_or("");
    let thought = udoc.as_ref().map(|d| fs::str_field(d, "thoughtNote")).unwrap_or("");
    let gender = udoc.as_ref().map(|d| fs::str_field(d, "gender")).unwrap_or("Nam");
    let birthday = udoc.as_ref().map(|d| fs::str_field(d, "birthday")).unwrap_or("");
    let city = udoc.as_ref().map(|d| fs::str_field(d, "currentCity")).unwrap_or("");

    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">👤 Chỉnh sửa Hồ sơ cá nhân</div>
          <form method="POST" action="/action/update-profile">
            <label class="muted">Tên hiển thị</label>
            <input class="input" name="displayName" value="{name}" required />
            <label class="muted">Ảnh đại diện (URL hoặc Emoji)</label>
            <input class="input" name="avatarUrl" value="{avatar}" placeholder="😎 hoặc https://..." />
            <label class="muted">Ghi chú suy nghĩ (Thought Note)</label>
            <input class="input" name="thoughtNote" value="{thought}" placeholder="Hôm nay bạn thấy thế nào?" />
            <label class="muted">Tiểu sử (Bio)</label>
            <textarea class="input" name="bio" rows="2">{bio}</textarea>
            <div class="grid2">
              <div><label class="muted">Giới tính</label><input class="input" name="gender" value="{gender}" /></div>
              <div><label class="muted">Ngày sinh</label><input class="input" name="birthday" value="{bday}" placeholder="dd/mm/yyyy" /></div>
            </div>
            <label class="muted">Thành phố hiện tại</label>
            <input class="input" name="city" value="{city}" placeholder="VD: TP. Hồ Chí Minh" />
            <button class="btn" type="submit">💾 Lưu thay đổi hồ sơ</button>
          </form>
        </div>
        <div class="card">
          <div class="card-title">✓ Xác minh Tích Xanh &amp; Bảo mật</div>
          <div class="grid2" style="margin-bottom:10px">
            <form method="POST" action="/action/request-verify"><button class="btn btn-indigo btn-sm" style="width:100%">✓ Xin cấp Tích Xanh</button></form>
            <a class="btn btn-outline btn-sm" style="width:100%" href="/security">🔐 Trung tâm Bảo mật 2FA</a>
          </div>
          <form method="POST" action="/action/change-password">
            <label class="muted">Đổi mật khẩu tài khoản</label>
            <input class="input" type="password" name="oldPass" placeholder="Mật khẩu hiện tại" required />
            <input class="input" type="password" name="newPass" placeholder="Mật khẩu mới (tối thiểu 6 ký tự)" required />
            <button class="btn btn-amber" type="submit">🔑 Đổi mật khẩu</button>
          </form>
        </div>
        <div class="card">
          <div class="card-title">🔄 Cập nhật ứng dụng (GitHub)</div>
          <div class="muted" style="margin-bottom:10px">Phiên bản hiện tại: <strong>v3.0-rust</strong> (com.chatonline.io)</div>
          <form method="POST" action="/action/check-update">
            <button class="btn btn-green" type="submit">🔍 Kiểm tra cập nhật mới trên GitHub</button>
          </form>
        </div>
        "#,
        name = esc(&user.display_name),
        avatar = esc(&user.avatar_url),
        thought = esc(thought),
        bio = esc(bio),
        gender = esc(gender),
        bday = esc(birthday),
        city = esc(city)
    );
    layout(user, "settings", None, &html)
}

pub fn render_admin(user: &UserSession, tab: &str) -> String {
    if user.role != "ADMIN" && user.role != "COLLABORATOR" {
        return layout(user, "admin", None, r#"<div class="card flash-err">⛔ Bạn không có quyền truy cập Quản trị!</div>"#);
    }
    let tabs = format!(
        r#"<div class="tabs">
          <a class="tab {t1}" href="/admin?tab=overview">📊 Tổng quan</a>
          <a class="tab {t2}" href="/admin?tab=users">👥 Thành viên</a>
          <a class="tab {t3}" href="/admin?tab=orders">🛒 Đơn hàng</a>
          <a class="tab {t4}" href="/admin?tab=verify">✓ Tích xanh &amp; Voucher</a>
          <a class="tab {t5}" href="/admin?tab=system">⚙️ Hệ thống</a>
        </div>"#,
        t1 = if tab == "overview" { "active" } else { "" },
        t2 = if tab == "users" { "active" } else { "" },
        t3 = if tab == "orders" { "active" } else { "" },
        t4 = if tab == "verify" { "active" } else { "" },
        t5 = if tab == "system" { "active" } else { "" },
    );

    let body = match tab {
        "users" => {
            let users = fs::list_docs("users", 40).unwrap_or_default();
            let mut out = String::new();
            for u in &users {
                let uid = fs::str_field(u, "_id");
                let banned = fs::bool_field(u, "isBanned");
                out.push_str(&format!(
                    r#"<div class="card">
                      <div><strong>{}</strong> (@{}) • <span class="muted">{}</span></div>
                      <div class="row-wrap" style="margin-top:8px">
                        <form method="POST" action="/action/admin-coin" class="row">
                          <input type="hidden" name="targetUid" value="{uid}" />
                          <input class="input" type="number" name="delta" value="100000" style="margin:0;width:110px" />
                          <button class="btn btn-green btn-sm" type="submit">+Coin</button>
                        </form>
                        <form method="POST" action="/action/admin-verify">
                          <input type="hidden" name="targetUid" value="{uid}" />
                          <button class="btn btn-sm" type="submit">✓ Tích xanh</button>
                        </form>
                        <form method="POST" action="/action/admin-ban">
                          <input type="hidden" name="targetUid" value="{uid}" />
                          <input type="hidden" name="ban" value="{nb}" />
                          <button class="btn btn-red btn-sm" type="submit">{bl}</button>
                        </form>
                      </div>
                    </div>"#,
                    esc(fs::str_field(u, "displayName")),
                    esc(fs::str_field(u, "username")),
                    esc(fs::str_field(u, "role")),
                    uid = esc(uid),
                    nb = if banned { "0" } else { "1" },
                    bl = if banned { "Mở khóa" } else { "Khóa" }
                ));
            }
            out
        }
        "orders" => {
            let orders = wallet::list_all_orders();
            if orders.is_empty() {
                r#"<div class="card muted">Chưa có đơn hàng nào.</div>"#.to_string()
            } else {
                orders
                    .iter()
                    .map(|o| {
                        format!(
                            r#"<div class="card"><strong>{}</strong> • {}<div class="muted">{} • {}</div></div>"#,
                            esc(fs::str_field(o, "userName")),
                            esc(&wallet::format_coin(fs::i64_field(o, "amountVnd"))),
                            esc(fs::str_field(o, "serviceDetail")),
                            esc(fs::str_field(o, "paymentMode"))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("")
            }
        }
        "verify" => {
            let reqs = fs::list_docs("verification_requests", 20).unwrap_or_default();
            let mut rlist = String::new();
            for r in &reqs {
                let tid = fs::str_field(r, "targetId");
                rlist.push_str(&format!(
                    r#"<div class="card"><div><strong>{}</strong> ({})</div><div class="muted">{}</div>
                    <form method="POST" action="/action/admin-verify" style="margin-top:8px"><input type="hidden" name="targetUid" value="{}" /><button class="btn btn-sm">✓ Duyệt Tích Xanh</button></form></div>"#,
                    esc(tid),
                    esc(fs::str_field(r, "status")),
                    esc(fs::str_field(r, "note")),
                    esc(tid)
                ));
            }
            format!(
                r#"<div class="card"><div class="card-title">🎟️ Tạo mã Voucher mới</div>
                <form method="POST" action="/action/admin-voucher">
                  <input class="input" name="code" placeholder="Mã Voucher (VD: CHATONLINE2026)" required />
                  <input class="input" type="number" name="value" value="50000" placeholder="Giá trị Coin" required />
                  <input class="input" type="number" name="maxUses" value="50" placeholder="Số lượt tối đa" required />
                  <input class="input" name="desc" placeholder="Mô tả Voucher" />
                  <button class="btn btn-indigo" type="submit">Tạo Voucher</button>
                </form></div>{}"#,
                if rlist.is_empty() { r#"<div class="card muted">Không có yêu cầu tích xanh mới.</div>"#.to_string() } else { rlist }
            )
        }
        "system" => {
            let sys = social::get_system_config();
            let maint = fs::bool_field(&sys, "maintenanceEnabled");
            format!(
                r#"<div class="card"><div class="card-title">⚙️ Cấu hình hệ thống Cloud</div>
                <form method="POST" action="/action/admin-system">
                  <label class="muted">Thông báo toàn server (Banner)</label>
                  <input class="input" name="announcement" value="{}" placeholder="Để trống nếu không hiển thị" />
                  <label class="muted">Chế độ bảo trì</label>
                  <select name="maintenance">
                    <option value="0" {}>Hoạt động bình thường</option>
                    <option value="1" {}>Bật bảo trì (khóa user thường)</option>
                  </select>
                  <label class="muted">Nội dung bảo trì</label>
                  <input class="input" name="maintenanceMsg" value="{}" />
                  <button class="btn btn-amber" type="submit">💾 Lưu cấu hình hệ thống</button>
                </form></div>"#,
                esc(fs::str_field(&sys, "announcement")),
                if !maint { "selected" } else { "" },
                if maint { "selected" } else { "" },
                esc(fs::str_field(&sys, "maintenanceMessage"))
            )
        }
        _ => {
            let ucnt = fs::list_docs("users", 50).map(|v| v.len()).unwrap_or(0);
            let pcnt = fs::list_docs("social_posts", 50).map(|v| v.len()).unwrap_or(0);
            let ocnt = fs::list_docs("wallet_orders", 50).map(|v| v.len()).unwrap_or(0);
            format!(
                r#"<div class="grid3">
                  <div class="card" style="text-align:center"><div style="font-size:24px;font-weight:900;color:#1877F2">{}</div><div class="muted">Thành viên</div></div>
                  <div class="card" style="text-align:center"><div style="font-size:24px;font-weight:900;color:#10B981">{}</div><div class="muted">Bài viết</div></div>
                  <div class="card" style="text-align:center"><div style="font-size:24px;font-weight:900;color:#F59E0B">{}</div><div class="muted">Đơn hàng</div></div>
                </div>"#,
                ucnt, pcnt, ocnt
            )
        }
    };

    layout(user, "admin", None, &format!("{}{}", tabs, body))
}

pub fn render_voucher(user: &UserSession) -> String {
    let html = r#"
        <div class="card">
          <div class="card-title">🎟️ Nhập mã Voucher nhận Coin</div>
          <form method="POST" action="/action/redeem-voucher">
            <input class="input" name="code" placeholder="Nhập mã Voucher (VD: CHATONLINE2026)" required />
            <button class="btn btn-indigo" type="submit">🎁 Áp dụng Voucher</button>
          </form>
        </div>
    "#;
    layout(user, "voucher", None, html)
}

pub fn render_orders(user: &UserSession, tab: &str) -> String {
    let w = wallet::get_wallet(&user.id);
    let bal = fs::i64_field(&w, "balanceVnd");
    let debt = fs::i64_field(&w, "debtVnd");

    let tab_body = match tab {
        "transfer" => r#"
            <div class="card">
              <div class="card-title">💸 Chuyển Coin cho thành viên khác</div>
              <form method="POST" action="/action/transfer">
                <label class="muted">Tên đăng nhập người nhận (@username)</label>
                <input class="input" name="toUsername" placeholder="vd: nam2006" required />
                <label class="muted">Số Coin chuyển</label>
                <input class="input" type="number" name="amount" placeholder="10000" min="1" required />
                <label class="muted">Lời nhắn</label>
                <input class="input" name="note" placeholder="Chuyển Coin nội bộ" />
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
                let color = if amt >= 0 { "#10B981" } else { "#EF4444" };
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
            if rows.is_empty() { r#"<div class="card muted" style="text-align:center">Chưa có lịch sử giao dịch.</div>"#.to_string() } else { rows }
        }
        "installment" => format!(
            r#"<div class="card">
              <div class="card-title">💳 Quản lý Trả góp</div>
              <div style="font-size:18px;font-weight:800;color:#EF4444;margin-bottom:8px">Dư nợ hiện tại: {}</div>
              <form method="POST" action="/action/repay-debt">
                <input class="input" type="number" name="amount" placeholder="Số Coin trả nợ" min="1" required />
                <button class="btn btn-amber" type="submit">Thanh toán dư nợ</button>
              </form>
            </div>"#,
            esc(&wallet::format_coin(debt))
        ),
        _ => r#"
            <div class="card">
              <div class="card-title">🛒 Đặt dịch vụ</div>
              <form method="POST" action="/action/create-order">
                <select name="serviceDetail">
                  <option value="Gói VIP Tích Xanh (50.000 Coin)">Gói VIP Tích Xanh — 50.000 Coin</option>
                  <option value="Gói Buff 1.000 Follower (30.000 Coin)">Gói Buff 1.000 Follower — 30.000 Coin</option>
                  <option value="Gói Quảng cáo Trang (100.000 Coin)">Gói Quảng cáo Trang — 100.000 Coin</option>
                </select>
                <input class="input" type="number" name="amount" value="50000" min="1000" required />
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
        <div class="card" style="background:linear-gradient(135deg,#1877F2,#4F46E5);color:#fff">
          <div style="font-size:12px;opacity:.9">Số dư Ví Coin hiện tại</div>
          <div style="font-size:28px;font-weight:900;margin:4px 0">{bal}</div>
          <div style="font-size:12px;opacity:.9">Dư nợ trả góp: {debt}</div>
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

pub fn render_groups(user: &UserSession, group_id: Option<&str>) -> String {
    if let Some(gid) = group_id {
        if let Ok(Some(group)) = fs::get_doc(&format!("community_groups/{}", gid)) {
            let gname = fs::str_field(&group, "name");
            let members = fs::str_vec_field(&group, "memberIds");
            let joined = members.contains(&user.id);
            let posts = social::sort_desc_ts(
                fs::query_eq("community_group_posts", "groupId", &serde_json::json!(gid)).unwrap_or_default(),
            );
            let post_cards = posts
                .iter()
                .map(|p| format!(r#"<div class="card"><strong>{}</strong><div style="margin-top:6px;white-space:pre-wrap">{}</div></div>"#, esc(fs::str_field(p, "authorName")), esc(fs::str_field(p, "content"))))
                .collect::<Vec<_>>()
                .join("");
            let join_btn = if joined {
                r#"<span class="pill" style="color:#10B981">✅ Đã tham gia</span>"#.to_string()
            } else {
                format!(r#"<form method="POST" action="/action/join-group"><input type="hidden" name="groupId" value="{}" /><button class="btn btn-sm">➕ Tham gia nhóm</button></form>"#, esc(gid))
            };
            let html = format!(
                r#"
                <div class="card" style="background:linear-gradient(135deg,#1877F2,#1E40AF);color:#fff">
                  <a href="/groups" style="color:#DBEAFE;font-size:12px">← Quay lại Hội nhóm</a>
                  <div style="font-size:30px;margin-top:6px">{emoji}</div>
                  <div style="font-size:20px;font-weight:900">{gname}</div>
                  <div style="font-size:12px;opacity:.9;margin:4px 0 10px">{desc} • {mc} thành viên</div>
                  {join_btn}
                </div>
                <div class="card">
                  <form method="POST" action="/action/group-post">
                    <input type="hidden" name="groupId" value="{gid}" />
                    <input type="hidden" name="groupName" value="{gname}" />
                    <textarea class="input" name="content" rows="2" placeholder="Viết bài vào nhóm..."></textarea>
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
                post_cards = if post_cards.is_empty() { r#"<div class="card muted" style="text-align:center">Chưa có bài viết trong nhóm.</div>"#.to_string() } else { post_cards }
            );
            return layout(user, "groups", None, &html);
        }
    }

    let groups = social::sort_desc_ts(fs::list_docs("community_groups", 30).unwrap_or_default());
    let cards = groups
        .iter()
        .map(|g| {
            format!(
                r#"<a class="menu-item" href="/groups?id={}">
                  <span style="font-size:26px">{}</span>
                  <div style="flex:1"><div>{}</div><div class="muted">{} • {} thành viên</div></div>
                  <span>›</span>
                </a>"#,
                esc(fs::str_field(g, "_id")),
                esc(fs::str_field(g, "coverEmoji")),
                esc(fs::str_field(g, "name")),
                esc(fs::str_field(g, "description")),
                fs::str_vec_field(g, "memberIds").len()
            )
        })
        .collect::<Vec<_>>()
        .join("");

    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">👥 Tạo Hội nhóm Cộng đồng</div>
          <form method="POST" action="/action/create-group">
            <input class="input" name="name" placeholder="Tên hội nhóm..." required />
            <input class="input" name="description" placeholder="Mô tả nhóm..." />
            <input class="input" name="emoji" value="👥" />
            <button class="btn" type="submit">Tạo Hội nhóm</button>
          </form>
        </div>
        {}"#,
        if cards.is_empty() { r#"<div class="card muted" style="text-align:center">Chưa có hội nhóm nào.</div>"#.to_string() } else { cards }
    );
    layout(user, "groups", None, &html)
}

pub fn render_games_hub(user: &UserSession) -> String {
    let html = r#"
        <div class="card">
          <div class="card-title">🎮 Kho Trò Chơi</div>
          <a class="menu-item" href="/games/doden">
            <span style="font-size:28px">🎲</span>
            <div style="flex:1">
              <div>Đỏ Đen (Tài Xỉu Multiplayer 20s)</div>
              <div class="muted">Kết nối toàn server • Thông báo thắng ≥ 50tr Coin • Chat live</div>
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
    let bet_rows = bets
        .iter()
        .take(10)
        .map(|b| {
            let st = if !b.settled {
                "⏳ Đang chờ mở bát".to_string()
            } else if b.won {
                format!("✅ THẮNG +{}", wallet::format_coin(b.payout))
            } else {
                format!("❌ THUA ({}-{}-{})", b.dice[0], b.dice[1], b.dice[2])
            };
            format!(
                r#"<div class="msg"><strong>Phiên #{}</strong> • Cửa <strong>{}</strong> • {} • {}</div>"#,
                b.round_id,
                esc(&b.side),
                esc(&wallet::format_coin(b.amount)),
                esc(&st)
            )
        })
        .collect::<Vec<_>>()
        .join("");

    let mut chat_msgs = social::sort_desc_ts(fs::list_docs("doden_chat", 15).unwrap_or_default());
    chat_msgs.reverse();
    let chat_html = chat_msgs
        .iter()
        .map(|m| format!(r#"<div class="msg"><strong>{}:</strong> {}</div>"#, esc(fs::str_field(m, "senderName")), esc(fs::str_field(m, "content"))))
        .collect::<Vec<_>>()
        .join("");

    let html = format!(
        r#"
        {ann_html}
        <div class="card" style="text-align:center">
          <div class="row" style="justify-content:space-between">
            <a href="/games" class="muted">← Kho game</a>
            <span class="pill">⏱️ Còn {rem}s • Phiên #{rid}</span>
          </div>
          <div style="margin-top:8px" class="muted">Kết quả phiên #{prev_id}: <strong>{prev_res} ({prev_sum} điểm)</strong></div>
          <div class="dice-row">
            <div class="dice">{d1}</div>
            <div class="dice">{d2}</div>
            <div class="dice">{d3}</div>
          </div>
          <form method="POST" action="/action/doden-bet">
            <input class="input" type="number" name="amount" value="10000" min="1" />
            <div class="grid2" style="margin-bottom:8px">
              <button class="btn btn-red" type="submit" name="side" value="TAI">🔴 Cược TÀI</button>
              <button class="btn" type="submit" name="side" value="XIU" style="background:#334155">⚫ Cược XỈU</button>
            </div>
            <div class="grid2">
              <button class="btn btn-amber btn-sm" style="width:100%" type="submit" name="allin" value="TAI">🔥 ALL-IN TÀI</button>
              <button class="btn btn-amber btn-sm" style="width:100%" type="submit" name="allin" value="XIU">🔥 ALL-IN XỈU</button>
            </div>
          </form>
        </div>
        <div class="card"><div class="card-title">📜 Lịch sử đặt cược</div>{bet_rows}</div>
        <div class="card">
          <div class="card-title">💬 Chat trực tiếp Đỏ Đen</div>
          <div class="chat-box" style="max-height:170px">{chat_html}</div>
          <form method="POST" action="/action/doden-chat" class="row">
            <input class="input" name="content" placeholder="Chat với mọi người..." style="margin:0;flex:1" required />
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
        bet_rows = if bet_rows.is_empty() { r#"<div class="muted">Chưa có lượt cược nào.</div>"#.to_string() } else { bet_rows },
        chat_html = if chat_html.is_empty() { r#"<div class="muted">Chưa có tin nhắn.</div>"#.to_string() } else { chat_html }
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
                    my_cards = p["cards"].as_array().map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect()).unwrap_or_default();
                }
                let badge = if rank > 0 { format!("🏆 Hạng #{}", rank) } else if is_turn { "⚡ Đang đánh".to_string() } else { format!("🃏 {} lá", cnt) };
                players_html.push_str(&format!(r#"<div class="msg"><strong>{}</strong> — {}</div>"#, esc(pname), esc(&badge)));
            }

            let table_cards: Vec<i32> = room["tableCards"].as_array().map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect()).unwrap_or_default();
            let table_html = if table_cards.is_empty() {
                r#"<div class="muted">Bàn trống — đánh bộ bài bất kỳ!</div>"#.to_string()
            } else {
                table_cards.iter().map(|&c| format!(r#"<span class="card-chip {}">{}</span>"#, if c % 4 >= 2 { "red" } else { "" }, esc(&games::card_label(c)))).collect::<Vec<_>>().join(" ")
            };

            let hand_html = my_cards.iter().map(|&c| format!(r#"<label class="card-chip {}"><input type="checkbox" name="card" value="{}" />{}</label>"#, if c % 4 >= 2 { "red" } else { "" }, c, esc(&games::card_label(c)))).collect::<Vec<_>>().join("");

            let action_area = if status == "WAITING" || status == "FINISHED" {
                format!(r#"<form method="POST" action="/action/tienlen-start"><input type="hidden" name="roomId" value="{}" /><button class="btn btn-green" type="submit">▶️ Bắt đầu ván mới</button></form>"#, esc(rid))
            } else if my_turn {
                format!(r#"<form method="POST" action="/action/tienlen-play"><input type="hidden" name="roomId" value="{}" /><div class="row-wrap" style="margin-bottom:10px">{}</div><div class="grid2"><button class="btn btn-green" type="submit" name="act" value="play">🃏 Đánh bài</button><button class="btn btn-red" type="submit" name="act" value="pass">⏭️ Bỏ lượt</button></div></form>"#, esc(rid), hand_html)
            } else {
                format!(r#"<div class="row-wrap" style="margin-bottom:8px">{}</div><div class="muted">Đang chờ người chơi khác...</div>"#, hand_html)
            };

            let mut rchat = social::sort_desc_ts(fs::list_docs(&format!("tienlen_rooms/{}/chat", rid), 15).unwrap_or_default());
            rchat.reverse();
            let rchat_html = rchat.iter().map(|m| format!(r#"<div class="msg"><strong>{}:</strong> {}</div>"#, esc(fs::str_field(m, "senderName")), esc(fs::str_field(m, "content")))).collect::<Vec<_>>().join("");

            let html = format!(
                r#"
                <div class="card">
                  <div class="row" style="justify-content:space-between;margin-bottom:8px">
                    <a href="/games/tienlen" class="muted">← Danh sách phòng</a>
                    <span class="pill">🪙 {bet} • {status}</span>
                  </div>
                  <div style="font-weight:800;font-size:17px;margin-bottom:6px">🃏 {rname} (#{code})</div>
                  <div class="muted" style="margin-bottom:8px">Phân hạng: Nhất 70% • Nhì 30% • Ba hoàn 50% • Bét mất 100%</div>
                  <div style="display:flex;flex-direction:column;gap:6px;margin-bottom:10px">{players_html}</div>
                  <div class="card" style="text-align:center"><div class="muted" style="margin-bottom:6px">{tlabel}</div><div class="row-wrap" style="justify-content:center">{table_html}</div></div>
                  {action_area}
                </div>
                <div class="card">
                  <div class="card-title">💬 Chat phòng #{code}</div>
                  <div class="chat-box" style="max-height:150px">{rchat_html}</div>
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
                rchat_html = if rchat_html.is_empty() { r#"<div class="muted">Chưa có tin nhắn.</div>"#.to_string() } else { rchat_html },
                rid = esc(rid)
            );
            return layout(user, "games", if my_turn { None } else { Some(5) }, &html);
        }
    }

    let rooms = social::sort_desc_ts(fs::list_docs("tienlen_rooms", 20).unwrap_or_default());
    let room_list = rooms
        .iter()
        .map(|r| {
            format!(
                r#"<div class="card">
                  <div class="row" style="justify-content:space-between">
                    <div><strong>🃏 {}</strong> <span class="muted">(#{})</span></div>
                    <span class="pill">{}/{} • {}</span>
                  </div>
                  <form method="POST" action="/action/tienlen-join" style="margin-top:8px"><input type="hidden" name="roomId" value="{}" /><button class="btn btn-sm">Vào phòng</button></form>
                </div>"#,
                esc(fs::str_field(r, "roomName")),
                esc(fs::str_field(r, "roomCode")),
                r["players"].as_array().map(|a| a.len()).unwrap_or(0),
                fs::i64_field(r, "maxPlayers"),
                esc(&wallet::format_coin(fs::i64_field(r, "betAmountVnd"))),
                esc(fs::str_field(r, "_id"))
            )
        })
        .collect::<Vec<_>>()
        .join("");

    let html = format!(
        r#"
        <div class="card">
          <div class="card-title">🃏 Tạo Phòng Tiến Lên Miền Nam</div>
          <form method="POST" action="/action/tienlen-create">
            <input class="input" name="roomName" placeholder="Tên phòng..." />
            <div class="grid2">
              <div><label class="muted">Số người chơi</label><select name="maxPlayers"><option value="4">4 người</option><option value="3">3 người</option><option value="2">2 người</option></select></div>
              <div><label class="muted">Số Bot AI</label><select name="botCount"><option value="3">3 Bot</option><option value="2">2 Bot</option><option value="1">1 Bot</option><option value="0">0 Bot</option></select></div>
            </div>
            <label class="muted">Tiền cược (Coin)</label>
            <input class="input" type="number" name="betAmount" value="10000" min="1000" required />
            <button class="btn btn-green" type="submit">➕ Tạo &amp; Vào phòng</button>
          </form>
        </div>
        {}"#,
        if room_list.is_empty() { r#"<div class="card muted" style="text-align:center">Chưa có phòng nào.</div>"#.to_string() } else { room_list }
    );
    layout(user, "games", None, &html)
}

pub fn render_pages(user: &UserSession) -> String {
    let pages = social::sort_desc_ts(fs::list_docs("fanpages", 20).unwrap_or_default());
    let ads = social::sort_desc_ts(fs::list_docs("fanpage_ads", 15).unwrap_or_default());
    let plist = pages.iter().map(|p| format!(r#"<div class="card"><strong>🚩 {}</strong> <span class="muted">• {}</span><div class="muted" style="margin-top:4px">{}</div></div>"#, esc(fs::str_field(p, "name")), esc(fs::str_field(p, "category")), esc(fs::str_field(p, "bio")))).collect::<Vec<_>>().join("");
    let adlist = ads.iter().map(|a| format!(r#"<div class="card" style="border-color:#F59E0B"><strong>📣 {}</strong> <span class="pill">{}</span><div class="muted" style="margin-top:4px">{}</div></div>"#, esc(fs::str_field(a, "headline")), esc(&wallet::format_coin(fs::i64_field(a, "budgetVnd"))), esc(fs::str_field(a, "bodyText")))).collect::<Vec<_>>().join("");
    let html = format!(
        r#"
        <div class="card"><div class="card-title">🚩 Tạo Trang (Fanpage)</div>
          <form method="POST" action="/action/create-page">
            <input class="input" name="name" placeholder="Tên Trang..." required />
            <input class="input" name="category" placeholder="Danh mục" />
            <input class="input" name="bio" placeholder="Mô tả..." />
            <button class="btn" type="submit">Tạo Trang</button>
          </form>
        </div>
        <div class="card"><div class="card-title">📣 Tạo Quảng cáo</div>
          <form method="POST" action="/action/create-ad">
            <input class="input" name="pageName" placeholder="Tên Trang" required />
            <input class="input" name="headline" placeholder="Tiêu đề QC" required />
            <input class="input" name="bodyText" placeholder="Nội dung QC" required />
            <input class="input" type="number" name="budget" value="20000" min="10000" required />
            <button class="btn btn-amber" type="submit">Chạy Quảng cáo</button>
          </form>
        </div>
        {plist}{adlist}"#
    );
    layout(user, "pages", None, &html)
}

pub fn render_donate(user: &UserSession) -> String {
    let qr = "https://img.vietqr.io/image/VCB-1028379177-compact2.png?addInfo=UNG%20HO%20CHAT%20ONLINE&accountName=HO%20NGOC%20NAM";
    let html = format!(
        r#"
        <div class="card" style="text-align:center">
          <div style="font-size:20px;font-weight:900;margin-bottom:6px">❤️ Ủng hộ phát triển ứng dụng</div>
          <div class="muted" style="margin-bottom:12px">Quét mã VietQR hoặc bấm nút bên dưới để mở trực tiếp Vietcombank</div>
          <img src="{qr}" style="width:100%;max-width:290px;border-radius:14px;border:1px solid #E2E8F0;padding:6px;background:#fff;margin-bottom:12px" />
          <div style="font-weight:800;margin-bottom:10px">Vietcombank • STK: 1028379177 • HO NGOC NAM</div>
          <a class="btn btn-green" href="vcb://open">
            <img src="/assets/ic_vcb.png" style="width:22px;height:22px;border-radius:6px" /> Chuyển khoản qua App Vietcombank
          </a>
        </div>
        "#
    );
    layout(user, "donate", None, &html)
}

pub fn render_extra(user: &UserSession, section: &str) -> String {
    let html = match section {
        "reels" => {
            let reels = social::sort_desc_ts(fs::list_docs("reels_videos", 15).unwrap_or_default());
            let list = reels.iter().map(|r| format!(r#"<div class="card"><strong>🎬 {}</strong><div style="margin:6px 0">{}</div><a href="{}" style="color:#1877F2;font-size:13px">{}</a></div>"#, esc(fs::str_field(r, "authorName")), esc(fs::str_field(r, "caption")), esc(fs::str_field(r, "videoUrl")), esc(fs::str_field(r, "videoUrl")))).collect::<Vec<_>>().join("");
            format!(r#"<div class="card"><div class="card-title">🎬 Đăng Reels mới</div><form method="POST" action="/action/create-reel"><input class="input" name="caption" placeholder="Mô tả..." required /><input class="input" name="videoUrl" placeholder="Link video..." required /><button class="btn" type="submit">Đăng Reels</button></form></div>{}"#, if list.is_empty() { r#"<div class="card muted">Chưa có Reels nào.</div>"#.to_string() } else { list })
        }
        "saved" => {
            let udoc = fs::get_doc(&format!("users/{}", user.id)).ok().flatten();
            let ids = udoc.as_ref().map(|d| fs::str_vec_field(d, "bookmarkedPostIds")).unwrap_or_default();
            if ids.is_empty() {
                r#"<div class="card muted" style="text-align:center">Bạn chưa lưu bài viết nào.</div>"#.to_string()
            } else {
                ids.iter().filter_map(|pid| fs::get_doc(&format!("social_posts/{}", pid)).ok().flatten()).map(|p| format!(r#"<div class="card"><strong>{}</strong><div style="margin-top:6px">{}</div></div>"#, esc(fs::str_field(&p, "authorName")), esc(fs::str_field(&p, "content")))).collect::<Vec<_>>().join("")
            }
        }
        "security" => format!(
            r#"<div class="card"><div class="card-title">🔐 Trung tâm Bảo mật (2FA TOTP)</div>
            <div class="muted" style="margin-bottom:10px">Tài khoản: <strong>{}</strong> ({})</div>
            <form method="POST" action="/action/verify-totp">
              <input class="input" name="secret" placeholder="Secret Base32 (vd: JBSWY3DPEHPK3PXP)" required />
              <input class="input" name="code" placeholder="Mã 6 chữ số Authenticator" required />
              <button class="btn btn-green" type="submit">Xác thực 2FA</button>
            </form></div>"#,
            esc(&user.username),
            esc(&user.email)
        ),
        _ => String::new(),
    };
    layout(user, section, None, &html)
}
