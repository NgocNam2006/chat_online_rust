use serde_json::{json, Value};
use std::f64::consts::PI;

/// Fetch latest GitHub Release and filter asset URL by platform ("android" -> .apk, "ios" -> .ipa, "windows" -> .exe)
pub fn check_github_update_json(repo: &str, current_version: &str, platform: &str) -> String {
    let clean_repo = if repo.trim().is_empty() {
        "NgocNam2006/chat_online_rust"
    } else {
        repo.trim()
    };
    let fallback_url = format!("https://github.com/{}/releases/latest", clean_repo);
    let api_url = format!("https://api.github.com/repos/{}/releases/latest", clean_repo);
    let ext = match platform.trim().to_lowercase().as_str() {
        "android" | "apk" => ".apk",
        "ios" | "ipa" => ".ipa",
        "windows" | "win" | "exe" => ".exe",
        _ => ".apk",
    };

    let resp = ureq::get(&api_url)
        .set("User-Agent", &format!("ChatOnlineRust-Core/{}", current_version))
        .set("Accept", "application/vnd.github+json")
        .call();

    match resp {
        Ok(r) => {
            if let Ok(v) = r.into_json::<Value>() {
                let tag = v
                    .get("tag_name")
                    .and_then(|x| x.as_str())
                    .unwrap_or(current_version);
                let notes = v.get("body").and_then(|x| x.as_str()).unwrap_or("");
                let html_url = v
                    .get("html_url")
                    .and_then(|x| x.as_str())
                    .unwrap_or(&fallback_url);
                let mut dl_url = html_url.to_string();
                if let Some(assets) = v.get("assets").and_then(|x| x.as_array()) {
                    for a in assets {
                        let name = a
                            .get("name")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_lowercase();
                        if name.ends_with(ext) {
                            if let Some(u) = a.get("browser_download_url").and_then(|x| x.as_str()) {
                                dl_url = u.to_string();
                                break;
                            }
                        }
                    }
                }
                let has_update = normalize_ver(tag) != normalize_ver(current_version);
                return json!({
                    "ok": true,
                    "latestVersion": tag,
                    "currentVersion": current_version,
                    "hasUpdate": has_update,
                    "downloadUrl": dl_url,
                    "notes": notes
                })
                .to_string();
            }
        }
        Err(_) => {}
    }

    json!({
        "ok": false,
        "latestVersion": current_version,
        "currentVersion": current_version,
        "hasUpdate": false,
        "downloadUrl": fallback_url,
        "notes": ""
    })
    .to_string()
}

fn normalize_ver(v: &str) -> String {
    v.trim().trim_start_matches('v').trim_start_matches('V').to_lowercase()
}

fn percent_encode(input: &str) -> String {
    let mut out = String::new();
    for b in input.as_bytes() {
        let ch = *b as char;
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' || ch == '~' {
            out.push(ch);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Build standardized VietQR image URL (default: Vietcombank 970436 / 1070305973 / HO NGOC NAM)
pub fn build_vietqr_url(
    bank_bin: &str,
    account_no: &str,
    account_name: &str,
    amount: i64,
    add_info: &str,
) -> String {
    let bin = if bank_bin.trim().is_empty() { "970436" } else { bank_bin.trim() };
    let acc = if account_no.trim().is_empty() { "1070305973" } else { account_no.trim() };
    let name = if account_name.trim().is_empty() { "HO NGOC NAM" } else { account_name.trim() };

    let mut url = format!(
        "https://img.vietqr.io/image/{}-{}-compact2.png?accountName={}",
        bin,
        acc,
        percent_encode(name)
    );
    if amount > 0 {
        url.push_str(&format!("&amount={}", amount));
    }
    if !add_info.trim().is_empty() {
        url.push_str(&format!("&addInfo={}", percent_encode(add_info.trim())));
    }
    url
}

/// Format Coin integer with comma separators (e.g., 1250000 -> "1,250,000 Coin")
pub fn format_coin(amount: i64) -> String {
    let neg = amount < 0;
    let s = amount.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if neg {
        format!("-{} Coin", formatted)
    } else {
        format!("{} Coin", formatted)
    }
}

/// Vietnamese relative time formatter
pub fn format_relative_time(ts_ms: i64, now_ms: i64) -> String {
    if ts_ms <= 0 || now_ms <= ts_ms {
        return "Vừa xong".to_string();
    }
    let diff_sec = (now_ms - ts_ms) / 1000;
    if diff_sec < 60 {
        "Vừa xong".to_string()
    } else if diff_sec < 3600 {
        format!("{} phút trước", diff_sec / 60)
    } else if diff_sec < 86400 {
        format!("{} giờ trước", diff_sec / 3600)
    } else {
        format!("{} ngày trước", diff_sec / 86400)
    }
}

// =========================================================================
// Vietnamese Lunar Calendar (Exact Rust port of Android LunarCalendarUtil.kt)
// =========================================================================

const CAN: [&str; 10] = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"];
const CHI: [&str; 12] = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];

fn jd_from_date(dd: i32, mm: i32, yy: i32) -> i32 {
    let a = ((14 - mm) as f64 / 12.0).floor() as i32;
    let y = yy + 4800 - a;
    let m = mm + 12 * a - 3;
    let mut jd = dd
        + ((153 * m + 2) as f64 / 5.0).floor() as i32
        + 365 * y
        + (y as f64 / 4.0).floor() as i32
        - (y as f64 / 100.0).floor() as i32
        + (y as f64 / 400.0).floor() as i32
        - 32045;
    if jd < 2299161 {
        jd = dd
            + ((153 * m + 2) as f64 / 5.0).floor() as i32
            + 365 * y
            + (y as f64 / 4.0).floor() as i32
            - 32083;
    }
    jd
}

fn new_moon(k: i32) -> f64 {
    let t = k as f64 / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;
    let mut jd1 = 2415020.75933 + 29.53058868 * k as f64 + 0.0001178 * t2 - 0.000000155 * t3;
    jd1 += 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t2) * dr).sin();
    let m = 359.2242 + 29.10535608 * k as f64 - 0.0000333 * t2 - 0.00000347 * t3;
    let mpr = 306.0253 + 385.81691806 * k as f64 + 0.0107306 * t2 + 0.00001236 * t3;
    let f = 21.2964 + 390.67050646 * k as f64 - 0.0016528 * t2 - 0.00000239 * t3;
    let mut c1 = (0.1734 - 0.000393 * t) * (m * dr).sin() + 0.0021 * (2.0 * dr * m).sin();
    c1 = c1 - 0.4068 * (mpr * dr).sin() + 0.0161 * (dr * 2.0 * mpr).sin();
    c1 -= 0.0004 * (dr * 3.0 * mpr).sin();
    c1 = c1 + 0.0104 * (dr * 2.0 * f).sin() - 0.0051 * (dr * (m + mpr)).sin();
    c1 = c1 - 0.0074 * (dr * (m - mpr)).sin() + 0.0004 * (dr * (2.0 * f + m)).sin();
    c1 = c1 - 0.0004 * (dr * (2.0 * f - m)).sin() - 0.0006 * (dr * (2.0 * f + mpr)).sin();
    c1 = c1 + 0.0010 * (dr * (2.0 * f - mpr)).sin() + 0.0005 * (dr * (2.0 * mpr + m)).sin();
    let deltat = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else {
        -0.000278 + 0.000265 * t + 0.000262 * t2
    };
    jd1 + c1 - deltat
}

fn get_new_moon_day(k: i32, tz: f64) -> i32 {
    (new_moon(k) + 0.5 + tz / 24.0).floor() as i32
}

fn sun_longitude(jdn: f64) -> f64 {
    let t = (jdn - 2451545.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.52910 + 35999.05030 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t2;
    let mut dl = (1.914600 - 0.004817 * t - 0.000014 * t2) * (dr * m).sin();
    dl += (0.019993 - 0.000101 * t) * (dr * 2.0 * m).sin() + 0.000290 * (dr * 3.0 * m).sin();
    let mut l = (l0 + dl) * dr;
    l -= PI * 2.0 * (l / (PI * 2.0)).floor();
    l
}

fn get_sun_longitude(day_number: i32, tz: f64) -> i32 {
    (sun_longitude(day_number as f64 - 0.5 - tz / 24.0) / PI * 6.0).floor() as i32
}

fn get_lunar_month_11(yy: i32, tz: f64) -> i32 {
    let off = jd_from_date(31, 12, yy) - 2415021;
    let k = (off as f64 / 29.530588853).floor() as i32;
    let mut nm = get_new_moon_day(k, tz);
    if get_sun_longitude(nm, tz) >= 9 {
        nm = get_new_moon_day(k - 1, tz);
    }
    nm
}

fn get_leap_month_offset(a11: i32, tz: f64) -> i32 {
    let k = ((a11 as f64 - 2415021.076998695) / 29.530588853 + 0.5).floor() as i32;
    let mut i = 1;
    let mut arc = get_sun_longitude(get_new_moon_day(k + i, tz), tz);
    loop {
        let last = arc;
        i += 1;
        arc = get_sun_longitude(get_new_moon_day(k + i, tz), tz);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

/// Convert Solar date (dd/mm/yyyy, GMT+7) to Vietnamese Lunar Date JSON
pub fn solar_to_lunar_json(dd: i32, mm: i32, yy: i32) -> String {
    let tz = 7.0;
    let day_number = jd_from_date(dd, mm, yy);
    let k = ((day_number as f64 - 2415021.076998695) / 29.530588853).floor() as i32;
    let mut month_start = get_new_moon_day(k + 1, tz);
    if month_start > day_number {
        month_start = get_new_moon_day(k, tz);
    }
    let mut a11 = get_lunar_month_11(yy, tz);
    let mut b11 = a11;
    let lunar_year = if a11 >= month_start {
        a11 = get_lunar_month_11(yy - 1, tz);
        yy
    } else {
        b11 = get_lunar_month_11(yy + 1, tz);
        yy + 1
    };
    let lunar_day = day_number - month_start + 1;
    let diff = ((month_start - a11) as f64 / 29.0).floor() as i32;
    let mut lunar_leap = false;
    let mut lunar_month = diff + 11;
    if b11 - a11 > 365 {
        let leap_off = get_leap_month_offset(a11, tz);
        if diff >= leap_off {
            lunar_month = diff + 10;
            if diff == leap_off {
                lunar_leap = true;
            }
        }
    }
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    let final_year = if lunar_month >= 11 && diff < 4 {
        lunar_year - 1
    } else {
        lunar_year
    };
    let can = CAN[((final_year + 6).rem_euclid(10)) as usize];
    let chi = CHI[((final_year + 8).rem_euclid(12)) as usize];
    let short_text = if lunar_day == 1 {
        format!("{}/{} ÂL", lunar_day, lunar_month)
    } else {
        format!("{}/{}", lunar_day, lunar_month)
    };
    json!({
        "day": lunar_day,
        "month": lunar_month,
        "year": final_year,
        "isLeap": lunar_leap,
        "shortText": short_text,
        "canChiYear": format!("{} {}", can, chi)
    })
    .to_string()
}
