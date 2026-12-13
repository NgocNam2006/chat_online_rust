// Bộ luật Tiến Lên Miền Nam (52 lá — khớp 1:1 với TienLenEngine.kt trên Android)
// card = rank * 4 + suit | rank: 0=3..11=A, 12=2 | suit: 0=♠, 1=♣, 2=♦, 3=♥

const RANKS = ["3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A", "2"];
const SUITS = ["♠", "♣", "♦", "♥"];

export const rankOf = (c) => Math.floor(c / 4);
export const suitOf = (c) => c % 4;
export const rankLabel = (c) => RANKS[rankOf(c)] || "?";
export const suitSymbol = (c) => SUITS[suitOf(c)] || "";
export const isRedSuit = (c) => suitOf(c) >= 2;
export const isTwo = (c) => rankOf(c) === 12;
export const cardDisplay = (c) => `${rankLabel(c)}${suitSymbol(c)}`;

export function classify(rawCards) {
  const cards = Array.from(new Set(rawCards || [])).sort((a, b) => a - b);
  const n = cards.length;
  if (n === 0) return { type: "INVALID", cards: [], maxCard: -1, size: 0 };
  const maxCard = cards[n - 1];
  if (n === 1) return { type: "SINGLE", cards, maxCard, size: 1 };

  const ranks = cards.map(rankOf);
  if (ranks.every((r) => r === ranks[0])) {
    if (n === 2) return { type: "PAIR", cards, maxCard, size: 2 };
    if (n === 3) return { type: "TRIPLE", cards, maxCard, size: 3 };
    if (n === 4) return { type: "FOUR_OF_A_KIND", cards, maxCard, size: 4 };
    return { type: "INVALID", cards, maxCard: -1, size: 0 };
  }

  // Sảnh (>=3 lá liên tiếp, không chứa 2)
  if (n >= 3 && !ranks.includes(12) && new Set(ranks).size === n) {
    let ok = true;
    for (let i = 1; i < n; i++) {
      if (ranks[i] !== ranks[i - 1] + 1) { ok = false; break; }
    }
    if (ok) return { type: "STRAIGHT", cards, maxCard, size: n };
  }

  // Đôi thông (>=3 đôi liên tiếp, không chứa 2)
  if (n >= 6 && n % 2 === 0 && !ranks.includes(12)) {
    const pairCount = n / 2;
    let ok = true;
    for (let p = 0; p < pairCount; p++) {
      if (ranks[p * 2] !== ranks[p * 2 + 1]) { ok = false; break; }
      if (p > 0 && ranks[p * 2] !== ranks[(p - 1) * 2] + 1) { ok = false; break; }
    }
    if (ok) return { type: "DOUBLE_SEQ", cards, maxCard, size: n };
  }

  return { type: "INVALID", cards, maxCard: -1, size: 0 };
}

export function comboLabel(cards) {
  const c = classify(cards);
  if (c.type === "SINGLE") return `Lẻ ${cardDisplay(c.maxCard)}`;
  if (c.type === "PAIR") return `Đôi ${rankLabel(c.maxCard)}`;
  if (c.type === "TRIPLE") return `Sám cô ${rankLabel(c.maxCard)}`;
  if (c.type === "FOUR_OF_A_KIND") return `Tứ quý ${rankLabel(c.maxCard)}`;
  if (c.type === "STRAIGHT") return `Sảnh ${c.size} lá (${rankLabel(c.cards[0])}–${rankLabel(c.maxCard)})`;
  if (c.type === "DOUBLE_SEQ") return `${c.size / 2} đôi thông`;
  return "";
}

export function canBeat(playCards, tableCards) {
  const play = classify(playCards);
  if (play.type === "INVALID") return false;
  if (!tableCards || tableCards.length === 0) return true;

  const table = classify(tableCards);
  if (table.type === "INVALID") return true;

  if (play.type === table.type && play.size === table.size) {
    return play.maxCard > table.maxCard;
  }

  const tableSingleTwo = table.type === "SINGLE" && isTwo(table.maxCard);
  const tablePairTwo = table.type === "PAIR" && isTwo(table.maxCard);
  const tableThreePairSeq = table.type === "DOUBLE_SEQ" && table.size === 6;
  const tableFourKind = table.type === "FOUR_OF_A_KIND";

  const playThreePairSeq = play.type === "DOUBLE_SEQ" && play.size === 6;
  const playFourPairSeq = play.type === "DOUBLE_SEQ" && play.size >= 8;
  const playFourKind = play.type === "FOUR_OF_A_KIND";

  if (tableSingleTwo && (playThreePairSeq || playFourKind || playFourPairSeq)) return true;
  if (tablePairTwo && (playFourKind || playFourPairSeq)) return true;
  if (tableThreePairSeq && (playFourKind || playFourPairSeq)) return true;
  if (tableFourKind && playFourPairSeq) return true;
  return false;
}

function groupByRank(hand) {
  const map = {};
  for (const c of hand) {
    const r = rankOf(c);
    if (!map[r]) map[r] = [];
    map[r].push(c);
  }
  return map;
}

function findFourOfAKinds(byRank) {
  return Object.keys(byRank).map(Number).sort((a, b) => a - b)
    .filter((r) => byRank[r].length === 4)
    .map((r) => [...byRank[r]].sort((a, b) => a - b));
}

function findDoubleSeqs(byRank, pairCount) {
  const pairRanks = Object.keys(byRank).map(Number).filter((r) => r < 12 && byRank[r].length >= 2).sort((a, b) => a - b);
  const out = [];
  for (let i = 0; i <= pairRanks.length - pairCount; i++) {
    let ok = true;
    for (let k = 1; k < pairCount; k++) {
      if (pairRanks[i + k] !== pairRanks[i + k - 1] + 1) { ok = false; break; }
    }
    if (ok) {
      const cards = [];
      for (let k = 0; k < pairCount; k++) cards.push(...[...byRank[pairRanks[i + k]]].sort((a, b) => a - b).slice(0, 2));
      out.push(cards.sort((a, b) => a - b));
    }
  }
  return out;
}

function findAllStraights(hand, len, exact = false) {
  const byRank = groupByRank(hand.filter((c) => rankOf(c) < 12));
  const ranks = Object.keys(byRank).map(Number).sort((a, b) => a - b);
  if (ranks.length < len) return [];
  const out = [];
  for (let i = 0; i <= ranks.length - len; i++) {
    let ok = true;
    for (let k = 1; k < len; k++) {
      if (ranks[i + k] !== ranks[i + k - 1] + 1) { ok = false; break; }
    }
    if (ok) {
      const seq = [];
      for (let k = 0; k < len; k++) {
        const list = [...byRank[ranks[i + k]]].sort((a, b) => a - b);
        seq.push(k === len - 1 && exact ? list[list.length - 1] : list[0]);
      }
      out.push(seq.sort((a, b) => a - b));
    }
  }
  return out;
}

export function chooseBotMove(handRaw, tableCards) {
  const hand = Array.from(new Set(handRaw || [])).sort((a, b) => a - b);
  if (hand.length === 0) return [];
  const byRank = groupByRank(hand);

  if (!tableCards || tableCards.length === 0) {
    const straights = findAllStraights(hand, 3, false);
    if (straights.length > 0) return straights[0];
    const rankKeys = Object.keys(byRank).map(Number).sort((a, b) => a - b);
    const lowPair = rankKeys.find((r) => r < 12 && byRank[r].length >= 2);
    if (lowPair !== undefined) return byRank[lowPair].slice(0, 2);
    const lowTriple = rankKeys.find((r) => byRank[r].length >= 3);
    if (lowTriple !== undefined) return byRank[lowTriple].slice(0, 3);
    return [hand[0]];
  }

  const table = classify(tableCards);
  const candidates = [];

  if (table.type === "SINGLE") {
    hand.filter((c) => c > table.maxCard).forEach((c) => candidates.push([c]));
    if (isTwo(table.maxCard)) {
      candidates.push(...findFourOfAKinds(byRank), ...findDoubleSeqs(byRank, 3));
    }
  } else if (table.type === "PAIR") {
    for (const grp of Object.values(byRank)) {
      if (grp.length < 2) continue;
      const s = [...grp].sort((a, b) => a - b);
      for (let i = 0; i < s.length; i++) {
        for (let j = i + 1; j < s.length; j++) {
          const pair = [s[i], s[j]];
          if (canBeat(pair, tableCards)) candidates.push(pair);
        }
      }
    }
    if (isTwo(table.maxCard)) {
      candidates.push(...findFourOfAKinds(byRank), ...findDoubleSeqs(byRank, 4));
    }
  } else if (table.type === "TRIPLE") {
    for (const grp of Object.values(byRank)) {
      if (grp.length < 3) continue;
      const tri = [...grp].sort((a, b) => a - b).slice(0, 3);
      if (canBeat(tri, tableCards)) candidates.push(tri);
    }
  } else if (table.type === "FOUR_OF_A_KIND") {
    findFourOfAKinds(byRank).filter((x) => canBeat(x, tableCards)).forEach((x) => candidates.push(x));
    findDoubleSeqs(byRank, 4).filter((x) => canBeat(x, tableCards)).forEach((x) => candidates.push(x));
  } else if (table.type === "STRAIGHT") {
    findAllStraights(hand, table.size, true).filter((x) => canBeat(x, tableCards)).forEach((x) => candidates.push(x));
  } else if (table.type === "DOUBLE_SEQ") {
    findDoubleSeqs(byRank, table.size / 2).filter((x) => canBeat(x, tableCards)).forEach((x) => candidates.push(x));
    if (table.size === 6) {
      candidates.push(...findFourOfAKinds(byRank), ...findDoubleSeqs(byRank, 4));
    }
  } else {
    return [hand[0]];
  }

  if (candidates.length === 0) return [];
  candidates.sort((a, b) => a[a.length - 1] - b[b.length - 1]);
  return candidates[0];
}
