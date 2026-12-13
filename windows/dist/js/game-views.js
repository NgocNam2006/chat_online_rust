import * as fb from "./firebase-service.js?v=7.4.1";
import * as tlEngine from "./tienlen-engine.js?v=7.4.1";

function vnd(n) {
  return Number(n || 0).toLocaleString("vi-VN") + " Coin";
}

function fmtDateTime(ts) {
  if (!ts) return "";
  const d = new Date(ts);
  const pad = (x) => String(x).padStart(2, "0");
  return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())} ${pad(d.getDate())}/${pad(d.getMonth() + 1)}`;
}

function fmtHM(ts) {
  if (!ts) return "";
  const d = new Date(ts);
  const pad = (x) => String(x).padStart(2, "0");
  return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

export function renderDiceCubeHtml(value, isRolling = false) {
  const v = Number(value) || 1;
  const pipColor = v === 1 || v === 4 ? "#dc2626" : "#111827";
  const pipMap = {
    1: [4],
    2: [0, 8],
    3: [0, 4, 8],
    4: [0, 2, 6, 8],
    5: [0, 2, 4, 6, 8],
    6: [0, 2, 3, 5, 6, 8]
  };
  const active = new Set(pipMap[v] || [4]);
  const bg = isRolling ? "#fef3c7" : "#f8fafc";
  const border = isRolling ? "#f59e0b" : "#cbd5e1";
  let cells = "";
  for (let i = 0; i < 9; i++) {
    const isBig = v === 1 && i === 4;
    const sz = isBig ? 15 : 10;
    cells += `<div style="display:flex;align-items:center;justify-content:center;">
      <span style="width:${sz}px;height:${sz}px;border-radius:50%;background:${active.has(i) ? pipColor : "transparent"};display:block;"></span>
    </div>`;
  }
  return `<div style="width:62px;height:62px;border-radius:14px;background:${bg};border:2px solid ${border};box-shadow:0 6px 14px rgba(0,0,0,0.4);padding:7px;display:grid;grid-template-columns:repeat(3,1fr);grid-template-rows:repeat(3,1fr);">${cells}</div>`;
}

function renderCardHtml(card, selected = false, compact = false, selectable = false) {
  const red = tlEngine.isRedSuit(card);
  const col = red ? "#dc2626" : "#111827";
  const w = compact ? 44 : 52;
  const h = compact ? 64 : 76;
  const bg = selected ? "#fef9c3" : "#ffffff";
  const bd = selected ? "2px solid #f59e0b" : "1px solid #cbd5e1";
  const tf = selected ? "transform:translateY(-10px);box-shadow:0 8px 16px rgba(0,0,0,0.45);" : "box-shadow:0 3px 8px rgba(0,0,0,0.28);";
  return `<div ${selectable ? `data-tl-card="${card}"` : ""} style="flex:0 0 auto;width:${w}px;height:${h}px;border-radius:10px;background:${bg};border:${bd};${tf}display:flex;flex-direction:column;align-items:center;justify-content:space-between;padding:5px 4px;cursor:${selectable ? "pointer" : "default"};user-select:none;">
    <div style="font-size:${compact ? 13 : 15}px;font-weight:900;color:${col};line-height:1;">${tlEngine.rankLabel(card)}</div>
    <div style="font-size:${compact ? 18 : 22}px;color:${col};line-height:1;">${tlEngine.suitSymbol(card)}</div>
  </div>`;
}

function buildTienLenHtml(state, helpers) {
  const { esc, avatarHtml, liveSelf } = helpers;
  const me = liveSelf();
  const w = state.wallet || { balanceVnd: 0 };
  const tl = state.tienlen;
  const room = tl.activeRoom;

  // LOBBY
  if (!room) {
    const parsedBet = Math.max(0, Math.floor(Number(String(tl.betInput || "").replace(/[^0-9]/g, "") || 0)));
    const betChips = [0, 10000, 50000, 100000, 500000, 1000000];
    const maxP = tl.maxPlayers || 4;
    const bots = Math.min(tl.botCount || 0, maxP - 1);

    return `
      <!-- TẠO PHÒNG TIẾN LÊN -->
      <div style="background:#111827;border:1.5px solid rgba(16,185,129,0.45);border-radius:18px;padding:14px;display:flex;flex-direction:column;gap:10px;">
        <div style="font-weight:800;font-size:15px;color:#fff;display:flex;align-items:center;gap:8px;">
          <span class="material-symbols-rounded" style="color:#10b981;">style</span>
          <span>Tạo phòng Đánh bài Tiến Lên</span>
        </div>
        <input id="tl-room-name" class="input" style="background:#0b1120;color:#fff;border-color:#334155;" maxlength="40" placeholder="Tên phòng..." value="${esc(tl.roomName || `Phòng của ${me.displayName}`)}" />

        <div style="font-size:12px;font-weight:700;color:#cbd5e1;">Số người chơi</div>
        <div class="chips-row">
          ${[2, 3, 4].map((n) => `<button class="chip ${maxP === n ? "active" : ""}" data-tl-max="${n}">👥 ${n} người</button>`).join("")}
        </div>

        <div style="font-size:12px;font-weight:700;color:#cbd5e1;">Số Bot / Player (Bạn + ${bots} Bot + ${maxP - 1 - bots} chỗ cho Player)</div>
        <div class="chips-row">
          ${Array.from({ length: maxP }, (_, b) => `<button class="chip ${bots === b ? "active" : ""}" data-tl-bots="${b}">${b === 0 ? "👥 Chỉ Player" : `🤖 ${b} Bot`}</button>`).join("")}
        </div>

        <div style="font-size:12px;font-weight:700;color:#cbd5e1;">Số tiền cược mỗi ván (Coin, 0 = Chơi vui)</div>
        <input id="tl-bet-input" type="number" min="0" step="1000" class="input" style="background:#0b1120;color:#fff;border-color:#334155;" value="${esc(tl.betInput)}" />
        <div class="chips-row">
          ${betChips.map((c) => `<button class="chip ${parsedBet === c ? "active" : ""}" data-tl-betchip="${c}">${c === 0 ? "Chơi vui (0 Coin)" : vnd(c)}</button>`).join("")}
        </div>

        <button id="tl-create-btn" class="btn btn-primary btn-full" style="background:#059669;height:46px;font-weight:800;" ${parsedBet > 0 && Number(w.balanceVnd || 0) < parsedBet ? "disabled" : ""}>
          + TẠO PHÒNG TIẾN LÊN
        </button>
      </div>

      <!-- GIA NHẬP BẰNG MÃ -->
      <div style="background:#111827;border:1px solid #1f2937;border-radius:16px;padding:12px;display:flex;gap:8px;">
        <input id="tl-join-code" class="input" style="background:#0b1120;color:#fff;border-color:#334155;text-transform:uppercase;" maxlength="8" placeholder="Nhập mã phòng (VD: TL1234)" value="${esc(tl.joinCode || "")}" />
        <button id="tl-join-code-btn" class="btn btn-primary btn-sm" style="white-space:nowrap;">Vào</button>
      </div>

      <!-- DANH SÁCH PHÒNG -->
      <div style="font-weight:800;font-size:14px;color:#cbd5e1;">Danh sách phòng Tiến Lên (${tl.rooms.length})</div>
      ${tl.rooms.length === 0 ? `
        <div style="background:#111827;border-radius:14px;padding:22px;text-align:center;color:#94a3b8;font-size:12.5px;">
          Chưa có phòng nào đang mở. Hãy tạo phòng mới ở phía trên để chơi cùng bạn bè hoặc Bot!
        </div>` : tl.rooms.map((r) => {
          const players = r.players || [];
          const alreadyIn = players.some((p) => p.id === me.id);
          const canJoin = alreadyIn || (r.status === "WAITING" && players.length < (r.maxPlayers || 4));
          return `
            <div style="background:#111827;border:1px solid ${alreadyIn ? "rgba(16,185,129,0.6)" : "#1f2937"};border-radius:14px;padding:12px;display:flex;align-items:center;gap:10px;">
              <div style="flex:1;min-width:0;">
                <div style="display:flex;align-items:center;gap:6px;">
                  <strong style="color:#fff;font-size:14px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${esc(r.roomName)}</strong>
                  <span style="background:#1e293b;color:#fde68a;border-radius:6px;padding:2px 6px;font-size:10.5px;font-weight:700;">${esc(r.roomCode)}</span>
                </div>
                <div style="font-size:11.5px;color:#94a3b8;margin-top:3px;">Người chơi: ${players.length}/${r.maxPlayers || 4} • ${r.botCount || 0} Bot • Cược: ${Number(r.betAmountVnd || 0) > 0 ? vnd(r.betAmountVnd) : "Vui (0 Coin)"}</div>
                <div style="font-size:11px;color:#64748b;">Chủ phòng: ${esc(r.hostName)} • ${r.status === "WAITING" ? "Đang chờ" : r.status === "PLAYING" ? "Đang chơi" : "Đã kết thúc"}</div>
              </div>
              <button class="btn btn-sm" style="background:${alreadyIn ? "#059669" : "#2563eb"};color:#fff;font-weight:700;" data-tl-join="${esc(r.id)}" ${canJoin ? "" : "disabled"}>
                ${alreadyIn ? "Vào lại" : canJoin ? "Gia nhập" : "Đầy"}
              </button>
            </div>`;
        }).join("")}`;
  }

  // ACTIVE ROOM TABLE
  const players = room.players || [];
  const totalP = players.length;
  const myIdx = players.findIndex((p) => p.id === me.id);
  const myP = myIdx >= 0 ? players[myIdx] : null;
  const isHost = room.hostId === me.id;
  const isMyTurn = room.status === "PLAYING" && myIdx >= 0 && myIdx === room.currentTurnIndex;
  const opponents = players.map((p, idx) => ({ p, idx })).filter((x) => x.idx !== myIdx);
  const selList = Array.from(tl.selectedCards || []).sort((a, b) => a - b);
  const validMove = isMyTurn && selList.length > 0 && tlEngine.canBeat(selList, room.tableCards || []);

  let centerHtml = "";
  if (room.status === "WAITING") {
    centerHtml = `
      <div style="color:#fde68a;font-weight:800;font-size:14px;">Đang chờ đủ người (${players.length}/${room.maxPlayers || 4})</div>
      <div style="color:#d1fae5;font-size:11.5px;margin-top:5px;">Chia sẻ mã <strong>${esc(room.roomCode)}</strong> cho bạn bè vào phòng hoặc bấm Bắt đầu ngay khi có từ 2 người.</div>
      ${isHost ? `<button id="tl-start-btn" class="btn btn-sm" style="margin-top:10px;background:#f59e0b;color:#111827;font-weight:800;" ${players.length < 2 ? "disabled" : ""}>▶ BẮT ĐẦU VÁN</button>` : ""}`;
  } else if (room.status === "FINISHED") {
    const ranked = [...players].sort((a, b) => (a.finishRank || 99) - (b.finishRank || 99));
    const distPot = Number(room.distributablePotVnd || room.potVnd || 0);
    centerHtml = `
      <div style="color:#fde047;font-weight:900;font-size:16px;">🏆 KẾT QUẢ XẾP HẠNG VÁN BÀI</div>
      ${Number(room.betAmountVnd || 0) > 0 ? `<div style="color:#6ee7b7;font-weight:700;font-size:12px;margin-top:3px;">Tổng quỹ chia Nhất/Nhì: ${vnd(distPot)}</div>` : ""}
      <div style="display:flex;flex-direction:column;gap:5px;width:100%;margin-top:8px;">
        ${ranked.map((rp) => {
          const badge = fb.tienLenRankBadge(rp.finishRank, totalP);
          const bet = Number(room.betAmountVnd || 0);
          let detail = "Chơi vui";
          let col = "#cbd5e1";
          if (bet > 0) {
            if (rp.finishRank === 1 && totalP >= 3) { detail = `+${vnd(rp.payoutVnd)} (70%)`; col = "#6ee7b7"; }
            else if (rp.finishRank === 1) { detail = `+${vnd(rp.payoutVnd)}`; col = "#6ee7b7"; }
            else if (rp.finishRank === 2 && totalP >= 3) { detail = `+${vnd(rp.payoutVnd)} (30%)`; col = "#6ee7b7"; }
            else if (rp.finishRank === 3 && totalP === 4) { detail = `Hoàn ${vnd(rp.payoutVnd)} (Mất 50%)`; col = "#fde68a"; }
            else { detail = `-${vnd(bet)} (Mất 100%)`; col = "#fca5a5"; }
          }
          return `<div style="background:rgba(0,0,0,0.28);border-radius:10px;padding:6px 10px;display:flex;justify-content:space-between;align-items:center;gap:8px;font-size:12px;">
            <strong style="color:#fff;">${badge} • ${esc(rp.name)}</strong>
            <strong style="color:${col};white-space:nowrap;">${detail}</strong>
          </div>`;
        }).join("")}
      </div>
      ${isHost ? `<button id="tl-start-btn" class="btn btn-sm" style="margin-top:10px;background:#f59e0b;color:#111827;font-weight:800;">▶ CHƠI VÁN MỚI</button>` : ""}`;
  } else {
    const turnP = players[room.currentTurnIndex];
    centerHtml = `
      <div style="color:#fde68a;font-weight:700;font-size:12px;">${esc(room.tableLabel || "Đang đánh...")}</div>
      ${(room.tableCards || []).length === 0
        ? `<div style="color:#a7f3d0;font-size:13px;font-weight:600;margin-top:8px;">Bàn trống • Lượt của ${esc(turnP ? turnP.name : "")}</div>`
        : `<div style="display:flex;justify-content:center;gap:6px;flex-wrap:wrap;margin-top:8px;">${room.tableCards.map((c) => renderCardHtml(c, false, true, false)).join("")}</div>`}
      ${Number(room.potVnd || 0) > 0 ? `<div style="color:#6ee7b7;font-size:11px;font-weight:700;margin-top:6px;">Tổng gà: ${vnd(room.potVnd)}</div>` : ""}`;
  }

  return `
    <!-- HEADER PHÒNG -->
    <div style="background:#111827;border:1px solid #1f2937;border-radius:14px;padding:10px 12px;display:flex;align-items:center;gap:8px;">
      <div style="flex:1;min-width:0;">
        <div style="font-weight:800;font-size:14.5px;color:#fff;">${esc(room.roomName)}</div>
        <div style="display:flex;align-items:center;gap:8px;margin-top:3px;font-size:11.5px;">
          <span id="tl-copy-code" style="cursor:pointer;background:#1e293b;color:#fde68a;border-radius:6px;padding:2px 7px;font-weight:700;">📋 Mã: ${esc(room.roomCode)}</span>
          <span style="color:#10b981;font-weight:700;">Cược: ${Number(room.betAmountVnd || 0) > 0 ? vnd(room.betAmountVnd) : "Vui"}</span>
        </div>
      </div>
      <button id="tl-leave-btn" class="btn btn-xs" style="background:rgba(239,68,68,0.16);border:1px solid rgba(239,68,68,0.5);color:#fca5a5;font-weight:700;">🚪 Rời</button>
    </div>

    <!-- BÀN BÀI XANH LỤC -->
    <div style="border-radius:20px;border:1.5px solid rgba(16,185,129,0.5);background:linear-gradient(180deg,#064e3b,#065f46,#022c22);padding:14px;display:flex;flex-direction:column;gap:12px;">
      <!-- ĐỐI THỦ -->
      <div style="display:grid;grid-template-columns:repeat(${Math.max(1, opponents.length)},1fr);gap:8px;">
        ${opponents.map(({ p, idx }) => {
          const isTurn = room.status === "PLAYING" && room.currentTurnIndex === idx;
          const finished = Number(p.finishRank || 0) > 0;
          const statusLabel = finished ? fb.tienLenRankBadge(p.finishRank, totalP) : p.passed ? "Bỏ lượt" : (p.hand || []).length > 0 ? `${p.hand.length} lá` : (p.isBot ? "BOT" : "Sẵn sàng");
          const statusCol = finished ? "#6ee7b7" : p.passed ? "#fca5a5" : "#fde68a";
          return `
            <div style="background:${finished ? "rgba(16,185,129,0.22)" : isTurn ? "rgba(245,158,11,0.22)" : "rgba(0,0,0,0.28)"};border:${isTurn || finished ? "2px" : "1px"} solid ${finished ? "#10b981" : isTurn ? "#f59e0b" : "rgba(255,255,255,0.14)"};border-radius:12px;padding:8px;text-align:center;">
              <div style="display:flex;justify-content:center;margin-bottom:3px;">${avatarHtml(p.avatar, 28)}</div>
              <div style="color:#fff;font-weight:700;font-size:11.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${esc(p.name)}</div>
              <div style="color:${statusCol};font-weight:700;font-size:10.5px;margin-top:2px;">${statusLabel}</div>
            </div>`;
        }).join("")}
      </div>

      <!-- GIỮA BÀN -->
      <div style="background:rgba(0,0,0,0.25);border:1px solid rgba(255,255,255,0.12);border-radius:16px;padding:14px;min-height:118px;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;">
        ${centerHtml}
      </div>

      <!-- BÀI CỦA BẠN -->
      ${myP && room.status === "PLAYING" ? (
        Number(myP.finishRank || 0) > 0 ? `
          <div style="background:rgba(16,185,129,0.22);border:1px solid #10b981;border-radius:12px;padding:12px;color:#6ee7b7;font-weight:700;font-size:12.5px;text-align:center;">
            🏅 Bạn đã về ${fb.tienLenRankTitle(myP.finishRank, totalP)}! Đang chờ các người chơi còn lại phân hạng...
          </div>` : `
          <div>
            <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
              <strong style="font-size:13px;color:${isMyTurn ? "#fde047" : "#d1fae5"};">${isMyTurn ? `🟢 ĐẾN LƯỢT BẠN (${(myP.hand || []).length} lá)` : `Bài của bạn (${(myP.hand || []).length} lá)`}</strong>
              ${selList.length > 0 ? `<button id="tl-clear-sel" class="btn btn-xs" style="background:transparent;color:#fca5a5;font-weight:700;">Bỏ chọn (${selList.length})</button>` : ""}
            </div>
            <div style="display:flex;gap:6px;overflow-x:auto;padding:14px 2px 6px;">
              ${(myP.hand || []).map((c) => renderCardHtml(c, tl.selectedCards.has(c), false, true)).join("")}
            </div>
            <div style="display:grid;grid-template-columns:1fr 1.4fr;gap:10px;margin-top:8px;">
              <button id="tl-pass-btn" class="btn" style="background:transparent;border:1px solid #fca5a5;color:#fca5a5;font-weight:800;height:44px;" ${isMyTurn && (room.tableCards || []).length > 0 ? "" : "disabled"}>BỎ LƯỢT</button>
              <button id="tl-play-btn" class="btn" style="background:#f59e0b;color:#111827;font-weight:800;height:44px;" ${validMove ? "" : "disabled"}>
                ${selList.length > 0 ? `ĐÁNH (${tlEngine.comboLabel(selList) || "Không hợp lệ"})` : "ĐÁNH BÀI"}
              </button>
            </div>
          </div>`
      ) : ""}
    </div>

    <!-- CHAT RIÊNG CỦA PHÒNG -->
    <div style="background:#111827;border:1px solid #1f2937;border-radius:18px;padding:14px;">
      <div style="display:flex;align-items:center;gap:8px;margin-bottom:10px;">
        <span class="material-symbols-rounded" style="color:#38bdf8;font-size:19px;">chat</span>
        <strong style="font-size:14px;color:#fff;">Chat phòng ${esc(room.roomCode)} (${tl.chatMessages.length})</strong>
      </div>
      <div id="tl-chat-list" style="background:#0b1120;border:1px solid #1e293b;border-radius:12px;padding:10px;min-height:96px;max-height:190px;overflow-y:auto;display:flex;flex-direction:column;gap:8px;margin-bottom:10px;">
        ${tl.chatMessages.length === 0 ? `<div style="color:#64748b;font-size:12px;text-align:center;margin:auto;">Chưa có tin nhắn trong phòng này.</div>` :
          tl.chatMessages.map((m) => `
            <div style="display:flex;gap:8px;align-items:flex-start;">
              ${avatarHtml(m.senderAvatar, 26)}
              <div style="flex:1;min-width:0;">
                <div style="font-size:11.5px;">
                  <strong style="color:${m.senderId === me.id ? "#10b981" : "#38bdf8"};">${esc(m.senderName)}</strong>
                  <span style="color:#64748b;font-size:10px;margin-left:6px;">${fmtHM(m.timestamp)}</span>
                </div>
                <div style="font-size:12.5px;color:#e2e8f0;word-break:break-word;">${esc(m.content)}</div>
              </div>
            </div>`).join("")}
      </div>
      <form id="tl-chat-form" style="display:flex;gap:8px;">
        <input id="tl-chat-input" class="input" style="background:#0b1120;color:#fff;border-color:#334155;" maxlength="240" placeholder="Nhắn tin riêng trong phòng..." value="${esc(tl.chatDraft || "")}" />
        <button type="submit" class="btn btn-primary btn-sm" style="white-space:nowrap;">Gửi</button>
      </form>
    </div>`;
}

export function buildGamesOverlayHtml(state, helpers) {
  const { esc, avatarHtml, liveSelf } = helpers;
  const me = liveSelf();
  const w = state.wallet || { balanceVnd: 0, debtVnd: 0, isOverdueBadDebt: false };
  const gameTab = state.activeGameTab || 0; // 0: Đỏ Đen, 1: Tiến Lên
  const g = state.doden;
  const isRestricted = Boolean(w.isOverdueBadDebt);
  const shortNo = g.roundId % 100000;
  const dice = g.displayDice || [3, 4, 5];
  const total = dice.reduce((a, b) => a + b, 0);
  const isTaiRes = total >= 11;
  const parsedAmt = Math.floor(Number(String(g.betInput || "").replace(/[^0-9]/g, "") || 0));
  const quickChips = [1000, 5000, 10000, 50000, 100000, 500000];
  const betHistory = (state.walletTx || []).filter((t) => (t.title || "").toLowerCase().includes("đỏ đen"));

  const statusText =
    g.phase === "BETTING" ? `ĐANG ĐẶT CƯỢC • ${g.countdownSec}s` :
    g.phase === "ROLLING" ? "ĐANG VĂNG XÍ NGẦU..." :
    `KẾT QUẢ: ${isTaiRes ? "TÀI" : "XỈU"} (${total})`;
  const statusColor =
    g.phase === "BETTING" ? (g.countdownSec <= 3 ? "#ef4444" : "#10b981") :
    g.phase === "ROLLING" ? "#f59e0b" :
    (isTaiRes ? "#ef4444" : "#38bdf8");

  const canBet = g.phase === "BETTING" && !g.isPlacingBet && !isRestricted && parsedAmt >= 1000 && Number(w.balanceVnd || 0) >= parsedAmt;

  const dodenBody = `
    <!-- THÔNG BÁO TỔNG ĐỎ ĐEN >= 50 TRIỆU COIN -->
    <div style="border-radius:16px;border:1.5px solid rgba(250,204,21,0.65);background:linear-gradient(90deg,#451a03,#78350f,#450a0a);padding:12px;">
      <div style="display:flex;align-items:center;gap:6px;color:#fde047;font-weight:800;font-size:12px;margin-bottom:6px;">
        <span class="material-symbols-rounded" style="font-size:19px;">campaign</span>
        <span>THÔNG BÁO TỔNG ĐỎ ĐEN (≥ 50.000.000 Coin)</span>
      </div>
      ${g.announcements.length === 0 ? `
        <div style="font-size:12px;color:rgba(254,243,199,0.85);">Chưa có đại gia nào cược hoặc thắng trên 50.000.000 Coin. Hãy là người đầu tiên lên bảng vàng!</div>
      ` : g.announcements.slice(0, 3).map((a) => `
        <div style="background:rgba(0,0,0,0.3);border-radius:10px;padding:7px 10px;margin-top:5px;">
          <div style="font-size:12px;font-weight:700;color:${a.type === "BIG_WIN" ? "#86efac" : "#fde68a"};">${esc(a.message)}</div>
          <div style="font-size:10px;color:rgba(253,230,138,0.65);margin-top:2px;">${fmtDateTime(a.timestamp)}</div>
        </div>
      `).join("")}
    </div>

    ${isRestricted ? `
      <div style="background:rgba(239,68,68,0.16);border:1px solid rgba(239,68,68,0.5);border-radius:14px;padding:12px;color:#fca5a5;font-size:12px;font-weight:700;">
        ⚠️ Tài khoản đang bị hạn chế do trễ hạn trả góp quá 1 ngày. Thanh toán đủ nợ ${vnd(w.debtVnd)} để tiếp tục đặt cược.
      </div>` : ""}

    <!-- BÀN XÍ NGẦU CHÍNH -->
    <div style="border-radius:20px;border:1.5px solid rgba(245,158,11,0.45);background:linear-gradient(180deg,#3b0a0a,#1f0a14,#0f172a);padding:16px;text-align:center;">
      <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:14px;">
        <span id="dd-round-no" style="background:rgba(255,255,255,0.12);color:#fde68a;border-radius:99px;padding:4px 10px;font-size:12px;font-weight:800;">PHIÊN #${shortNo}</span>
        <span id="dd-status-pill" style="background:${statusColor}33;border:1px solid ${statusColor};color:#fff;border-radius:99px;padding:4px 10px;font-size:12px;font-weight:800;">${statusText}</span>
      </div>

      <div id="dd-dice-row" style="display:flex;justify-content:center;gap:14px;margin:10px 0 14px;">
        ${dice.map((f) => renderDiceCubeHtml(f, g.phase === "ROLLING")).join("")}
      </div>

      <div id="dd-phase-foot">
        ${g.phase === "BETTING" ? `
          <div style="height:7px;background:rgba(255,255,255,0.14);border-radius:99px;overflow:hidden;margin-bottom:6px;">
            <div id="dd-timer-bar" style="height:100%;width:${Math.round((g.countdownSec / fb.DODEN_CONFIG.BETTING_SECONDS) * 100)}%;background:${g.countdownSec <= 3 ? "#ef4444" : "#f59e0b"};transition:width 0.15s linear;"></div>
          </div>
          <div id="dd-timer-text" style="font-size:12px;color:#cbd5e1;font-weight:600;">Còn ${g.countdownSec} giây để đặt cược chung bàn...</div>
        ` : g.phase === "ROLLING" ? `
          <div style="font-size:14px;color:#fde68a;font-weight:800;">🎲 Xí ngầu đang lăn...</div>
        ` : `
          <div style="display:inline-block;background:${isTaiRes ? "#dc2626" : "#1d4ed8"};color:#fff;font-weight:800;font-size:14px;padding:7px 16px;border-radius:12px;">
            ${isTaiRes ? "🔴 TÀI" : "⚫ XỈU"} • ${dice.join(" + ")} = ${total} ĐIỂM
          </div>
        `}
      </div>
    </div>

    ${g.lastSettlement ? `
      <div style="border-radius:12px;padding:11px;font-size:12.5px;font-weight:700;background:${g.lastSettlement.won ? "rgba(16,185,129,0.16)" : "rgba(239,68,68,0.16)"};border:1px solid ${g.lastSettlement.won ? "rgba(16,185,129,0.5)" : "rgba(239,68,68,0.5)"};color:${g.lastSettlement.won ? "#6ee7b7" : "#fca5a5"};">
        ${esc(g.lastSettlement.msg)}
      </div>` : ""}

    ${g.sharedHistory.length > 0 ? `
      <div style="background:#111827;border:1px solid #1f2937;border-radius:14px;padding:12px;">
        <div style="font-size:12px;font-weight:700;color:#94a3b8;margin-bottom:8px;">Lịch sử cầu chung (${g.sharedHistory.length} phiên gần nhất)</div>
        <div style="display:flex;gap:7px;overflow-x:auto;padding-bottom:2px;">
          ${g.sharedHistory.map((h) => `
            <div style="display:flex;flex-direction:column;align-items:center;flex:0 0 auto;">
              <div style="width:28px;height:28px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-weight:800;font-size:12px;color:#fff;background:${h.isTai ? "#dc2626" : "#1e293b"};border:1px solid ${h.isTai ? "#fca5a5" : "#64748b"};">${h.isTai ? "T" : "X"}</div>
              <div style="font-size:10px;color:#94a3b8;margin-top:2px;">${h.total}</div>
            </div>
          `).join("")}
        </div>
      </div>` : ""}

    <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;">
      <div id="dd-pick-tai" style="cursor:pointer;border-radius:18px;padding:14px 10px;text-align:center;background:linear-gradient(180deg,#b91c1c,#dc2626);border:${g.selectedSide === "TAI" || (g.phase === "RESULT" && isTaiRes) ? "2.5px solid #facc15" : "1px solid rgba(255,255,255,0.18)"};">
        <div style="font-size:26px;font-weight:900;color:#fff;">TÀI</div>
        <div style="font-size:11.5px;color:rgba(255,255,255,0.85);font-weight:600;">11 – 18 điểm • x2</div>
        <div id="dd-tai-total" style="font-size:11px;color:#fde68a;font-weight:700;margin-top:4px;">Tổng bàn: ${vnd(g.liveRound.totalTaiVnd)} (${g.liveRound.taiBetsCount || 0})</div>
        <div style="margin-top:6px;display:inline-block;background:rgba(0,0,0,0.32);border-radius:99px;padding:4px 10px;font-size:11.5px;font-weight:700;color:${g.betOnTai > 0 ? "#86efac" : "#cbd5e1"};">
          ${g.betOnTai > 0 ? `Bạn cược: ${vnd(g.betOnTai)}` : "Chạm để chọn"}
        </div>
      </div>

      <div id="dd-pick-xiu" style="cursor:pointer;border-radius:18px;padding:14px 10px;text-align:center;background:linear-gradient(180deg,#1e293b,#0f172a);border:${g.selectedSide === "XIU" || (g.phase === "RESULT" && !isTaiRes) ? "2.5px solid #facc15" : "1px solid rgba(255,255,255,0.18)"};">
        <div style="font-size:26px;font-weight:900;color:#fff;">XỈU</div>
        <div style="font-size:11.5px;color:rgba(255,255,255,0.85);font-weight:600;">3 – 10 điểm • x2</div>
        <div id="dd-xiu-total" style="font-size:11px;color:#fde68a;font-weight:700;margin-top:4px;">Tổng bàn: ${vnd(g.liveRound.totalXiuVnd)} (${g.liveRound.xiuBetsCount || 0})</div>
        <div style="margin-top:6px;display:inline-block;background:rgba(0,0,0,0.32);border-radius:99px;padding:4px 10px;font-size:11.5px;font-weight:700;color:${g.betOnXiu > 0 ? "#86efac" : "#cbd5e1"};">
          ${g.betOnXiu > 0 ? `Bạn cược: ${vnd(g.betOnXiu)}` : "Chạm để chọn"}
        </div>
      </div>
    </div>

    <div style="background:#111827;border:1px solid #1f2937;border-radius:18px;padding:14px;">
      <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;">
        <strong style="font-size:14px;color:#fff;">Mức cược (${g.selectedSide === "TAI" ? "Cửa TÀI" : "Cửa XỈU"})</strong>
        <button id="dd-allin-btn" class="btn btn-xs" style="background:#f59e0b;color:#111827;font-weight:800;border-radius:10px;padding:6px 12px;" ${Number(w.balanceVnd || 0) < 1000 || g.phase !== "BETTING" || isRestricted ? "disabled" : ""}>🔥 ALL IN</button>
      </div>
      <input id="dd-bet-input" type="number" min="1000" step="1000" class="input" style="background:#0b1120;color:#fff;border-color:#334155;margin-bottom:10px;" placeholder="Nhập số tiền cược (Coin)" value="${esc(g.betInput)}" />
      <div class="chips-row" style="margin-bottom:10px;">
        ${quickChips.map((c) => `<button class="chip ${parsedAmt === c ? "active" : ""}" data-dd-chip="${c}">${vnd(c)}</button>`).join("")}
      </div>
      <button id="dd-place-bet-btn" class="btn btn-primary btn-full" style="height:46px;font-weight:800;background:${g.selectedSide === "TAI" ? "#dc2626" : "#2563eb"};" ${canBet ? "" : "disabled"}>
        🎲 ${g.isPlacingBet ? "Đang đặt cược..." : g.phase !== "BETTING" ? "Đang khóa cược..." : parsedAmt > Number(w.balanceVnd || 0) ? "Số dư không đủ" : `ĐẶT CƯỢC ${g.selectedSide === "TAI" ? "TÀI" : "XỈU"} (${vnd(parsedAmt)})`}
      </button>
    </div>

    <div style="background:#111827;border:1px solid #1f2937;border-radius:18px;padding:14px;">
      <div style="display:flex;align-items:center;gap:8px;margin-bottom:10px;">
        <span class="material-symbols-rounded" style="color:#38bdf8;font-size:19px;">chat</span>
        <strong style="font-size:14px;color:#fff;">Phòng Chat Đỏ Đen (${g.chatMessages.length})</strong>
      </div>
      <div id="dd-chat-list" style="background:#0b1120;border:1px solid #1e293b;border-radius:12px;padding:10px;min-height:110px;max-height:210px;overflow-y:auto;display:flex;flex-direction:column;gap:8px;margin-bottom:10px;">
        ${g.chatMessages.length === 0 ? `<div style="color:#64748b;font-size:12px;text-align:center;margin:auto;">Chưa có tin nhắn nào. Hãy giao lưu cùng người chơi khác!</div>` :
          g.chatMessages.map((m) => `
            <div style="display:flex;gap:8px;align-items:flex-start;">
              ${avatarHtml(m.senderAvatar, 26)}
              <div style="flex:1;min-width:0;">
                <div style="font-size:11.5px;">
                  <strong style="color:${m.senderId === me.id ? "#10b981" : "#38bdf8"};">${esc(m.senderName)}</strong>
                  <span style="color:#64748b;font-size:10px;margin-left:6px;">${fmtHM(m.timestamp)}</span>
                </div>
                <div style="font-size:12.5px;color:#e2e8f0;word-break:break-word;">${esc(m.content)}</div>
              </div>
            </div>
          `).join("")}
      </div>
      <form id="dd-chat-form" style="display:flex;gap:8px;">
        <input id="dd-chat-input" class="input" style="background:#0b1120;color:#fff;border-color:#334155;" maxlength="240" placeholder="Nhắn tin phòng Đỏ Đen..." value="${esc(g.chatDraft || "")}" />
        <button type="submit" class="btn btn-primary btn-sm" style="white-space:nowrap;">Gửi</button>
      </form>
    </div>

    <div style="background:#111827;border:1px solid #1f2937;border-radius:18px;padding:14px;">
      <div style="display:flex;align-items:center;gap:8px;margin-bottom:10px;">
        <span class="material-symbols-rounded" style="color:#f59e0b;font-size:19px;">history</span>
        <strong style="font-size:14px;color:#fff;">Lịch sử đặt cược (${betHistory.length})</strong>
      </div>
      ${betHistory.length === 0 ? `
        <div style="color:#94a3b8;font-size:12px;padding:6px 0;">Chưa có lịch sử đặt cược nào. Hãy chọn cửa TÀI hoặc XỈU để bắt đầu!</div>
      ` : `
        <div style="display:flex;flex-direction:column;gap:8px;">
          ${betHistory.slice(0, 30).map((tx) => {
            const isWin = tx.type === "CREDIT";
            return `
              <div style="background:#0f172a;border:1px solid ${isWin ? "rgba(16,185,129,0.35)" : "#1e293b"};border-radius:12px;padding:9px 12px;display:flex;justify-content:space-between;align-items:center;gap:8px;">
                <div style="flex:1;min-width:0;">
                  <div style="font-size:12.5px;font-weight:700;color:#fff;">${esc(tx.title)}</div>
                  ${tx.note ? `<div style="font-size:11.5px;color:#94a3b8;">${esc(tx.note)}</div>` : ""}
                  <div style="font-size:10.5px;color:#64748b;margin-top:2px;">${fmtDateTime(tx.timestamp)} • Số dư sau: ${vnd(tx.balanceAfterVnd)}</div>
                </div>
                <strong style="color:${isWin ? "#10b981" : "#ef4444"};white-space:nowrap;font-size:13px;">${isWin ? "+" : "-"}${vnd(tx.amountVnd)}</strong>
              </div>`;
          }).join("")}
        </div>`}
    </div>`;

  return `
    <div class="overlay-page" style="background:#0b1120;color:#fff;">
      <div class="overlay-inner" style="background:#0b1120;color:#fff;">
        <div class="overlay-header" style="background:#111827;border-bottom:1px solid #1f2937;">
          <button class="hdr-btn" id="games-ov-close" style="color:#fff;"><span class="material-symbols-rounded">arrow_back</span></button>
          <span class="material-symbols-rounded" style="color:#ef4444;">sports_esports</span>
          <div style="flex:1;min-width:0;">
            <div style="font-weight:800;font-size:16px;color:#fff;">${gameTab === 0 ? "Trò chơi • Đỏ Đen Online" : "Trò chơi • Tiến Lên"}</div>
            <div style="font-size:11.5px;color:#94a3b8;">${gameTab === 0 ? `Đồng bộ toàn server • ${fb.DODEN_CONFIG.BETTING_SECONDS} giây / phiên` : "Tạo phòng • 2/3/4 người • Bot & Player"}</div>
          </div>
          <div style="background:rgba(16,185,129,0.18);border:1px solid rgba(16,185,129,0.5);color:#10b981;border-radius:99px;padding:4px 10px;font-size:12px;font-weight:800;white-space:nowrap;">
            🪙 ${vnd(w.balanceVnd)}
          </div>
        </div>

        <div style="background:#111827;padding:8px 12px;border-bottom:1px solid #1f2937;display:flex;gap:8px;">
          <button class="chip ${gameTab === 0 ? "active" : ""}" data-game-tab="0">🎲 Đỏ Đen (Tài Xỉu)</button>
          <button class="chip ${gameTab === 1 ? "active" : ""}" data-game-tab="1">🃏 Đánh bài Tiến Lên</button>
        </div>

        <div class="page-body" style="padding:12px;display:flex;flex-direction:column;gap:12px;">
          ${gameTab === 1 ? buildTienLenHtml(state, helpers) : dodenBody}
        </div>
      </div>
    </div>`;
}
