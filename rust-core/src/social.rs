use serde_json::{json, Value};
use std::collections::HashSet;

/// Canonical private chat ID for any two users (deterministic across Android, iOS, Windows)
pub fn make_private_chat_id(uid_a: &str, uid_b: &str) -> String {
    let a = uid_a.trim();
    let b = uid_b.trim();
    if a <= b {
        format!("{}_{}", a, b)
    } else {
        format!("{}_{}", b, a)
    }
}

/// Filter, search, and sort posts JSON array (modes: "all", "newest", "popular", "saved")
pub fn filter_sort_posts_json(
    posts_json: &str,
    query: &str,
    filter_mode: &str,
    saved_ids_json: &str,
) -> String {
    let mut posts: Vec<Value> = serde_json::from_str(posts_json).unwrap_or_default();
    let saved_ids: HashSet<String> = serde_json::from_str::<Vec<String>>(saved_ids_json)
        .unwrap_or_default()
        .into_iter()
        .collect();
    let q = query.trim().to_lowercase();
    let mode = filter_mode.trim().to_lowercase();

    posts.retain(|p| {
        let id = p.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if (mode == "saved" || mode == "đã lưu") && !saved_ids.contains(id) {
            return false;
        }
        if !q.is_empty() {
            let content = p
                .get("content")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            let author = p
                .get("authorName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if !content.contains(&q) && !author.contains(&q) {
                return false;
            }
        }
        true
    });

    if mode == "popular" || mode == "phổ biến" {
        posts.sort_by(|a, b| {
            let la = a
                .get("likedBy")
                .or_else(|| a.get("likes"))
                .and_then(|v| v.as_array())
                .map(|x| x.len())
                .unwrap_or(0);
            let lb = b
                .get("likedBy")
                .or_else(|| b.get("likes"))
                .and_then(|v| v.as_array())
                .map(|x| x.len())
                .unwrap_or(0);
            lb.cmp(&la)
        });
    } else {
        posts.sort_by(|a, b| {
            let ta = a.get("createdAt").and_then(|v| v.as_i64()).unwrap_or(0);
            let tb = b.get("createdAt").and_then(|v| v.as_i64()).unwrap_or(0);
            tb.cmp(&ta)
        });
    }

    Value::Array(posts).to_string()
}

/// Count unread notifications/messages after `last_read_ms`
pub fn count_unread_items(items_json: &str, last_read_ms: i64, self_user_id: &str) -> i32 {
    let items: Vec<Value> = serde_json::from_str(items_json).unwrap_or_default();
    let mut count = 0i32;
    for item in items {
        if item.get("isRead").and_then(|v| v.as_bool()) == Some(true) {
            continue;
        }
        let sender = item.get("senderId").and_then(|v| v.as_str()).unwrap_or("");
        if !self_user_id.is_empty() && sender == self_user_id {
            continue;
        }
        let ts = item.get("createdAt").and_then(|v| v.as_i64()).unwrap_or(0);
        if ts == 0 || ts > last_read_ms {
            count += 1;
        }
    }
    count
}

/// Centralized Access & Admin Policy Guard (maintenanceMode, isBanned, ADMIN/COLLABORATOR/USER/GUEST)
pub fn check_access_policy(
    role: &str,
    is_banned: bool,
    maintenance_mode: bool,
    maintenance_msg: &str,
) -> String {
    let r = role.trim().to_uppercase();
    let is_admin = r == "ADMIN";
    let is_collab = r == "COLLABORATOR";
    let is_guest = r == "GUEST";

    if is_banned {
        return json!({
            "allowed": false,
            "isAdmin": is_admin,
            "isCollaborator": is_collab,
            "isGuest": is_guest,
            "canAccessControlPanel": false,
            "reason": "Tài khoản của bạn đã bị Quản trị viên khóa. Vui lòng liên hệ Admin để được hỗ trợ!"
        })
        .to_string();
    }

    if maintenance_mode && !is_admin {
        let msg = if maintenance_msg.trim().is_empty() {
            "Hệ thống đang bảo trì nâng cấp máy chủ. Vui lòng quay lại sau!"
        } else {
            maintenance_msg.trim()
        };
        return json!({
            "allowed": false,
            "isAdmin": is_admin,
            "isCollaborator": is_collab,
            "isGuest": is_guest,
            "canAccessControlPanel": false,
            "reason": msg
        })
        .to_string();
    }

    json!({
        "allowed": true,
        "isAdmin": is_admin,
        "isCollaborator": is_collab,
        "isGuest": is_guest,
        "canAccessControlPanel": is_admin || is_collab,
        "reason": ""
    })
    .to_string()
}
