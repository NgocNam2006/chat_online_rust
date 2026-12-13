#ifndef ChatOnlineRust_Bridging_Header_h
#define ChatOnlineRust_Bridging_Header_h

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

char* rust_engine_version(void);
bool rust_verify_totp(const char* secret, const char* code);
char* rust_send_otp_email(const char* to_email, const char* code, const char* purpose, const char* recipient_name);
bool rust_tienlen_can_beat(const int32_t* play_ptr, size_t play_len, const int32_t* table_ptr, size_t table_len);
size_t rust_tienlen_choose_bot_move(const int32_t* hand_ptr, size_t hand_len, const int32_t* table_ptr, size_t table_len, int32_t* out_ptr, size_t out_cap);
void rust_free_string(char* ptr);

#endif
