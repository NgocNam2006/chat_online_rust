use crate::auth::sha256_hex;
use crate::firestore as fs;
use crate::state::{state, UserSession};
use crate::wallet;
use serde_json::{json, Value};

pub fn create_post(user: &UserSession, content: &str, image_url: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Tài khoản Khách không thể đăng bài!".to_string());
    }
    let txt = content.trim();
    if txt.is_empty() && image_url.trim().is_empty() {
        return Err("Vui lòng nhập nội dung bài viết!".to_string());
    }
    fs::add_doc(
        "social_posts",
        None,
        json!({
            "authorId": user.id,
            "authorName": user.display_name,
            "authorAvatar": user.avatar_url,
            "content": txt,
            "imageUrl": image_url.trim(),
            "likedBy": [],
            "boostedLikes": 0,
            "commentCount": 0,
            "shareCount": 0,
            "timestamp": fs::now_ms()
        }),
    )?;
    Ok(())
}

pub fn comment_post(user: &UserSession, post_id: &str, content: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để bình luận!".to_string());
    }
    let txt = content.trim();
    if txt.is_empty() {
        return Err("Nội dung bình luận không được trống!".to_string());
    }
    fs::add_doc(
        &format!("social_posts/{}/comments", post_id),
        None,
        json!({
            "authorId": user.id,
            "authorName": user.display_name,
            "authorAvatar": user.avatar_url,
            "content": txt,
            "timestamp": fs::now_ms()
        }),
    )?;
    if let Ok(Some(p)) = fs::get_doc(&format!("social_posts/{}", post_id)) {
        let cur = fs::i64_field(&p, "commentCount");
        let _ = fs::patch_doc(&format!("social_posts/{}", post_id), json!({ "commentCount": cur + 1 }));
    }
    Ok(())
}

pub fn toggle_like_post(user: &UserSession, post_id: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để thích bài viết!".to_string());
    }
    let Some(doc) = fs::get_doc(&format!("social_posts/{}", post_id))? else {
        return Err("Bài viết không tồn tại!".to_string());
    };
    let mut likes = fs::str_vec_field(&doc, "likedBy");
    if let Some(pos) = likes.iter().position(|x| x == &user.id) {
        likes.remove(pos);
    } else {
        likes.push(user.id.clone());
    }
    fs::patch_doc(&format!("social_posts/{}", post_id), json!({ "likedBy": likes }))?;
    Ok(())
}

pub fn toggle_bookmark_post(user: &UserSession, post_id: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để lưu bài viết!".to_string());
    }
    let Some(doc) = fs::get_doc(&format!("users/{}", user.id))? else {
        return Err("Không tìm thấy hồ sơ người dùng!".to_string());
    };
    let mut saved = fs::str_vec_field(&doc, "bookmarkedPostIds");
    if let Some(pos) = saved.iter().position(|x| x == post_id) {
        saved.remove(pos);
    } else {
        saved.push(post_id.to_string());
    }
    fs::patch_doc(&format!("users/{}", user.id), json!({ "bookmarkedPostIds": saved }))?;
    Ok(())
}

pub fn create_story(user: &UserSession, text: &str, bg_hex: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để đăng Story!".to_string());
    }
    if text.trim().is_empty() {
        return Err("Vui lòng nhập nội dung Story!".to_string());
    }
    let now = fs::now_ms();
    fs::add_doc(
        "stories",
        None,
        json!({
            "authorId": user.id,
            "authorName": user.display_name,
            "authorAvatar": user.avatar_url,
            "textContent": text.trim(),
            "imageUrl": "",
            "bgColorHex": if bg_hex.is_empty() { "#1877F2" } else { bg_hex },
            "viewerIds": [user.id],
            "createdAt": now,
            "expiresAt": now + 24 * 3600 * 1000
        }),
    )?;
    Ok(())
}

pub fn create_reel(user: &UserSession, caption: &str, video_url: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để đăng Reel!".to_string());
    }
    let now = fs::now_ms();
    fs::add_doc(
        "reels_videos",
        None,
        json!({
            "authorId": user.id,
            "authorName": user.display_name,
            "authorAvatar": user.avatar_url,
            "caption": caption.trim(),
            "videoUrl": video_url.trim(),
            "likedBy": [],
            "viewCount": 1,
            "createdAt": now,
            "timestamp": now
        }),
    )?;
    Ok(())
}

// =========================================================================
// CHAT (Chat Chung • Chat Riêng 1-1 • Chat Nhóm — matching GlobalChatScreen.kt)
// =========================================================================

pub fn send_global_chat(user: &UserSession, content: &str) -> Result<(), String> {
    let txt = content.trim();
    if txt.is_empty() {
        return Err("Tin nhắn không được trống!".to_string());
    }
    fs::add_doc(
        "global_chat",
        None,
        json!({
            "senderId": user.id,
            "senderName": user.display_name,
            "senderAvatar": user.avatar_url,
            "senderRole": user.role,
            "content": txt,
            "imageUrl": "",
            "reactions": {},
            "pollQuestion": "",
            "pollOptions": [],
            "timestamp": fs::now_ms(),
            "isPinned": false
        }),
    )?;
    Ok(())
}

pub fn private_room_id(uid1: &str, uid2: &str) -> String {
    if uid1 <= uid2 {
        format!("{}_{}", uid1, uid2)
    } else {
        format!("{}_{}", uid2, uid1)
    }
}

pub fn send_private_chat(user: &UserSession, partner_id: &str, content: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để nhắn tin riêng!".to_string());
    }
    let txt = content.trim();
    if txt.is_empty() {
        return Err("Tin nhắn không được trống!".to_string());
    }
    let room = private_room_id(&user.id, partner_id);
    fs::add_doc(
        &format!("private_chats/{}/messages", room),
        None,
        json!({
            "senderId": user.id,
            "senderName": user.display_name,
            "senderAvatar": user.avatar_url,
            "receiverId": partner_id,
            "content": txt,
            "timestamp": fs::now_ms()
        }),
    )?;
    Ok(())
}

pub fn create_group_chat(user: &UserSession, name: &str, emoji: &str) -> Result<String, String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để tạo Nhóm chat!".to_string());
    }
    if name.trim().is_empty() {
        return Err("Tên nhóm chat không được trống!".to_string());
    }
    let id = fs::gen_id("gc");
    let now = fs::now_ms();
    fs::set_doc(
        &format!("group_chats/{}", id),
        json!({
            "name": name.trim(),
            "avatarEmoji": if emoji.trim().is_empty() { "💬" } else { emoji.trim() },
            "creatorId": user.id,
            "memberIds": [user.id],
            "lastMessage": "Nhóm chat mới được tạo",
            "lastTimestamp": now
        }),
    )?;
    Ok(id)
}

pub fn send_group_chat_msg(user: &UserSession, gc_id: &str, content: &str) -> Result<(), String> {
    let txt = content.trim();
    if txt.is_empty() {
        return Err("Tin nhắn không được trống!".to_string());
    }
    let now = fs::now_ms();
    fs::add_doc(
        &format!("group_chats/{}/messages", gc_id),
        None,
        json!({
            "senderId": user.id,
            "senderName": user.display_name,
            "senderAvatar": user.avatar_url,
            "content": txt,
            "timestamp": now
        }),
    )?;
    let _ = fs::patch_doc(
        &format!("group_chats/{}", gc_id),
        json!({ "lastMessage": txt, "lastTimestamp": now }),
    );
    Ok(())
}

// =========================================================================
// FRIENDS, NOTIFICATIONS, PROFILE, SETTINGS (matching original APK)
// =========================================================================

pub fn send_friend_request(user: &UserSession, to_uid: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để kết bạn!".to_string());
    }
    if user.id == to_uid {
        return Err("Không thể tự kết bạn với chính mình!".to_string());
    }
    let req_id = format!("{}_{}", user.id, to_uid);
    let now = fs::now_ms();
    fs::set_doc(
        &format!("friend_requests/{}", req_id),
        json!({
            "fromUserId": user.id,
            "fromUserName": user.display_name,
            "fromUserAvatar": user.avatar_url,
            "toUserId": to_uid,
            "status": "PENDING",
            "timestamp": now
        }),
    )?;
    let _ = fs::add_doc(
        &format!("users/{}/notifications", to_uid),
        None,
        json!({
            "title": "Lời mời kết bạn mới",
            "body": format!("{} đã gửi lời mời kết bạn cho bạn.", user.display_name),
            "isRead": false,
            "timestamp": now
        }),
    );
    Ok(())
}

pub fn respond_friend_request(user: &UserSession, req_id: &str, accept: bool) -> Result<String, String> {
    let Some(req) = fs::get_doc(&format!("friend_requests/{}", req_id))? else {
        return Err("Lời mời kết bạn không tồn tại!".to_string());
    };
    let from_uid = fs::str_field(&req, "fromUserId").to_string();
    let from_name = fs::str_field(&req, "fromUserName").to_string();
    let status = if accept { "ACCEPTED" } else { "DECLINED" };
    fs::patch_doc(&format!("friend_requests/{}", req_id), json!({ "status": status }))?;
    if accept {
        if let Ok(Some(me)) = fs::get_doc(&format!("users/{}", user.id)) {
            let mut f = fs::str_vec_field(&me, "friendIds");
            if !f.contains(&from_uid) {
                f.push(from_uid.clone());
                let _ = fs::patch_doc(&format!("users/{}", user.id), json!({ "friendIds": f }));
            }
        }
        if let Ok(Some(other)) = fs::get_doc(&format!("users/{}", from_uid)) {
            let mut f = fs::str_vec_field(&other, "friendIds");
            if !f.contains(&user.id) {
                f.push(user.id.clone());
                let _ = fs::patch_doc(&format!("users/{}", from_uid), json!({ "friendIds": f }));
            }
        }
        Ok(format!("Đã chấp nhận kết bạn với {}!", from_name))
    } else {
        Ok(format!("Đã từ chối lời mời của {}.", from_name))
    }
}

pub fn update_profile(
    user: &UserSession,
    display_name: &str,
    avatar_url: &str,
    bio: &str,
    thought_note: &str,
    gender: &str,
    birthday: &str,
    city: &str,
) -> Result<(), String> {
    if user.is_guest {
        return Err("Tài khoản Khách không thể chỉnh sửa hồ sơ!".to_string());
    }
    let dname = if display_name.trim().is_empty() {
        user.display_name.as_str()
    } else {
        display_name.trim()
    };
    fs::patch_doc(
        &format!("users/{}", user.id),
        json!({
            "displayName": dname,
            "avatarUrl": avatar_url.trim(),
            "bio": bio.trim(),
            "thoughtNote": thought_note.trim(),
            "gender": gender.trim(),
            "birthday": birthday.trim(),
            "currentCity": city.trim()
        }),
    )?;
    if let Ok(mut s) = state().write() {
        if let Some(u) = s.user.as_mut() {
            u.display_name = dname.to_string();
            u.avatar_url = avatar_url.trim().to_string();
        }
    }
    Ok(())
}

pub fn change_password(user: &UserSession, old_pass: &str, new_pass: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Tài khoản Khách không thể đổi mật khẩu!".to_string());
    }
    if new_pass.len() < 6 {
        return Err("Mật khẩu mới tối thiểu 6 ký tự!".to_string());
    }
    let Some(doc) = fs::get_doc(&format!("users/{}", user.id))? else {
        return Err("Không tìm thấy tài khoản!".to_string());
    };
    let stored = fs::str_field(&doc, "passwordHash");
    if stored != sha256_hex(old_pass) && stored != old_pass {
        return Err("Mật khẩu hiện tại không chính xác!".to_string());
    }
    fs::patch_doc(
        &format!("users/{}", user.id),
        json!({ "passwordHash": sha256_hex(new_pass) }),
    )?;
    Ok(())
}

pub fn request_verification(user: &UserSession, note: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để xin cấp Tích Xanh!".to_string());
    }
    let now = fs::now_ms();
    fs::set_doc(
        &format!("verification_requests/USER_{}", user.id),
        json!({
            "userId": user.id,
            "targetId": user.id,
            "targetType": "USER",
            "status": "PENDING",
            "note": if note.trim().is_empty() { format!("Yêu cầu cấp tích xanh cho {}", user.display_name) } else { note.trim().to_string() },
            "timestamp": now,
            "createdAt": now
        }),
    )?;
    Ok(())
}

pub fn check_github_update() -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("ChatOnlineRust/3.0")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get("https://api.github.com/repos/NgocNam2006/chat_online_rust/releases/latest")
        .send()
        .map_err(|e| format!("Không thể kết nối GitHub: {}", e))?;
    let val: Value = resp.json().map_err(|e| e.to_string())?;
    let tag = fs::str_field(&val, "tag_name");
    if tag.is_empty() {
        return Err("Không đọc được phiên bản mới nhất từ GitHub.".to_string());
    }
    if tag == "v3.0-rust" {
        Ok("Bạn đang sử dụng phiên bản mới nhất (v3.0-rust)!".to_string())
    } else {
        Ok(format!("Phiên bản mới nhất trên GitHub: {} (hiện tại: v3.0-rust)", tag))
    }
}

// =========================================================================
// COMMUNITY GROUPS & FANPAGES & ADS
// =========================================================================

pub fn create_group(user: &UserSession, name: &str, desc: &str, emoji: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để tạo Hội nhóm!".to_string());
    }
    if name.trim().is_empty() {
        return Err("Tên nhóm không được trống!".to_string());
    }
    fs::add_doc(
        "community_groups",
        None,
        json!({
            "name": name.trim(),
            "description": desc.trim(),
            "coverEmoji": if emoji.trim().is_empty() { "👥" } else { emoji.trim() },
            "creatorId": user.id,
            "creatorName": user.display_name,
            "memberIds": [user.id],
            "createdAt": fs::now_ms()
        }),
    )?;
    Ok(())
}

pub fn join_group(user: &UserSession, group_id: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để tham gia nhóm!".to_string());
    }
    let Some(doc) = fs::get_doc(&format!("community_groups/{}", group_id))? else {
        return Err("Nhóm không tồn tại!".to_string());
    };
    let mut members = fs::str_vec_field(&doc, "memberIds");
    if !members.contains(&user.id) {
        members.push(user.id.clone());
        fs::patch_doc(&format!("community_groups/{}", group_id), json!({ "memberIds": members }))?;
    }
    Ok(())
}

pub fn create_group_post(user: &UserSession, group_id: &str, group_name: &str, content: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để đăng bài trong nhóm!".to_string());
    }
    if content.trim().is_empty() {
        return Err("Nội dung bài viết không được trống!".to_string());
    }
    let id = fs::gen_id("gp");
    let now = fs::now_ms();
    fs::set_doc(
        &format!("community_group_posts/{}", id),
        json!({
            "id": id,
            "groupId": group_id,
            "groupName": group_name,
            "authorId": user.id,
            "authorName": user.display_name,
            "authorAvatar": user.avatar_url,
            "content": content.trim(),
            "imageUrl": "",
            "likedBy": [],
            "commentCount": 0,
            "timestamp": now,
            "createdAt": now
        }),
    )?;
    Ok(())
}

pub fn create_fanpage(user: &UserSession, name: &str, category: &str, bio: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để tạo Trang!".to_string());
    }
    if name.trim().is_empty() {
        return Err("Tên Trang không được trống!".to_string());
    }
    fs::add_doc(
        "fanpages",
        None,
        json!({
            "name": name.trim(),
            "category": if category.trim().is_empty() { "Cộng đồng" } else { category.trim() },
            "bio": bio.trim(),
            "avatarUrl": "",
            "coverUrl": "",
            "creatorId": user.id,
            "creatorName": user.display_name,
            "followerIds": [user.id],
            "boostedFollowers": 0,
            "isVerified": false,
            "createdAt": fs::now_ms()
        }),
    )?;
    Ok(())
}

pub fn create_ad(user: &UserSession, page_id: &str, page_name: &str, headline: &str, body_text: &str, budget: i64) -> Result<(), String> {
    if user.is_guest {
        return Err("Hãy đăng nhập để tạo Quảng cáo!".to_string());
    }
    let b = budget.max(10_000);
    wallet::adjust_balance(
        &user.id,
        -b,
        "AD_SPEND",
        &format!("Chạy quảng cáo: {}", headline),
        page_name,
        &user.display_name,
    )?;
    fs::add_doc(
        "fanpage_ads",
        None,
        json!({
            "pageId": page_id,
            "pageName": page_name,
            "pageAvatar": "",
            "creatorId": user.id,
            "headline": headline.trim(),
            "bodyText": body_text.trim(),
            "ctaLabel": "Tìm hiểu thêm",
            "budgetVnd": b,
            "status": "ACTIVE",
            "impressions": 120,
            "clicks": 8,
            "createdAt": fs::now_ms()
        }),
    )?;
    Ok(())
}

// =========================================================================
// ADMIN 5-TAB CONTROL PANEL (matching AdminDashboardScreen.kt)
// =========================================================================

pub fn admin_grant_coin(admin: &UserSession, target_uid: &str, delta: i64) -> Result<String, String> {
    if admin.role != "ADMIN" {
        return Err("Chỉ Quản trị viên mới có quyền này!".to_string());
    }
    wallet::adjust_balance(
        target_uid,
        delta,
        "ADMIN_ADJUST",
        "Quản trị viên điều chỉnh số dư Coin",
        &format!("Bởi {}", admin.display_name),
        &admin.display_name,
    )?;
    Ok(format!("Đã điều chỉnh {} cho user {}!", wallet::format_coin(delta), target_uid))
}

pub fn admin_toggle_ban(admin: &UserSession, target_uid: &str, ban: bool) -> Result<(), String> {
    if admin.role != "ADMIN" {
        return Err("Chỉ Quản trị viên mới có quyền này!".to_string());
    }
    fs::patch_doc(&format!("users/{}", target_uid), json!({ "isBanned": ban }))?;
    Ok(())
}

pub fn admin_set_verified(admin: &UserSession, target_uid: &str, verified: bool) -> Result<(), String> {
    if admin.role != "ADMIN" {
        return Err("Chỉ Quản trị viên mới có quyền này!".to_string());
    }
    fs::set_doc(
        &format!("user_social_meta/{}", target_uid),
        json!({
            "isVerified": verified,
            "isProfileLocked": false,
            "isProfessionalMode": false,
            "professionalCategory": ""
        }),
    )?;
    let _ = fs::patch_doc(
        &format!("verification_requests/USER_{}", target_uid),
        json!({ "status": if verified { "APPROVED" } else { "REJECTED" } }),
    );
    Ok(())
}

pub fn admin_update_system(admin: &UserSession, announcement: &str, maintenance: bool, maintenance_msg: &str) -> Result<(), String> {
    if admin.role != "ADMIN" {
        return Err("Chỉ Quản trị viên mới có quyền này!".to_string());
    }
    fs::set_doc(
        "system/config",
        json!({
            "announcement": announcement.trim(),
            "maintenanceEnabled": maintenance,
            "maintenanceMessage": if maintenance_msg.trim().is_empty() { "Hệ thống đang bảo trì, vui lòng quay lại sau." } else { maintenance_msg.trim() },
            "guestLoginEnabled": true,
            "adminZaloPhone": ""
        }),
    )?;
    Ok(())
}

pub fn get_system_config() -> Value {
    fs::get_doc("system/config")
        .ok()
        .flatten()
        .unwrap_or_else(|| json!({ "announcement": "", "maintenanceEnabled": false, "maintenanceMessage": "" }))
}

pub fn sort_desc_ts(mut docs: Vec<Value>) -> Vec<Value> {
    docs.sort_by(|a, b| {
        let ta = fs::i64_field(a, "timestamp").max(fs::i64_field(a, "createdAt"));
        let tb = fs::i64_field(b, "timestamp").max(fs::i64_field(b, "createdAt"));
        tb.cmp(&ta)
    });
    docs
}
