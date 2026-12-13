use serde_json::json;

pub const DODEN_ROUND_SECONDS: i64 = 20;
pub const DODEN_BIG_WIN_THRESHOLD: f64 = 50_000_000.0;

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

/// Synchronized global 20-second Đỏ Đen round state from epoch milliseconds
pub fn round_state_json(now_ms: i64) -> String {
    let now_sec = now_ms / 1000;
    let round_id = now_sec / DODEN_ROUND_SECONDS;
    let elapsed = now_sec % DODEN_ROUND_SECONDS;
    let remaining = (DODEN_ROUND_SECONDS - elapsed).max(1);
    let phase = if remaining <= 3 { "LOCKED" } else { "BETTING" };
    json!({
        "roundId": round_id,
        "remainingSeconds": remaining,
        "phase": phase,
        "roundDuration": DODEN_ROUND_SECONDS
    })
    .to_string()
}

/// Deterministic or seeded 3-dice roll (1..=6 each)
pub fn roll_dice(seed: u64) -> [i32; 3] {
    let a = mix(seed ^ 0x1111_2222_3333_4444);
    let b = mix(a ^ 0x5555_6666_7777_8888);
    let c = mix(b ^ 0x9999_AAAA_BBBB_CCCC);
    [((a % 6) + 1) as i32, ((b % 6) + 1) as i32, ((c % 6) + 1) as i32]
}

/// Evaluate Đỏ Đen bet outcome, payout, and >50,000,000 Coin big-win global announcement
pub fn settle_bet_json(
    bet_side: &str,
    bet_amount: f64,
    d1: i32,
    d2: i32,
    d3: i32,
    player_name: &str,
) -> String {
    let c1 = d1.clamp(1, 6);
    let c2 = d2.clamp(1, 6);
    let c3 = d3.clamp(1, 6);
    let sum = c1 + c2 + c3;
    let outcome = if sum >= 11 { "TÀI" } else { "XỈU" };
    let normalized_side = bet_side.trim().to_uppercase();
    let picked_tai = normalized_side == "TÀI" || normalized_side == "TAI";
    let won = (picked_tai && sum >= 11) || (!picked_tai && sum <= 10);
    let payout = if won && bet_amount > 0.0 { bet_amount * 2.0 } else { 0.0 };
    let big_win = won && payout >= DODEN_BIG_WIN_THRESHOLD;
    let announcement = if big_win {
        format!(
            "{} vừa thắng lớn {} Coin tại Đỏ Đen ({} - {})!",
            player_name,
            payout as i64,
            outcome,
            sum
        )
    } else {
        String::new()
    };

    json!({
        "dice": [c1, c2, c3],
        "sum": sum,
        "outcome": outcome,
        "won": won,
        "payout": payout,
        "isBigWin": big_win,
        "bigWinAnnouncement": announcement
    })
    .to_string()
}
