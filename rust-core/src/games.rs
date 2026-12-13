use crate::auth::sha256_hex;
use crate::firestore as fs;
use crate::state::{state, DoDenBet, UserSession};
use crate::tienlen;
use crate::wallet;
use rand::seq::SliceRandom;
use serde_json::{json, Value};

pub const DODEN_ROUND_SEC: i64 = 20;
pub const BIG_ANNOUNCEMENT_THRESHOLD: i64 = 50_000_000;

pub fn current_doden_round() -> (i64, i64) {
    let now_s = fs::now_ms() / 1000;
    let round_id = now_s / DODEN_ROUND_SEC;
    let remaining = DODEN_ROUND_SEC - (now_s % DODEN_ROUND_SEC);
    (round_id, remaining)
}

pub fn dice_for_round(round_id: i64) -> [u8; 3] {
    let h = sha256_hex(&format!("chat_online_rust_doden_v2:{}", round_id));
    let b = h.as_bytes();
    let d1 = (b[0] % 6) + 1;
    let d2 = (b[1] % 6) + 1;
    let d3 = (b[2] % 6) + 1;
    [d1, d2, d3]
}

pub fn settle_pending_doden_bets(user: &UserSession) {
    let (cur_round, _) = current_doden_round();
    let mut to_settle: Vec<(usize, DoDenBet)> = Vec::new();
    if let Ok(s) = state().read() {
        for (i, b) in s.doden_bets.iter().enumerate() {
            if !b.settled && b.round_id < cur_round {
                to_settle.push((i, b.clone()));
            }
        }
    }
    for (idx, mut bet) in to_settle {
        let dice = dice_for_round(bet.round_id);
        let sum = dice[0] + dice[1] + dice[2];
        let is_tai = sum >= 11;
        let won = (bet.side == "TAI" && is_tai) || (bet.side == "XIU" && !is_tai);
        let payout = if won { bet.amount * 2 } else { 0 };
        bet.settled = true;
        bet.won = won;
        bet.payout = payout;
        bet.dice = dice;

        if won && !user.is_guest {
            let _ = wallet::adjust_balance(
                &user.id,
                payout,
                "GAME_WIN",
                &format!("Thắng Đỏ Đen phiên #{}", bet.round_id),
                &format!("Cược {} {} — Xí ngầu {}-{}-{} ({})", bet.side, wallet::format_coin(bet.amount), dice[0], dice[1], dice[2], sum),
                &user.display_name,
            );
            if payout >= BIG_ANNOUNCEMENT_THRESHOLD {
                let _ = fs::add_doc(
                    "doden_announcements",
                    None,
                    json!({
                        "type": "WIN",
                        "userId": user.id,
                        "userName": user.display_name,
                        "side": bet.side,
                        "amountVnd": payout,
                        "roundId": bet.round_id,
                        "message": format!("🏆 {} vừa THẮNG ĐẬM {} cửa {} phiên #{}!", user.display_name, wallet::format_coin(payout), bet.side, bet.round_id),
                        "timestamp": fs::now_ms()
                    }),
                );
            }
        }
        let _ = fs::set_doc(
            &format!("doden_rounds/{}", bet.round_id),
            json!({
                "roundId": bet.round_id,
                "d1": dice[0],
                "d2": dice[1],
                "d3": dice[2],
                "total": sum,
                "isTai": is_tai,
                "settled": true,
                "timestamp": fs::now_ms()
            }),
        );
        if let Ok(mut s) = state().write() {
            if let Some(slot) = s.doden_bets.get_mut(idx) {
                *slot = bet;
            }
        }
    }
}

pub fn place_doden_bet(user: &UserSession, side: &str, amount_req: i64, all_in: bool) -> Result<String, String> {
    if user.is_guest {
        return Err("Tài khoản Khách không thể đặt cược! Hãy đăng nhập.".to_string());
    }
    let clean_side = if side.eq_ignore_ascii_case("TAI") { "TAI" } else { "XIU" };
    let w = wallet::get_wallet(&user.id);
    let bal = fs::i64_field(&w, "balanceVnd");
    let amount = if all_in { bal } else { amount_req };
    if amount <= 0 {
        return Err("Số Coin đặt cược phải lớn hơn 0!".to_string());
    }
    let (round_id, remaining) = current_doden_round();
    if remaining <= 2 {
        return Err("Sắp mở bát, vui lòng chờ phiên tiếp theo!".to_string());
    }
    wallet::adjust_balance(
        &user.id,
        -amount,
        "GAME_BET",
        &format!("Đặt cược Đỏ Đen phiên #{} ({})", round_id, clean_side),
        &format!("Cửa {} — {}", clean_side, wallet::format_coin(amount)),
        &user.display_name,
    )?;

    if amount >= BIG_ANNOUNCEMENT_THRESHOLD {
        let _ = fs::add_doc(
            "doden_announcements",
            None,
            json!({
                "type": "BET",
                "userId": user.id,
                "userName": user.display_name,
                "side": clean_side,
                "amountVnd": amount,
                "roundId": round_id,
                "message": format!("🔥 {} vừa TẤT TAY {} vào cửa {} phiên #{}!", user.display_name, wallet::format_coin(amount), clean_side, round_id),
                "timestamp": fs::now_ms()
            }),
        );
    }

    if let Ok(mut s) = state().write() {
        s.doden_bets.insert(
            0,
            DoDenBet {
                round_id,
                side: clean_side.to_string(),
                amount,
                settled: false,
                won: false,
                payout: 0,
                dice: [0, 0, 0],
            },
        );
        if s.doden_bets.len() > 30 {
            s.doden_bets.truncate(30);
        }
    }

    Ok(format!(
        "Đã đặt {} vào cửa {} (Phiên #{})!",
        wallet::format_coin(amount),
        clean_side,
        round_id
    ))
}

pub fn send_doden_chat(user: &UserSession, content: &str) -> Result<(), String> {
    let txt = content.trim();
    if txt.is_empty() {
        return Err("Nội dung chat không được trống!".to_string());
    }
    fs::add_doc(
        "doden_chat",
        None,
        json!({
            "senderId": user.id,
            "senderName": user.display_name,
            "senderAvatar": user.avatar_url,
            "content": txt,
            "timestamp": fs::now_ms()
        }),
    )?;
    Ok(())
}

// =========================================================================
// TIẾN LÊN MIỀN NAM (2/3/4 Players + Bots + Multi-Rank 70/30/50%-refund/0%)
// =========================================================================

pub fn create_tienlen_room(
    user: &UserSession,
    room_name: &str,
    max_players: i64,
    bot_count: i64,
    bet_amount: i64,
) -> Result<String, String> {
    if user.is_guest {
        return Err("Tài khoản Khách không thể tạo phòng Tiến Lên!".to_string());
    }
    let mp = max_players.clamp(2, 4);
    let bots = bot_count.clamp(0, mp - 1);
    let bet = bet_amount.max(1000);
    let w = wallet::get_wallet(&user.id);
    if fs::i64_field(&w, "balanceVnd") < bet {
        return Err(format!("Cần ít nhất {} để tạo phòng này!", wallet::format_coin(bet)));
    }
    let room_id = fs::gen_id("tl");
    let code = format!("{:04}", rand::random::<u16>() % 9000 + 1000);
    let mut players = vec![json!({
        "id": user.id,
        "name": user.display_name,
        "isBot": false,
        "cards": [],
        "passed": false,
        "finished": false,
        "rank": 0
    })];
    for b in 1..=bots {
        players.push(json!({
            "id": format!("bot_{}_{}", room_id, b),
            "name": format!("🤖 Bot {}", b),
            "isBot": true,
            "cards": [],
            "passed": false,
            "finished": false,
            "rank": 0
        }));
    }
    let now = fs::now_ms();
    fs::set_doc(
        &format!("tienlen_rooms/{}", room_id),
        json!({
            "roomCode": code,
            "roomName": if room_name.trim().is_empty() { format!("Phòng của {}", user.display_name) } else { room_name.trim().to_string() },
            "hostId": user.id,
            "hostName": user.display_name,
            "maxPlayers": mp,
            "botCount": bots,
            "betAmountVnd": bet,
            "status": "WAITING",
            "players": players,
            "finishOrderIds": [],
            "currentTurnIndex": 0,
            "lastPlayedByIndex": -1,
            "tableCards": [],
            "tableLabel": "",
            "winnerId": "",
            "winnerName": "",
            "potVnd": bet * mp,
            "distributablePotVnd": 0,
            "createdAt": now,
            "updatedAt": now
        }),
    )?;
    Ok(room_id)
}

pub fn join_tienlen_room(user: &UserSession, room_id: &str) -> Result<(), String> {
    if user.is_guest {
        return Err("Tài khoản Khách không thể tham gia phòng!".to_string());
    }
    let room = fs::get_doc(&format!("tienlen_rooms/{}", room_id))?
        .ok_or_else(|| "Phòng không tồn tại!".to_string())?;
    let mut players = room
        .get("players")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if players.iter().any(|p| fs::str_field(p, "id") == user.id) {
        return Ok(());
    }
    let max_p = fs::i64_field(&room, "maxPlayers") as usize;
    if players.len() >= max_p {
        return Err("Phòng đã đủ người chơi!".to_string());
    }
    players.push(json!({
        "id": user.id,
        "name": user.display_name,
        "isBot": false,
        "cards": [],
        "passed": false,
        "finished": false,
        "rank": 0
    }));
    fs::patch_doc(
        &format!("tienlen_rooms/{}", room_id),
        json!({ "players": players, "updatedAt": fs::now_ms() }),
    )?;
    Ok(())
}

pub fn start_tienlen_room(user: &UserSession, room_id: &str) -> Result<(), String> {
    let mut room = fs::get_doc(&format!("tienlen_rooms/{}", room_id))?
        .ok_or_else(|| "Phòng không tồn tại!".to_string())?;
    let mut players = room
        .get("players")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if players.len() < 2 {
        return Err("Cần ít nhất 2 người chơi (hoặc Bot) để bắt đầu!".to_string());
    }
    let bet = fs::i64_field(&room, "betAmountVnd");
    let mut deck: Vec<i32> = (0..52).collect();
    deck.shuffle(&mut rand::thread_rng());

    for (idx, p) in players.iter_mut().enumerate() {
        let mut hand: Vec<i32> = deck[idx * 13..(idx + 1) * 13].to_vec();
        hand.sort();
        if let Some(obj) = p.as_object_mut() {
            obj.insert("cards".into(), json!(hand));
            obj.insert("passed".into(), json!(false));
            obj.insert("finished".into(), json!(false));
            obj.insert("rank".into(), json!(0));
        }
        let is_bot = fs::bool_field(p, "isBot");
        let pid = fs::str_field(p, "id").to_string();
        if !is_bot && pid == user.id {
            let _ = wallet::adjust_balance(
                &pid,
                -bet,
                "GAME_BET",
                &format!("Cược Tiến Lên phòng #{}", fs::str_field(&room, "roomCode")),
                "Trừ tiền cược vào bàn",
                &user.display_name,
            );
        }
    }

    let pot = bet * (players.len() as i64);
    room["status"] = json!("PLAYING");
    room["players"] = json!(players);
    room["finishOrderIds"] = json!([]);
    room["currentTurnIndex"] = json!(0);
    room["lastPlayedByIndex"] = json!(-1);
    room["tableCards"] = json!([]);
    room["tableLabel"] = json!("Bắt đầu ván mới!");
    room["potVnd"] = json!(pot);
    room["updatedAt"] = json!(fs::now_ms());

    advance_bots_if_needed(&mut room);
    fs::set_doc(&format!("tienlen_rooms/{}", room_id), room)?;
    Ok(())
}

pub fn play_tienlen_move(user: &UserSession, room_id: &str, selected_cards: Vec<i32>, pass: bool) -> Result<String, String> {
    let mut room = fs::get_doc(&format!("tienlen_rooms/{}", room_id))?
        .ok_or_else(|| "Phòng không tồn tại!".to_string())?;
    if fs::str_field(&room, "status") != "PLAYING" {
        return Err("Ván bài chưa bắt đầu hoặc đã kết thúc!".to_string());
    }
    let turn_idx = fs::i64_field(&room, "currentTurnIndex") as usize;
    let players_len = room["players"].as_array().map(|a| a.len()).unwrap_or(0);
    if turn_idx >= players_len {
        return Err("Lượt chơi không hợp lệ!".to_string());
    }
    if fs::str_field(&room["players"][turn_idx], "id") != user.id {
        return Err("Chưa tới lượt của bạn!".to_string());
    }

    if pass {
        if room["tableCards"].as_array().map(|a| a.is_empty()).unwrap_or(true) {
            return Err("Bạn đang nắm vòng mới, không thể bỏ lượt!".to_string());
        }
        room["players"][turn_idx]["passed"] = json!(true);
        advance_turn(&mut room);
    } else {
        let table: Vec<i32> = room["tableCards"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect())
            .unwrap_or_default();
        if !tienlen::can_beat(&selected_cards, &table) {
            return Err("Bộ bài đánh ra không hợp lệ hoặc không chặn được bài trên bàn!".to_string());
        }
        let mut hand: Vec<i32> = room["players"][turn_idx]["cards"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect())
            .unwrap_or_default();
        for c in &selected_cards {
            if let Some(pos) = hand.iter().position(|x| x == c) {
                hand.remove(pos);
            } else {
                return Err("Lá bài không có trên tay bạn!".to_string());
            }
        }
        room["players"][turn_idx]["cards"] = json!(hand);
        room["tableCards"] = json!(selected_cards);
        room["tableLabel"] = json!(format!("{} vừa đánh {} lá", user.display_name, selected_cards.len()));
        room["lastPlayedByIndex"] = json!(turn_idx as i64);

        if hand.is_empty() {
            mark_player_finished(&mut room, turn_idx);
        }
        if fs::str_field(&room, "status") == "PLAYING" {
            advance_turn(&mut room);
        }
    }

    advance_bots_if_needed(&mut room);
    room["updatedAt"] = json!(fs::now_ms());
    fs::set_doc(&format!("tienlen_rooms/{}", room_id), room)?;
    Ok("Đã thực hiện nước đi!".to_string())
}

fn mark_player_finished(room: &mut Value, idx: usize) {
    let pid = fs::str_field(&room["players"][idx], "id").to_string();
    let pname = fs::str_field(&room["players"][idx], "name").to_string();
    let mut finish_order = fs::str_vec_field(room, "finishOrderIds");
    if !finish_order.contains(&pid) {
        finish_order.push(pid.clone());
    }
    let rank = finish_order.len() as i64;
    room["players"][idx]["finished"] = json!(true);
    room["players"][idx]["rank"] = json!(rank);
    if rank == 1 {
        room["winnerId"] = json!(pid);
        room["winnerName"] = json!(pname);
    }
    room["finishOrderIds"] = json!(finish_order.clone());

    let n = room["players"].as_array().map(|a| a.len()).unwrap_or(0);
    let active_left: Vec<usize> = (0..n)
        .filter(|&i| !fs::bool_field(&room["players"][i], "finished"))
        .collect();

    if active_left.len() <= 1 {
        if let Some(&last_idx) = active_left.first() {
            let last_id = fs::str_field(&room["players"][last_idx], "id").to_string();
            let mut fo = fs::str_vec_field(room, "finishOrderIds");
            if !fo.contains(&last_id) {
                fo.push(last_id);
            }
            let last_rank = fo.len() as i64;
            room["players"][last_idx]["finished"] = json!(true);
            room["players"][last_idx]["rank"] = json!(last_rank);
            room["finishOrderIds"] = json!(fo);
        }
        settle_tienlen_payouts(room);
    }
}

fn settle_tienlen_payouts(room: &mut Value) {
    room["status"] = json!("FINISHED");
    let bet = fs::i64_field(room, "betAmountVnd");
    let n = room["players"].as_array().map(|a| a.len()).unwrap_or(0) as i64;
    let total_pot = bet * n;
    let rank3_refund = if n >= 4 { bet / 2 } else { 0 };
    let distributable = total_pot - rank3_refund;
    room["potVnd"] = json!(total_pot);
    room["distributablePotVnd"] = json!(distributable);

    let players = room["players"].as_array().cloned().unwrap_or_default();
    for p in players {
        if fs::bool_field(&p, "isBot") {
            continue;
        }
        let pid = fs::str_field(&p, "id");
        let pname = fs::str_field(&p, "name");
        let rank = fs::i64_field(&p, "rank");
        let payout = match (n, rank) {
            (2, 1) => total_pot,
            (_, 1) => (distributable * 70) / 100,
            (_, 2) => (distributable * 30) / 100,
            (4, 3) => rank3_refund,
            _ => 0,
        };
        if payout > 0 {
            let _ = wallet::adjust_balance(
                pid,
                payout,
                "GAME_WIN",
                &format!("Thưởng Tiến Lên Hạng #{}", rank),
                &format!("Tổng pot {} — Nhận {}", wallet::format_coin(total_pot), wallet::format_coin(payout)),
                pname,
            );
        }
    }
}

fn advance_turn(room: &mut Value) {
    let n = room["players"].as_array().map(|a| a.len()).unwrap_or(0);
    if n == 0 {
        return;
    }
    let cur = fs::i64_field(room, "currentTurnIndex") as usize;
    let last_by = fs::i64_field(room, "lastPlayedByIndex");

    for step in 1..=n {
        let next = (cur + step) % n;
        let finished = fs::bool_field(&room["players"][next], "finished");
        let passed = fs::bool_field(&room["players"][next], "passed");
        if (next as i64) == last_by {
            // Everyone else passed -> clear table
            room["tableCards"] = json!([]);
            room["tableLabel"] = json!("Vòng mới!");
            for i in 0..n {
                room["players"][i]["passed"] = json!(false);
            }
            if !finished {
                room["currentTurnIndex"] = json!(next as i64);
                return;
            }
        }
        if !finished && !passed {
            room["currentTurnIndex"] = json!(next as i64);
            return;
        }
    }
    // Fallback: reset table to first unfinished player
    room["tableCards"] = json!([]);
    for i in 0..n {
        room["players"][i]["passed"] = json!(false);
    }
    for i in 0..n {
        if !fs::bool_field(&room["players"][i], "finished") {
            room["currentTurnIndex"] = json!(i as i64);
            return;
        }
    }
}

fn advance_bots_if_needed(room: &mut Value) {
    for _ in 0..24 {
        if fs::str_field(room, "status") != "PLAYING" {
            break;
        }
        let idx = fs::i64_field(room, "currentTurnIndex") as usize;
        let Some(p) = room["players"].get(idx) else {
            break;
        };
        if !fs::bool_field(p, "isBot") || fs::bool_field(p, "finished") {
            break;
        }
        let hand: Vec<i32> = p["cards"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect())
            .unwrap_or_default();
        let table: Vec<i32> = room["tableCards"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_i64().map(|v| v as i32)).collect())
            .unwrap_or_default();

        let mv = tienlen::choose_bot_move(&hand, &table);
        if !mv.is_empty() {
            let mut next_hand = hand;
            for c in &mv {
                if let Some(pos) = next_hand.iter().position(|x| x == c) {
                    next_hand.remove(pos);
                }
            }
            let bname = fs::str_field(&room["players"][idx], "name").to_string();
            room["players"][idx]["cards"] = json!(next_hand);
            room["tableCards"] = json!(mv);
            room["tableLabel"] = json!(format!("{} đánh {} lá", bname, mv.len()));
            room["lastPlayedByIndex"] = json!(idx as i64);
            if next_hand.is_empty() {
                mark_player_finished(room, idx);
            }
            if fs::str_field(room, "status") == "PLAYING" {
                advance_turn(room);
            }
        } else {
            room["players"][idx]["passed"] = json!(true);
            advance_turn(room);
        }
    }
}

pub fn send_tienlen_chat(user: &UserSession, room_id: &str, content: &str) -> Result<(), String> {
    let txt = content.trim();
    if txt.is_empty() {
        return Err("Nội dung chat không được trống!".to_string());
    }
    fs::add_doc(
        &format!("tienlen_rooms/{}/chat", room_id),
        None,
        json!({
            "senderId": user.id,
            "senderName": user.display_name,
            "senderAvatar": user.avatar_url,
            "content": txt,
            "timestamp": fs::now_ms()
        }),
    )?;
    Ok(())
}

pub fn card_label(c: i32) -> String {
    let rank = match c / 4 {
        0 => "3",
        1 => "4",
        2 => "5",
        3 => "6",
        4 => "7",
        5 => "8",
        6 => "9",
        7 => "10",
        8 => "J",
        9 => "Q",
        10 => "K",
        11 => "A",
        _ => "2",
    };
    let suit = match c % 4 {
        0 => "♠",
        1 => "♣",
        2 => "♦",
        _ => "♥",
    };
    format!("{}{}", rank, suit)
}
