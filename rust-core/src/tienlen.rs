use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComboType {
    Invalid,
    Single,
    Pair,
    Triple,
    FourOfAKind,
    Straight,
    DoubleSeq,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Combo {
    pub combo_type: ComboType,
    pub cards: Vec<i32>,
    pub max_card: i32,
}

pub fn rank_of(card: i32) -> i32 {
    card / 4
}

pub fn is_two(card: i32) -> bool {
    rank_of(card) == 12
}

pub fn classify(raw: &[i32]) -> Combo {
    let cards: Vec<i32> = raw.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    let n = cards.len();
    if n == 0 {
        return Combo { combo_type: ComboType::Invalid, cards: vec![], max_card: -1 };
    }
    let max_card = *cards.last().unwrap();
    if n == 1 {
        return Combo { combo_type: ComboType::Single, cards, max_card };
    }

    let ranks: Vec<i32> = cards.iter().map(|&c| rank_of(c)).collect();
    if ranks.iter().all(|&r| r == ranks[0]) {
        let ct = match n {
            2 => ComboType::Pair,
            3 => ComboType::Triple,
            4 => ComboType::FourOfAKind,
            _ => ComboType::Invalid,
        };
        return Combo { combo_type: ct, cards, max_card };
    }

    // Sảnh: >= 3 lá liên tiếp, không chứa 2 (rank 12)
    if n >= 3 && !ranks.contains(&12) {
        let uniq: BTreeSet<i32> = ranks.iter().copied().collect();
        if uniq.len() == n && ranks.windows(2).all(|w| w[1] == w[0] + 1) {
            return Combo { combo_type: ComboType::Straight, cards, max_card };
        }
    }

    // Đôi thông: >= 3 đôi liên tiếp, không chứa 2
    if n >= 6 && n % 2 == 0 && !ranks.contains(&12) {
        let pair_count = n / 2;
        let mut ok = true;
        for p in 0..pair_count {
            if ranks[p * 2] != ranks[p * 2 + 1] {
                ok = false;
                break;
            }
            if p > 0 && ranks[p * 2] != ranks[(p - 1) * 2] + 1 {
                ok = false;
                break;
            }
        }
        if ok {
            return Combo { combo_type: ComboType::DoubleSeq, cards, max_card };
        }
    }

    Combo { combo_type: ComboType::Invalid, cards: vec![], max_card: -1 }
}

pub fn can_beat(play_cards: &[i32], table_cards: &[i32]) -> bool {
    let play = classify(play_cards);
    if play.combo_type == ComboType::Invalid {
        return false;
    }
    if table_cards.is_empty() {
        return true;
    }
    let table = classify(table_cards);
    if table.combo_type == ComboType::Invalid {
        return true;
    }

    if play.combo_type == table.combo_type && play.cards.len() == table.cards.len() {
        return play.max_card > table.max_card;
    }

    let table_single_two = table.combo_type == ComboType::Single && is_two(table.max_card);
    let table_pair_two = table.combo_type == ComboType::Pair && is_two(table.max_card);
    let table_3_pairs = table.combo_type == ComboType::DoubleSeq && table.cards.len() == 6;
    let table_four = table.combo_type == ComboType::FourOfAKind;

    let play_3_pairs = play.combo_type == ComboType::DoubleSeq && play.cards.len() == 6;
    let play_4_pairs = play.combo_type == ComboType::DoubleSeq && play.cards.len() >= 8;
    let play_four = play.combo_type == ComboType::FourOfAKind;

    (table_single_two && (play_3_pairs || play_four || play_4_pairs))
        || (table_pair_two && (play_four || play_4_pairs))
        || (table_3_pairs && (play_four || play_4_pairs))
        || (table_four && play_4_pairs)
}

fn group_by_rank(hand: &[i32]) -> BTreeMap<i32, Vec<i32>> {
    let mut map: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for &c in hand {
        map.entry(rank_of(c)).or_default().push(c);
    }
    for v in map.values_mut() {
        v.sort();
    }
    map
}

fn find_four_of_a_kinds(by_rank: &BTreeMap<i32, Vec<i32>>) -> Vec<Vec<i32>> {
    by_rank.values().filter(|v| v.len() == 4).cloned().collect()
}

fn find_double_seqs(by_rank: &BTreeMap<i32, Vec<i32>>, pair_count: usize) -> Vec<Vec<i32>> {
    let pair_ranks: Vec<i32> = by_rank
        .iter()
        .filter(|(&r, v)| r < 12 && v.len() >= 2)
        .map(|(&r, _)| r)
        .collect();
    if pair_ranks.len() < pair_count {
        return vec![];
    }
    let mut out = Vec::new();
    for i in 0..=pair_ranks.len() - pair_count {
        if (1..pair_count).all(|k| pair_ranks[i + k] == pair_ranks[i + k - 1] + 1) {
            let mut cards = Vec::new();
            for k in 0..pair_count {
                cards.extend_from_slice(&by_rank[&pair_ranks[i + k]][..2]);
            }
            cards.sort();
            out.push(cards);
        }
    }
    out
}

fn find_straights(hand: &[i32], len: usize, exact: bool) -> Vec<Vec<i32>> {
    let non_two: Vec<i32> = hand.iter().copied().filter(|&c| rank_of(c) < 12).collect();
    let by_rank = group_by_rank(&non_two);
    let ranks: Vec<i32> = by_rank.keys().copied().collect();
    if ranks.len() < len {
        return vec![];
    }
    let mut out = Vec::new();
    for i in 0..=ranks.len() - len {
        if (1..len).all(|k| ranks[i + k] == ranks[i + k - 1] + 1) {
            let mut seq = Vec::with_capacity(len);
            for k in 0..len {
                let list = &by_rank[&ranks[i + k]];
                seq.push(if k == len - 1 && exact { *list.last().unwrap() } else { list[0] });
            }
            seq.sort();
            out.push(seq);
        }
    }
    out
}

pub fn choose_bot_move(hand_raw: &[i32], table_cards: &[i32]) -> Vec<i32> {
    let hand: Vec<i32> = hand_raw.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    if hand.is_empty() {
        return vec![];
    }
    let by_rank = group_by_rank(&hand);

    if table_cards.is_empty() {
        let straights = find_straights(&hand, 3, false);
        if let Some(s) = straights.first() {
            return s.clone();
        }
        if let Some((_, v)) = by_rank.iter().find(|(&r, v)| r < 12 && v.len() >= 2) {
            return v[..2].to_vec();
        }
        if let Some((_, v)) = by_rank.iter().find(|(_, v)| v.len() >= 3) {
            return v[..3].to_vec();
        }
        return vec![hand[0]];
    }

    let table = classify(table_cards);
    let mut candidates: Vec<Vec<i32>> = Vec::new();

    match table.combo_type {
        ComboType::Single => {
            for &c in hand.iter().filter(|&&c| c > table.max_card) {
                candidates.push(vec![c]);
            }
            if is_two(table.max_card) {
                candidates.extend(find_four_of_a_kinds(&by_rank));
                candidates.extend(find_double_seqs(&by_rank, 3));
            }
        }
        ComboType::Pair => {
            for v in by_rank.values().filter(|v| v.len() >= 2) {
                for i in 0..v.len() {
                    for j in i + 1..v.len() {
                        let pair = vec![v[i], v[j]];
                        if can_beat(&pair, table_cards) {
                            candidates.push(pair);
                        }
                    }
                }
            }
            if is_two(table.max_card) {
                candidates.extend(find_four_of_a_kinds(&by_rank));
                candidates.extend(find_double_seqs(&by_rank, 4));
            }
        }
        ComboType::Triple => {
            for v in by_rank.values().filter(|v| v.len() >= 3) {
                let tri = v[..3].to_vec();
                if can_beat(&tri, table_cards) {
                    candidates.push(tri);
                }
            }
        }
        ComboType::FourOfAKind => {
            candidates.extend(find_four_of_a_kinds(&by_rank).into_iter().filter(|x| can_beat(x, table_cards)));
            candidates.extend(find_double_seqs(&by_rank, 4).into_iter().filter(|x| can_beat(x, table_cards)));
        }
        ComboType::Straight => {
            candidates.extend(find_straights(&hand, table.cards.len(), true).into_iter().filter(|x| can_beat(x, table_cards)));
        }
        ComboType::DoubleSeq => {
            candidates.extend(find_double_seqs(&by_rank, table.cards.len() / 2).into_iter().filter(|x| can_beat(x, table_cards)));
            if table.cards.len() == 6 {
                candidates.extend(find_four_of_a_kinds(&by_rank));
                candidates.extend(find_double_seqs(&by_rank, 4));
            }
        }
        ComboType::Invalid => return vec![hand[0]],
    }

    candidates
        .into_iter()
        .min_by_key(|c| *c.last().unwrap_or(&i32::MAX))
        .unwrap_or_default()
}

fn lcg_next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

/// Shuffle a 52-card deck and deal 13 sorted cards to each player (2, 3, or 4 players)
pub fn deal_hands_json(num_players: usize, seed_ms: u64) -> String {
    let n = num_players.clamp(2, 4);
    let mut deck: Vec<i32> = (0..52).collect();
    let mut rng = if seed_ms == 0 { 0xCAFE_BABE_1234_5678 } else { seed_ms };
    for i in (1..deck.len()).rev() {
        let j = (lcg_next(&mut rng) as usize) % (i + 1);
        deck.swap(i, j);
    }
    let mut hands: Vec<Vec<i32>> = Vec::with_capacity(n);
    for p in 0..n {
        let mut h = deck[p * 13..(p + 1) * 13].to_vec();
        h.sort();
        hands.push(h);
    }
    serde_json::json!({
        "playerCount": n,
        "hands": hands
    })
    .to_string()
}

/// Calculate exact Tiến Lên ranking payouts (4 players: 1st +70% pot, 2nd +30% pot, 3rd -50% bet, 4th -100% bet)
pub fn calc_rank_payouts_json(bet_amount: f64, num_players: usize) -> String {
    let bet = bet_amount.max(0.0);
    let n = num_players.clamp(2, 4);
    match n {
        2 => {
            let pot = bet * 2.0;
            serde_json::json!({
                "playerCount": 2,
                "betAmount": bet,
                "totalPot": pot,
                "payouts": [pot, 0.0],
                "netDeltas": [bet, -bet]
            })
            .to_string()
        }
        3 => {
            let pot = bet * 2.5; // 3rd loses 100%, 2nd loses 50% -> 1st gets 100% of pot
            let r1 = (pot * 0.70).floor();
            let r2 = (pot * 0.30).floor();
            serde_json::json!({
                "playerCount": 3,
                "betAmount": bet,
                "totalPot": pot,
                "payouts": [r1, r2, 0.0],
                "netDeltas": [r1 - bet, r2 - bet, -bet]
            })
            .to_string()
        }
        _ => {
            // 4 players: 3rd loses 50% (refunded 50% = 0.5*bet), 4th loses 100%, remaining pot = 3.5 * bet
            // Example: bet = 10k -> 3rd loses 5k -> total pot = 35k; 1st = 70% of 35k, 2nd = 30% of 35k
            let total_pot = bet * 3.5;
            let r1 = (total_pot * 0.70).floor();
            let r2 = (total_pot * 0.30).floor();
            let r3_refund = (bet * 0.50).floor();
            serde_json::json!({
                "playerCount": 4,
                "betAmount": bet,
                "totalPot": total_pot,
                "payouts": [r1, r2, r3_refund, 0.0],
                "netDeltas": [r1 - bet, r2 - bet, -(bet * 0.50).floor(), -bet]
            })
            .to_string()
        }
    }
}

/// Compute next active turn index & whether the current round resets (everyone else passed)
pub fn next_turn_state_json(
    current_turn: usize,
    num_players: usize,
    finished_players: &[usize],
    passed_players: &[usize],
) -> String {
    let n = num_players.clamp(2, 4);
    let active_count = (0..n).filter(|p| !finished_players.contains(p)).count();
    if active_count <= 1 {
        return serde_json::json!({
            "matchOver": true,
            "nextTurn": current_turn,
            "resetRound": true
        })
        .to_string();
    }
    for step in 1..=n {
        let cand = (current_turn + step) % n;
        if !finished_players.contains(&cand) && !passed_players.contains(&cand) {
            let reset_round = cand == current_turn;
            return serde_json::json!({
                "matchOver": false,
                "nextTurn": cand,
                "resetRound": reset_round
            })
            .to_string();
        }
    }
    serde_json::json!({
        "matchOver": false,
        "nextTurn": current_turn,
        "resetRound": true
    })
    .to_string()
}

