use std::sync::{OnceLock, RwLock};

#[derive(Clone, Debug)]
pub struct UserSession {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub role: String,
    pub avatar_url: String,
    pub is_guest: bool,
}

#[derive(Clone, Debug)]
pub struct DoDenBet {
    pub round_id: i64,
    pub side: String,
    pub amount: i64,
    pub settled: bool,
    pub won: bool,
    pub payout: i64,
    pub dice: [u8; 3],
}

#[derive(Default)]
pub struct AppState {
    pub user: Option<UserSession>,
    pub flash: Option<(bool, String)>,
    pub dark_mode: bool,
    pub pending_reg_email: String,
    pub pending_reg_user: String,
    pub pending_reg_name: String,
    pub pending_forgot_email: String,
    pub doden_bets: Vec<DoDenBet>,
}

static STATE: OnceLock<RwLock<AppState>> = OnceLock::new();

pub fn state() -> &'static RwLock<AppState> {
    STATE.get_or_init(|| RwLock::new(AppState::default()))
}

pub fn current_user() -> Option<UserSession> {
    state().read().ok().and_then(|s| s.user.clone())
}

pub fn is_dark_mode() -> bool {
    state().read().map(|s| s.dark_mode).unwrap_or(false)
}

pub fn toggle_dark_mode() -> bool {
    if let Ok(mut s) = state().write() {
        s.dark_mode = !s.dark_mode;
        return s.dark_mode;
    }
    false
}

pub fn set_flash(ok: bool, msg: impl Into<String>) {
    if let Ok(mut s) = state().write() {
        s.flash = Some((ok, msg.into()));
    }
}

pub fn take_flash() -> Option<(bool, String)> {
    state().write().ok().and_then(|mut s| s.flash.take())
}
