use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct InstallmentQuote {
    pub principal_coin: i64,
    pub months: i32,
    pub interest_rate_percent: f64,
    pub interest_coin: i64,
    pub total_with_interest_coin: i64,
    pub monthly_payment_coin: i64,
}

pub fn interest_rate_for_months(months: i32) -> f64 {
    match months {
        1 => 0.5,
        3 => 2.0,
        5 => 6.0,
        7 => 11.0,
        9 => 15.0,
        _ => 0.5,
    }
}

pub fn calculate_installment(principal_coin: i64, months: i32) -> InstallmentQuote {
    let safe_months = match months {
        1 | 3 | 5 | 7 | 9 => months,
        _ => 1,
    };
    let safe_principal = principal_coin.max(0);
    let rate = interest_rate_for_months(safe_months);
    let interest = ((safe_principal as f64) * rate / 100.0).round() as i64;
    let total = safe_principal + interest.max(0);
    let monthly = (total + (safe_months as i64) - 1) / (safe_months as i64);
    InstallmentQuote {
        principal_coin: safe_principal,
        months: safe_months,
        interest_rate_percent: rate,
        interest_coin: interest.max(0),
        total_with_interest_coin: total,
        monthly_payment_coin: monthly,
    }
}
