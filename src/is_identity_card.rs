//! Port of validator.js `src/lib/isIdentityCard.js`.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::Error;
use crate::is_int::{IntOptions, is_int};
use crate::js::{len16, re, trim};

const LOCALES: &[&str] = &[
    "PL", "ES", "FI", "IN", "IR", "IT", "NO", "TH", "LK", "he-IL", "ar-LY", "ar-TN", "zh-CN",
    "zh-HK", "zh-TW", "PK",
];

fn digit(b: u8) -> u32 {
    u32::from(b - b'0')
}

fn pl(s: &str) -> bool {
    if len16(s) != 11 || !is_int(s, &IntOptions::default()) {
        return false;
    }
    let b = s.as_bytes();
    // `Number("+")` and `Number("-")` are NaN, so a sign makes the sum NaN.
    if !b[0].is_ascii_digit() {
        return false;
    }
    let weights = [1, 3, 7, 9, 1, 3, 7, 9, 1, 3];
    let sum: u32 = (0..10).map(|i| digit(b[i]) * weights[i]).sum();
    let modulo = sum % 10;
    let last = digit(b[10]);
    (modulo == 0 && last == 0) || last == 10 - modulo
}

fn es(s: &str) -> bool {
    let sanitized = trim(s).to_uppercase();
    if !re!(r"^[0-9X-Z][0-9]{7}[TRWAGMYFPDXBNJZSQVHLCKE]$").test(&sanitized) {
        return false;
    }
    let control_digits = "TRWAGMYFPDXBNJZSQVHLCKE".as_bytes();
    let number = re!(r"[X,Y,Z]", "g").replace_with(&sanitized[..8], true, |m| {
        match m[0].as_deref() {
            Some("X") => "0",
            Some("Y") => "1",
            _ => "2",
        }
        .to_string()
    });
    let n: usize = number.parse().unwrap_or_default();
    sanitized.as_bytes()[8] == control_digits[n % 23]
}

fn fi(s: &str) -> bool {
    if len16(s) != 11 {
        return false;
    }
    if !re!(r"^\d{6}[\-A\+]\d{3}[0-9ABCDEFHJKLMNPRSTUVWXY]{1}$").test(s) {
        return false;
    }
    let check_digits = "0123456789ABCDEFHJKLMNPRSTUVWXY".as_bytes();
    let id: usize = s[..6].parse::<usize>().unwrap_or_default() * 1000
        + s[7..10].parse::<usize>().unwrap_or_default();
    check_digits[id % 31] == s.as_bytes()[10]
}

fn in_(s: &str) -> bool {
    let d = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
        [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
        [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
        [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
        [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
        [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
        [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
        [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
        [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
    ];
    let p = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
        [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
        [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
        [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
        [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
        [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
        [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
    ];
    let sanitized = trim(s);
    if !re!(r"^[1-9]\d{3}\s?\d{4}\s?\d{4}$").test(sanitized) {
        return false;
    }
    let digits = re!(r"\s", "g").replace(sanitized, true, "");
    let c = digits
        .bytes()
        .rev()
        .enumerate()
        .fold(0, |c, (i, b)| d[c][p[i % 8][b as usize - b'0' as usize]]);
    c == 0
}

fn ir(s: &str) -> bool {
    if !re!(r"^\d{10}$").test(s) {
        return false;
    }
    let b = s.as_bytes();
    if s[3..9].parse::<u32>().unwrap_or_default() == 0 {
        return false;
    }
    let last = digit(b[9]);
    let sum = (0..9).map(|i| digit(b[i]) * (10 - i as u32)).sum::<u32>() % 11;
    (sum < 2 && last == sum) || (sum >= 2 && last == 11 - sum)
}

fn it(s: &str) -> bool {
    if len16(s) != 9 || s == "CA00000AA" {
        return false;
    }
    re!(r"C[A-Z]\d{5}[A-Z]{2}", "is").test(s)
}

fn no(s: &str) -> bool {
    let sanitized = trim(s);
    // Any character but a digit is NaN in `Number(sanitized)` or in one of the digits, so the
    // check digits cannot match.
    if sanitized.len() != 11 || !sanitized.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if sanitized == "00000000000" {
        return false;
    }
    let f: Vec<u32> = sanitized.bytes().map(digit).collect();
    let k1 = (11
        - (3 * f[0]
            + 7 * f[1]
            + 6 * f[2]
            + f[3]
            + 8 * f[4]
            + 9 * f[5]
            + 4 * f[6]
            + 5 * f[7]
            + 2 * f[8])
            % 11)
        % 11;
    let k2 = (11
        - (5 * f[0]
            + 4 * f[1]
            + 3 * f[2]
            + 2 * f[3]
            + 7 * f[4]
            + 6 * f[5]
            + 5 * f[6]
            + 4 * f[7]
            + 3 * f[8]
            + 2 * k1)
            % 11)
        % 11;
    k1 == f[9] && k2 == f[10]
}

fn th(s: &str) -> bool {
    if !re!(r"^[1-8]\d{12}$").test(s) {
        return false;
    }
    let b = s.as_bytes();
    let sum: u32 = (0..12).map(|i| digit(b[i]) * (13 - i as u32)).sum();
    digit(b[12]) == (11 - sum % 11) % 10
}

fn lk(s: &str) -> bool {
    let old_nic = re!(r"^[1-9]\d{8}[vx]$", "i");
    let new_nic = re!(r"^[1-9]\d{11}$", "i");
    (len16(s) == 10 && old_nic.test(s)) || (len16(s) == 12 && new_nic.test(s))
}

fn he_il(s: &str) -> bool {
    let sanitized = trim(s);
    if !re!(r"^\d{9}$").test(sanitized) {
        return false;
    }
    let sum: u32 = sanitized
        .bytes()
        .enumerate()
        .map(|(i, b)| {
            let n = digit(b) * (i as u32 % 2 + 1);
            if n > 9 { n - 9 } else { n }
        })
        .sum();
    sum.is_multiple_of(10)
}

fn ar_ly(s: &str) -> bool {
    re!(r"^(1|2)\d{11}$").test(trim(s))
}

fn ar_tn(s: &str) -> bool {
    re!(r"^\d{8}$").test(trim(s))
}

/// Today's date (UTC) as year, month and day.
fn today() -> (u32, u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year as u32, month as u32, day as u32)
}

/// `new Date(yyyy, mm - 1, dd)` is not in the future and reads back as the same date.
fn birthday_ok(code: &str) -> bool {
    let (Ok(year), Ok(month), Ok(day)) = (
        code[..4].parse::<u32>(),
        code[4..6].parse::<u32>(),
        code[6..].parse::<u32>(),
    ) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=12).contains(&month) && (1..=days).contains(&day) && (year, month, day) <= today()
}

fn zh_cn(s: &str) -> bool {
    const PROVINCES_AND_CITIES: [&str; 35] = [
        "11", "12", "13", "14", "15", "21", "22", "23", "31", "32", "33", "34", "35", "36", "37",
        "41", "42", "43", "44", "45", "46", "50", "51", "52", "53", "54", "61", "62", "63", "64",
        "65", "71", "81", "82", "91",
    ];
    let powers = [7, 9, 10, 5, 8, 4, 2, 1, 6, 3, 7, 9, 10, 5, 8, 4, 2];
    let parity_bit = ["1", "0", "X", "9", "8", "7", "6", "5", "4", "3", "2"];
    let address_ok = |id: &str| PROVINCES_AND_CITIES.contains(&&id[..2]);
    if !re!(r"^\d{15}|(\d{17}(\d|x|X))$").test(s) {
        return false;
    }
    if len16(s) == 15 {
        return re!(r"^[1-9]\d{7}((0[1-9])|(1[0-2]))((0[1-9])|([1-2][0-9])|(3[0-1]))\d{3}$")
            .test(s)
            && address_ok(s)
            && birthday_ok(&format!("19{}", &s[6..12]));
    }
    if !re!(
        r"^[1-9]\d{5}[1-9]\d{3}((0[1-9])|(1[0-2]))((0[1-9])|([1-2][0-9])|(3[0-1]))\d{3}(\d|x|X)$"
    )
    .test(s)
        || !address_ok(s)
        || !birthday_ok(&s[6..14])
    {
        return false;
    }
    let b = s.as_bytes();
    let power: u32 = (0..17).map(|i| digit(b[i]) * powers[i]).sum();
    parity_bit[(power % 11) as usize] == s[17..].to_uppercase()
}

fn zh_hk(s: &str) -> bool {
    let upper = trim(s).to_uppercase();
    if !re!(r"^[A-Z]{1,2}[0-9]{6}((\([0-9A]\))|(\[[0-9A]\])|([0-9A]))$").test(&upper) {
        return false;
    }
    let mut id = re!(r"\[|\]|\(|\)", "g").replace(&upper, true, "");
    if id.len() == 8 {
        id.insert(0, '3');
    }
    let b = id.as_bytes();
    let sum: u32 = (0..=7)
        .map(|i| {
            let value = if b[i].is_ascii_digit() {
                digit(b[i])
            } else {
                (u32::from(b[i]) - 55) % 11
            };
            value * (9 - i as u32)
        })
        .sum::<u32>()
        % 11;
    let expected = match sum {
        0 => "0".to_string(),
        1 => "A".to_string(),
        v => (11 - v).to_string(),
    };
    id[id.len() - 1..] == expected
}

fn zh_tw(s: &str) -> bool {
    let sanitized = trim(s).to_uppercase();
    if !re!(r"^[A-Z][0-9]{9}$").test(&sanitized) {
        return false;
    }
    let alphabet_codes = [
        10, 11, 12, 13, 14, 15, 16, 17, 34, 18, 19, 20, 21, 22, 35, 23, 24, 25, 26, 27, 28, 29, 32,
        30, 31, 33,
    ];
    let b = sanitized.as_bytes();
    let code = alphabet_codes[usize::from(b[0] - b'A')];
    let sum =
        (code % 10) * 9 + code / 10 + (1..9).map(|i| digit(b[i]) * (9 - i as u32)).sum::<u32>();
    (10 - sum % 10 + 10 - digit(b[9])).is_multiple_of(10)
}

fn pk(s: &str) -> bool {
    re!(r"^[1-7][0-9]{4}-[0-9]{7}-[1-9]$").test(trim(s))
}

fn check(locale: &str, s: &str) -> Option<bool> {
    Some(match locale {
        "PL" => pl(s),
        "ES" => es(s),
        "FI" => fi(s),
        "IN" => in_(s),
        "IR" => ir(s),
        "IT" => it(s),
        "NO" => no(s),
        "TH" => th(s),
        "LK" => lk(s),
        "he-IL" => he_il(s),
        "ar-LY" => ar_ly(s),
        "ar-TN" => ar_tn(s),
        "zh-CN" => zh_cn(s),
        "zh-HK" => zh_hk(s),
        "zh-TW" => zh_tw(s),
        "PK" => pk(s),
        _ => return None,
    })
}

/// Whether `s` is a national identity card number of `locale` (`PL`, `ES`, `FI`, `IN`, `IR`,
/// `IT`, `NO`, `TH`, `LK`, `he-IL`, `ar-LY`, `ar-TN`, `zh-CN`, `zh-HK`, `zh-TW`, `PK`), or of any
/// of them for `"any"`. Check digits are verified where the country has them; a `zh-CN` number
/// must hold a real birth date that is not in the future.
///
/// # Errors
///
/// [`Error::InvalidLocale`] for any other locale.
///
/// ```
/// use validatorjs_rs::is_identity_card;
/// assert_eq!(is_identity_card("99999999R", "ES"), Ok(true));
/// assert_eq!(is_identity_card("99999999A", "ES"), Ok(false));
/// assert_eq!(is_identity_card("99999999R", "any"), Ok(true));
/// assert!(is_identity_card("99999999R", "xx").is_err());
/// ```
pub fn is_identity_card(s: &str, locale: &str) -> Result<bool, Error> {
    if let Some(ok) = check(locale, s) {
        return Ok(ok);
    }
    if locale == "any" {
        return Ok(LOCALES.iter().any(|l| check(l, s) == Some(true)));
    }
    Err(Error::InvalidLocale(locale.to_string()))
}
