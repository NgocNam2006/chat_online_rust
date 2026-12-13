use crate::firestore as fs;
use crate::state::UserSession;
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

pub fn sort_desc_ts(mut docs: Vec<Value>) -> Vec<Value> {
    docs.sort_by(|a, b| {
        let ta = fs::i64_field(a, "timestamp").max(fs::i64_field(a, "createdAt"));
        let tb = fs::i64_field(b, "timestamp").max(fs::i64_field(b, "createdAt"));
        tb.cmp(&ta)
    });
    docs
}
