use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};

pub fn send_otp_email(to_email: &str, code: &str, purpose: &str, recipient_name: &str) -> Result<(), String> {
    let smtp_email = option_env!("SMTP_EMAIL").unwrap_or("Nam858307@gmail.com").trim();
    let smtp_pass = option_env!("SMTP_APP_PASSWORD").unwrap_or("").trim();
    if smtp_pass.is_empty() {
        return Err("SMTP_APP_PASSWORD chưa được cấu hình khi build bản Rust!".to_string());
    }

    let purpose_label = match purpose.trim().to_ascii_lowercase().as_str() {
        "reset_password" | "forgot" | "reset" | "forgot_password" => "Khôi phục mật khẩu",
        "2fa_login" | "2fa" => "Xác thực 2 yếu tố (2FA)",
        _ => "Xác minh đăng ký tài khoản",
    };

    let greeting = if recipient_name.trim().is_empty() {
        "Xin chào,".to_string()
    } else {
        format!("Xin chào {},", recipient_name.trim())
    };

    let subject = format!("[Chat Online Rust] Mã xác nhận {}: {}", purpose_label, code);
    let body = format!(
        "{}\n\nMã OTP {} Chat Online Rust của bạn là: {}\n\nMã có hiệu lực trong 5 phút. Không chia sẻ mã này cho bất kỳ ai.\n\n— Chat Online Rust (com.chatonline.io)",
        greeting, purpose_label, code
    );

    let from_mbox = format!("Chat Online Rust <{}>", smtp_email)
        .parse()
        .map_err(|e| format!("Invalid from address: {}", e))?;
    let to_mbox = to_email
        .trim()
        .parse()
        .map_err(|e| format!("Email người nhận không hợp lệ: {}", e))?;

    let email = Message::builder()
        .from(from_mbox)
        .to(to_mbox)
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body)
        .map_err(|e| format!("Build email error: {}", e))?;

    let creds = Credentials::new(smtp_email.to_string(), smtp_pass.replace(' ', ""));
    let mailer = SmtpTransport::relay("smtp.gmail.com")
        .map_err(|e| format!("SMTP relay error: {}", e))?
        .credentials(creds)
        .build();

    mailer.send(&email).map_err(|e| format!("Gửi email thất bại: {}", e))?;
    Ok(())
}
