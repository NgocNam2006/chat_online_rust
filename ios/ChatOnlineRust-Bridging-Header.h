#ifndef ChatOnlineRust_Bridging_Header_h
#define ChatOnlineRust_Bridging_Header_h

#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

char* rust_engine_version(void);
void rust_free_string(char* ptr);

// Auth & Security
char* rust_sha256_hex(const char* input);
bool rust_verify_totp(const char* secret, const char* code);
char* rust_generate_otp(int64_t seed_ms);
char* rust_generate_totp_secret(int64_t seed_ms);
char* rust_validate_register(const char* username, const char* display_name, const char* email, const char* password, bool require_email);
char* rust_create_guest_profile(int64_t now_ms);
char* rust_send_otp_email(const char* to_email, const char* code, const char* purpose, const char* recipient_name);

// Wallet & Voucher
char* rust_plan_coin_transfer(const char* sender_id, const char* sender_name, double sender_balance, const char* target_id, const char* target_name, double amount, const char* note, int64_t now_ms);
char* rust_get_membership_plans(void);
char* rust_plan_membership_purchase(const char* user_id, const char* username, const char* current_tier, const char* target_tier, int32_t duration_months, double current_balance, int64_t now_ms);
char* rust_format_membership_expiry(const char* tier, int64_t expires_at_ms, int64_t now_ms);
char* rust_plan_membership_cancel(const char* user_id, const char* username, const char* current_tier, int64_t now_ms);

// Games: Đỏ Đen & Tiến Lên
char* rust_doden_round_state(int64_t now_ms);
char* rust_doden_settle_bet(const char* bet_side, double bet_amount, int32_t d1, int32_t d2, int32_t d3, const char* player_name);
bool rust_tienlen_can_beat(const int32_t* play_ptr, size_t play_len, const int32_t* table_ptr, size_t table_len);
size_t rust_tienlen_choose_bot_move(const int32_t* hand_ptr, size_t hand_len, const int32_t* table_ptr, size_t table_len, int32_t* out_ptr, size_t out_cap);
char* rust_tienlen_deal_hands(int32_t num_players, int64_t seed_ms);
char* rust_tienlen_calc_payouts(double bet_amount, int32_t num_players);

// Social, Admin & Utils
char* rust_make_private_chat_id(const char* uid_a, const char* uid_b);
char* rust_check_access_policy(const char* role, bool is_banned, bool maint, const char* maint_msg);
char* rust_build_vietqr_url(const char* bank_bin, const char* account_no, const char* account_name, int64_t amount, const char* add_info);
char* rust_format_coin(int64_t amount);
char* rust_solar_to_lunar(int32_t dd, int32_t mm, int32_t yy);
char* rust_check_github_update(const char* repo, const char* current_version, const char* platform);
char* rust_firestore_get_doc(const char* project_id, const char* api_key, const char* doc_path);

#endif
