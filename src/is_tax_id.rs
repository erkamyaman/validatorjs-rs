//! Port of validator.js `src/lib/isTaxID.js`.
//!
//! Each locale has a format regex and, for most, a check function. The check functions only
//! run on strings their format accepted, so they read ASCII digits and letters by byte.

use crate::Error;
use crate::algorithms::{iso7064_check, luhn_check, reverse_multiply_and_sum, verhoeff_check};
use crate::is_date::{current_year, is_date_in};
use crate::js::{Re, re};

fn digit(b: u8) -> i64 {
    i64::from(b) - i64::from(b'0')
}

fn digits(s: &str) -> Vec<i64> {
    s.bytes().map(digit).collect()
}

/// `parseInt(s, 10)` of a string of ASCII digits.
fn int(s: &str) -> i64 {
    s.bytes().fold(0, |acc, b| acc * 10 + digit(b))
}

/// `parseInt(c, 10)` of one character: `None` (NaN) unless it is a digit.
fn int_char(b: u8) -> Option<i64> {
    b.is_ascii_digit().then(|| digit(b))
}

/// `n < 10 ? `0${n}` : n`.
fn pad(n: i64) -> String {
    if n < 10 {
        format!("0{n}")
    } else {
        n.to_string()
    }
}

fn bg_bg(tin: &str) -> bool {
    let mut month = int(&tin[2..4]);
    let century = if month > 40 {
        month -= 40;
        "20"
    } else if month > 20 {
        month -= 20;
        "18"
    } else {
        "19"
    };
    let date = format!("{century}{}/{}/{}", &tin[..2], pad(month), &tin[4..6]);
    if !is_date_in(&date, "YYYY/MM/DD") {
        return false;
    }
    let d = digits(tin);
    let checksum: i64 = [2, 4, 8, 5, 10, 9, 7, 3, 6]
        .iter()
        .zip(&d)
        .map(|(m, x)| m * x)
        .sum();
    let checksum = if checksum % 11 == 10 {
        0
    } else {
        checksum % 11
    };
    checksum == d[9]
}

fn en_ca(tin: &str) -> bool {
    let total: i64 = digits(tin)
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            if i % 2 == 1 {
                x * 2 / 10 + x * 2 % 10
            } else {
                x
            }
        })
        .sum();
    total % 10 == 0
}

fn cs_cz(tin: &str) -> bool {
    let tin = re!(r"\W").replace(tin, false, "");
    let yy = int(&tin[..2]);
    let full_year = if tin.len() == 10 {
        if yy < 54 { 2000 + yy } else { 1900 + yy }
    } else {
        if &tin[6..] == "000" || yy >= 54 {
            return false;
        }
        1900 + yy
    };
    let mut month = int(&tin[2..4]);
    if month > 50 {
        month -= 50;
    }
    if month > 20 {
        if full_year < 2004 {
            return false;
        }
        month -= 20;
    }
    if !is_date_in(
        &format!("{full_year}/{}/{}", pad(month), &tin[4..6]),
        "YYYY/MM/DD",
    ) {
        return false;
    }
    if tin.len() == 10 && int(&tin) % 11 != 0 {
        let check = int(&tin[..9]) % 11;
        return full_year < 1986 && check == 10 && int(&tin[9..]) == 0;
    }
    true
}

fn de_de(tin: &str) -> bool {
    let d = digits(tin);
    let body = &d[..d.len() - 1];
    let occurrences: Vec<Vec<usize>> = body
        .iter()
        .map(|x| {
            (0..body.len())
                .filter(|&j| body[j] == *x)
                .collect::<Vec<_>>()
        })
        .filter(|o| o.len() > 1)
        .collect();
    if occurrences.len() != 2 && occurrences.len() != 3 {
        return false;
    }
    if occurrences[0].len() == 3 {
        let t = &occurrences[0];
        let recurrent = t.windows(2).filter(|w| w[0] + 1 == w[1]).count();
        if recurrent == 2 {
            return false;
        }
    }
    iso7064_check(tin)
}

fn dk_dk(tin: &str) -> bool {
    let tin = re!(r"\W").replace(tin, false, "");
    let yy = int(&tin[4..6]);
    let year = match tin.as_bytes()[6] {
        b'0'..=b'3' => 1900 + yy,
        b'4' | b'9' => {
            if yy < 37 {
                2000 + yy
            } else {
                1900 + yy
            }
        }
        _ if yy < 37 => 2000 + yy,
        _ if yy > 58 => 1800 + yy,
        _ => return false,
    };
    if !is_date_in(
        &format!("{year}/{}/{}", &tin[2..4], &tin[..2]),
        "YYYY/MM/DD",
    ) {
        return false;
    }
    let d = digits(&tin);
    let mut checksum = 0;
    let mut weight = 4;
    for &x in &d[..9] {
        checksum += x * weight;
        weight -= 1;
        if weight == 1 {
            weight = 7;
        }
    }
    checksum %= 11;
    match checksum {
        1 => false,
        0 => d[9] == 0,
        c => d[9] == 11 - c,
    }
}

fn el_cy(tin: &str) -> bool {
    let d = digits(&tin[..8]);
    let mut checksum: i64 = d.iter().skip(1).step_by(2).sum();
    for &x in d.iter().step_by(2) {
        checksum += if x < 2 {
            1 - x
        } else {
            2 * (x - 2) + 5 + if x > 4 { 2 } else { 0 }
        };
    }
    i64::from(tin.as_bytes()[8]) == checksum % 26 + 65
}

fn el_gr(tin: &str) -> bool {
    let d = digits(tin);
    let checksum: i64 = (0..8).map(|i| d[i] * (1 << (8 - i))).sum();
    checksum % 11 % 10 == d[8]
}

fn en_ie(tin: &str) -> bool {
    let b = tin.as_bytes();
    let mut checksum = reverse_multiply_and_sum(&digits(&tin[..7]), 8);
    if b.len() == 9 && b[8] != b'W' {
        checksum += (i64::from(b[8]) - 64) * 9;
    }
    checksum %= 23;
    let expected = if checksum == 0 {
        b'W'
    } else {
        (64 + checksum) as u8
    };
    b[7].to_ascii_uppercase() == expected
}

fn en_us(tin: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "10", "12", "60", "67", "50", "53", "01", "02", "03", "04", "05", "06", "11", "13", "14",
        "16", "21", "22", "23", "25", "34", "51", "52", "54", "55", "56", "57", "58", "59", "65",
        "30", "32", "35", "36", "37", "38", "61", "15", "24", "20", "26", "27", "45", "46", "47",
        "40", "44", "94", "95", "80", "90", "33", "39", "41", "42", "43", "46", "48", "62", "63",
        "64", "66", "68", "71", "72", "73", "74", "75", "76", "77", "81", "82", "83", "84", "85",
        "86", "87", "88", "91", "92", "93", "98", "99", "31",
    ];
    PREFIXES.contains(&&tin[..2])
}

fn es_ar(tin: &str) -> bool {
    // The format is not anchored; past 11 characters `digits[9 - i]` reads `undefined` (NaN).
    if tin.len() != 11 {
        return false;
    }
    let d = digits(tin);
    let accum: i64 = (0..10).map(|i| d[9 - i] * (2 + (i as i64 % 6))).sum();
    let verif = match 11 - accum % 11 {
        11 => 0,
        10 => 9,
        v => v,
    };
    d[10] == verif
}

fn es_es(tin: &str) -> bool {
    let mut chars = tin.to_ascii_uppercase().into_bytes();
    if int_char(chars[0]).is_none() && chars.len() > 1 {
        chars[0] = match chars[0] {
            b'Y' => b'1',
            b'Z' => b'2',
            _ => b'0',
        };
    } else {
        while chars.len() < 9 {
            chars.insert(0, b'0');
        }
    }
    const LOOKUP: &[u8] = b"TRWAGMYFPDXBNJZSQVHLCKE";
    let checksum = chars[..8].iter().fold(0, |acc, &b| acc * 10 + digit(b)) % 23;
    chars[8] == LOOKUP[checksum as usize]
}

fn et_ee(tin: &str) -> bool {
    let century = match tin.as_bytes()[0] {
        b'1' | b'2' => "18",
        b'3' | b'4' => "19",
        _ => "20",
    };
    let date = format!("{century}{}/{}/{}", &tin[1..3], &tin[3..5], &tin[5..7]);
    if !is_date_in(&date, "YYYY/MM/DD") {
        return false;
    }
    let d = digits(tin);
    let weighted = |start: i64| -> i64 {
        let mut weight = start;
        let mut checksum = 0;
        for &x in &d[..10] {
            checksum += x * weight;
            weight += 1;
            if weight == 10 {
                weight = 1;
            }
        }
        checksum
    };
    let mut checksum = weighted(1);
    if checksum % 11 == 10 {
        checksum = weighted(3);
        if checksum % 11 == 10 {
            return d[10] == 0;
        }
    }
    checksum % 11 == d[10]
}

fn fi_fi(tin: &str) -> bool {
    let century = match tin.as_bytes()[6] {
        b'+' => "18",
        b'-' => "19",
        _ => "20",
    };
    let date = format!("{century}{}/{}/{}", &tin[4..6], &tin[2..4], &tin[..2]);
    if !is_date_in(&date, "YYYY/MM/DD") {
        return false;
    }
    let checksum = int(&format!("{}{}", &tin[..6], &tin[7..10])) % 31;
    let last = tin.as_bytes()[10];
    if checksum < 10 {
        return int_char(last) == Some(checksum);
    }
    b"ABCDEFHJKLMNPRSTUVWXY"[(checksum - 10) as usize] == last
}

fn fr_be(tin: &str) -> bool {
    if (&tin[2..4] != "00" || &tin[4..6] != "00")
        && !is_date_in(
            &format!("{}/{}/{}", &tin[..2], &tin[2..4], &tin[4..6]),
            "YY/MM/DD",
        )
    {
        return false;
    }
    let check = int(&tin[9..11]);
    97 - int(&tin[..9]) % 97 == check || 97 - int(&format!("2{}", &tin[..9])) % 97 == check
}

fn fr_fr(tin: &str) -> bool {
    let tin: String = tin.chars().filter(|&c| !crate::js::is_space(c)).collect();
    int(&tin[..10]) % 511 == int(&tin[10..13])
}

fn fr_lu(tin: &str) -> bool {
    let date = format!("{}/{}/{}", &tin[..4], &tin[4..6], &tin[6..8]);
    is_date_in(&date, "YYYY/MM/DD")
        && luhn_check(&tin[..12])
        && verhoeff_check(&format!("{}{}", &tin[..11], &tin[12..13]))
}

fn hu_hu(tin: &str) -> bool {
    let d = digits(tin);
    let checksum: i64 = 8 + (1..9).map(|i| d[i] * (i as i64 + 1)).sum::<i64>();
    checksum % 11 == d[9]
}

fn it_it_name(name: &[u8]) -> bool {
    let vowel = |c: u8| b"AEIOU".contains(&c);
    let mut vowel_flag = false;
    let mut x_flag = false;
    for (i, &c) in name.iter().enumerate() {
        if !vowel_flag && vowel(c) {
            vowel_flag = true;
        } else if !x_flag && vowel_flag && c == b'X' {
            x_flag = true;
        } else if i > 0 {
            if vowel_flag && !x_flag && !vowel(c) {
                return false;
            }
            if x_flag && c != b'X' {
                return false;
            }
        }
    }
    true
}

fn it_it(tin: &str) -> bool {
    let mut chars = tin.to_ascii_uppercase().into_bytes();
    if !it_it_name(&chars[..3]) || !it_it_name(&chars[3..6]) {
        return false;
    }
    for i in [6, 7, 9, 10, 12, 13, 14] {
        if let Some(p) = b"LMNPQRSTUV".iter().position(|&c| c == chars[i]) {
            chars[i] = b'0' + p as u8;
        }
    }
    let month = match chars[8] {
        b'A' => "01",
        b'B' => "02",
        b'C' => "03",
        b'D' => "04",
        b'E' => "05",
        b'H' => "06",
        b'L' => "07",
        b'M' => "08",
        b'P' => "09",
        b'R' => "10",
        b'S' => "11",
        _ => "12",
    };
    let mut day = digit(chars[9]) * 10 + digit(chars[10]);
    if day > 40 {
        day -= 40;
    }
    let date = format!(
        "{}{}/{month}/{}",
        chars[6] as char,
        chars[7] as char,
        pad(day)
    );
    if !is_date_in(&date, "YY/MM/DD") {
        return false;
    }
    let mut checksum: i64 = chars[..15]
        .iter()
        .skip(1)
        .step_by(2)
        .map(|&c| int_char(c).unwrap_or(i64::from(c) - 65))
        .sum();
    const ODD: [i64; 26] = [
        1, 0, 5, 7, 9, 13, 15, 17, 19, 21, 2, 4, 18, 20, 11, 3, 6, 8, 12, 14, 16, 10, 22, 25, 24,
        23,
    ];
    for &c in chars[..15].iter().step_by(2) {
        checksum += match c {
            b'A'..=b'Z' => ODD[usize::from(c - b'A')],
            b'0' => 1,
            b'1' => 0,
            _ => {
                let m = digit(c);
                2 * m + 1 + if m > 4 { 2 } else { 0 }
            }
        };
    }
    i64::from(chars[15]) == 65 + checksum % 26
}

fn lv_lv(tin: &str) -> bool {
    let tin = re!(r"\W").replace(tin, false, "");
    let day = &tin[..2];
    if day == "32" {
        return true;
    }
    if &tin[2..4] != "00" {
        let century = match tin.as_bytes()[6] {
            b'0' => "18",
            b'1' => "19",
            _ => "20",
        };
        let date = format!("{century}{}/{}/{day}", &tin[4..6], &tin[2..4]);
        if !is_date_in(&date, "YYYY/MM/DD") {
            return false;
        }
    }
    let d = digits(&tin);
    let checksum = 1101
        - [1, 6, 3, 7, 9, 10, 5, 8, 4, 2]
            .iter()
            .zip(&d)
            .map(|(m, x)| m * x)
            .sum::<i64>();
    d[10] == checksum % 11
}

fn mt_mt(tin: &str) -> bool {
    if tin.len() == 9 {
        return true;
    }
    let mut chars = tin.to_ascii_uppercase();
    while chars.len() < 8 {
        chars.insert(0, '0');
    }
    // `switch (tin[7])` reads the unpadded input, so only an 8-character one has a letter there.
    match tin.as_bytes().get(7) {
        Some(b'A' | b'P') => digit(chars.as_bytes()[6]) != 0,
        _ => {
            let first = int(&chars[..5]);
            first <= 32000 && first != int(&chars[5..7])
        }
    }
}

fn nl_nl(tin: &str) -> bool {
    let d = digits(tin);
    reverse_multiply_and_sum(&d[..8], 9) % 11 == d[8]
}

fn pl_pl(tin: &str) -> bool {
    let d = digits(tin);
    if d.len() == 10 {
        let checksum: i64 = [6, 5, 7, 2, 3, 4, 5, 6, 7]
            .iter()
            .zip(&d)
            .map(|(m, x)| m * x)
            .sum::<i64>()
            % 11;
        return checksum != 10 && checksum == d[9];
    }
    let mut month = int(&tin[2..4]);
    let century = match month {
        81.. => {
            month -= 80;
            "18"
        }
        61.. => {
            month -= 60;
            "22"
        }
        41.. => {
            month -= 40;
            "21"
        }
        21.. => {
            month -= 20;
            "20"
        }
        _ => "19",
    };
    let date = format!("{century}{}/{}/{}", &tin[..2], pad(month), &tin[4..6]);
    if !is_date_in(&date, "YYYY/MM/DD") {
        return false;
    }
    let mut checksum = 0;
    let mut multiplier = 1;
    for &x in &d[..d.len() - 1] {
        checksum += (x * multiplier) % 10;
        multiplier += 2;
        if multiplier > 10 {
            multiplier = 1;
        } else if multiplier == 5 {
            multiplier += 2;
        }
    }
    10 - checksum % 10 == d[10]
}

fn pt_br_cnpj(cnpj: &str) -> bool {
    let upper = cnpj.to_ascii_uppercase();
    if re!(r"^(.)\1+$").test(&upper) {
        return false;
    }
    let values: Vec<i64> = upper.bytes().take(12).map(|b| i64::from(b) - 48).collect();
    let check_digits = &cnpj.as_bytes()[12..];
    let weighted = |start: i64| -> i64 {
        let mut weight = start;
        let mut sum = 0;
        for &v in &values {
            sum += v * weight;
            weight = if weight == 2 { 9 } else { weight - 1 };
        }
        sum
    };
    let dv = |sum: i64| if sum % 11 < 2 { 0 } else { 11 - sum % 11 };
    let first = dv(weighted(5));
    if Some(first) != check_digits.first().and_then(|&b| int_char(b)) {
        return false;
    }
    Some(dv(weighted(6) + first * 2)) == check_digits.get(1).and_then(|&b| int_char(b))
}

fn pt_br(tin: &str) -> bool {
    let tin = re!(r"[.\-/]", "g").replace(tin, true, "");
    if tin.len() != 11 {
        return pt_br_cnpj(&tin);
    }
    if tin.bytes().all(|b| b == tin.as_bytes()[0]) {
        return false;
    }
    let d = digits(&tin);
    let check = |n: usize| {
        let sum: i64 = (0..n).map(|i| d[i] * (n as i64 + 1 - i as i64)).sum();
        let r = sum * 10 % 11;
        (if r == 10 { 0 } else { r }) == d[n]
    };
    check(9) && check(10)
}

fn pt_pt(tin: &str) -> bool {
    let d = digits(tin);
    let checksum = 11 - reverse_multiply_and_sum(&d[..8], 9) % 11;
    if checksum > 9 {
        d[8] == 0
    } else {
        checksum == d[8]
    }
}

fn ro_ro(tin: &str) -> bool {
    if &tin[..4] == "9000" {
        return true;
    }
    let century = match tin.as_bytes()[0] {
        b'1' | b'2' => "19",
        b'3' | b'4' => "18",
        b'5' | b'6' => "20",
        _ => "",
    };
    let date = format!("{century}{}/{}/{}", &tin[1..3], &tin[3..5], &tin[5..7]);
    let format = if date.len() == 8 {
        "YY/MM/DD"
    } else {
        "YYYY/MM/DD"
    };
    if !is_date_in(&date, format) {
        return false;
    }
    let d = digits(tin);
    let checksum: i64 = [2, 7, 9, 1, 4, 6, 3, 5, 8, 2, 7, 9]
        .iter()
        .zip(&d)
        .map(|(m, x)| m * x)
        .sum();
    if checksum % 11 == 10 {
        d[12] == 1
    } else {
        d[12] == checksum % 11
    }
}

fn sk_sk(tin: &str) -> bool {
    if tin.len() != 9 {
        return true;
    }
    let yy = int(&tin[..2]);
    if &tin[6..] == "000" || yy > 53 {
        return false;
    }
    let mut month = int(&tin[2..4]);
    if month > 50 {
        month -= 50;
    }
    is_date_in(
        &format!("{}/{}/{}", 1900 + yy, pad(month), &tin[4..6]),
        "YYYY/MM/DD",
    )
}

fn sl_si(tin: &str) -> bool {
    let d = digits(tin);
    let checksum = 11 - reverse_multiply_and_sum(&d[..7], 8) % 11;
    if checksum == 10 {
        d[7] == 0
    } else {
        checksum == d[7]
    }
}

fn sv_se(tin: &str) -> bool {
    let short = if tin.len() > 11 { &tin[2..] } else { tin };
    let month = &short[2..4];
    let mut day = int(&short[4..6]);
    let full_year = if tin.len() > 11 {
        tin[..4].to_string()
    } else if tin.len() == 11 && day < 60 {
        let yy = &tin[..2];
        let current = current_year();
        let century = current / 100;
        if tin.as_bytes()[6] == b'-' {
            if int(&format!("{century}{yy}")) > current {
                format!("{}{yy}", century - 1)
            } else {
                format!("{century}{yy}")
            }
        } else {
            let year = format!("{}{yy}", century - 1);
            if current - int(&year) < 100 {
                return false;
            }
            year
        }
    } else {
        tin[..2].to_string()
    };
    if day > 60 {
        day -= 60;
    }
    let date = format!("{full_year}/{month}/{}", pad(day));
    let format = if date.len() == 8 {
        "YY/MM/DD"
    } else {
        "YYYY/MM/DD"
    };
    is_date_in(&date, format) && luhn_check(&re!(r"\W").replace(tin, false, ""))
}

fn uk_ua(tin: &str) -> bool {
    let d = digits(tin);
    let checksum: i64 = [-1, 5, 7, 9, 4, 6, 10, 5, 7]
        .iter()
        .zip(&d)
        .map(|(m, x)| m * x)
        .sum();
    // JS `%` keeps the dividend's sign, as Rust's does.
    if checksum % 11 == 10 {
        d[9] == 0
    } else {
        d[9] == checksum % 11
    }
}

fn format(locale: &str) -> Option<&'static Re> {
    Some(match locale {
        "bg-BG" => re!(r"^\d{10}$"),
        "cs-CZ" | "sk-SK" => re!(r"^\d{6}\/{0,1}\d{3,4}$"),
        "de-AT" => re!(r"^\d{9}$"),
        "de-DE" => re!(r"^[1-9]\d{10}$"),
        "dk-DK" => re!(r"^\d{6}-{0,1}\d{4}$"),
        "el-CY" => re!(r"^[09]\d{7}[A-Z]$"),
        "el-GR" => re!(r"^([0-4]|[7-9])\d{8}$"),
        "en-CA" | "fr-CA" => re!(r"^\d{9}$"),
        "en-GB" => re!(
            r"^\d{10}$|^(?!GB|NK|TN|ZZ)(?![DFIQUV])[A-Z](?![DFIQUVO])[A-Z]\d{6}[ABCD ]$",
            "i"
        ),
        "en-IE" => re!(r"^\d{7}[A-W][A-IW]{0,1}$", "i"),
        "en-US" => re!(r"^\d{2}[- ]{0,1}\d{7}$"),
        "es-AR" => re!(r"(20|23|24|27|30|33|34)[0-9]{8}[0-9]"),
        "es-ES" => re!(r"^(\d{0,8}|[XYZKLM]\d{7})[A-HJ-NP-TV-Z]$", "i"),
        "et-EE" | "lt-LT" => re!(r"^[1-6]\d{6}(00[1-9]|0[1-9][0-9]|[1-6][0-9]{2}|70[0-9]|710)\d$"),
        "fi-FI" => re!(r"^\d{6}[-+A]\d{3}[0-9A-FHJ-NPR-Y]$", "i"),
        "fr-BE" | "nl-BE" => re!(r"^\d{11}$"),
        "fr-FR" => re!(r"^[0-3]\d{12}$|^[0-3]\d\s\d{2}(\s\d{3}){3}$"),
        "fr-LU" | "lb-LU" => re!(r"^\d{13}$"),
        "hr-HR" => re!(r"^\d{11}$"),
        "hu-HU" => re!(r"^8\d{9}$"),
        "it-IT" => re!(
            r"^[A-Z]{6}[L-NP-V0-9]{2}[A-EHLMPRST][L-NP-V0-9]{2}[A-ILMZ][L-NP-V0-9]{3}[A-Z]$",
            "i"
        ),
        "lv-LV" => re!(r"^\d{6}-{0,1}\d{5}$"),
        "mt-MT" => re!(r"^\d{3,7}[APMGLHBZ]$|^([1-8])\1\d{7}$", "i"),
        "nl-NL" => re!(r"^\d{9}$"),
        "pl-PL" => re!(r"^\d{10,11}$"),
        "pt-BR" => re!(
            r"(?:^\d{3}\.\d{3}\.\d{3}-\d{2}$)|(?:^\d{11}$)|(?:^[A-Z0-9]{12}\d{2}$)",
            "i"
        ),
        "pt-PT" => re!(r"^\d{9}$"),
        "ro-RO" => re!(r"^\d{13}$"),
        "sl-SI" => re!(r"^[1-9]\d{7}$"),
        "sv-SE" => re!(r"^(\d{6}[-+]{0,1}\d{4}|(18|19|20)\d{6}[-+]{0,1}\d{4})$"),
        "uk-UA" => re!(r"^\d{10}$"),
        _ => return None,
    })
}

fn check(locale: &str) -> Option<fn(&str) -> bool> {
    Some(match locale {
        "bg-BG" => bg_bg,
        "cs-CZ" => cs_cz,
        "de-AT" => luhn_check,
        "de-DE" => de_de,
        "dk-DK" => dk_dk,
        "el-CY" => el_cy,
        "el-GR" => el_gr,
        "en-CA" | "fr-CA" => en_ca,
        "en-IE" => en_ie,
        "en-US" => en_us,
        "es-AR" => es_ar,
        "es-ES" => es_es,
        "et-EE" | "lt-LT" => et_ee,
        "fi-FI" => fi_fi,
        "fr-BE" | "nl-BE" => fr_be,
        "fr-FR" => fr_fr,
        "fr-LU" | "lb-LU" => fr_lu,
        "hr-HR" => iso7064_check,
        "hu-HU" => hu_hu,
        "it-IT" => it_it,
        "lv-LV" => lv_lv,
        "mt-MT" => mt_mt,
        "nl-NL" => nl_nl,
        "pl-PL" => pl_pl,
        "pt-BR" => pt_br,
        "pt-PT" => pt_pt,
        "ro-RO" => ro_ro,
        "sk-SK" => sk_sk,
        "sl-SI" => sl_si,
        "sv-SE" => sv_se,
        "uk-UA" => uk_ua,
        _ => return None,
    })
}

/// Whether `s` is a tax identification number for `locale` (validator.js's default is
/// `en-US`): the format, and for most locales a check digit and the birth date it encodes.
/// Locales: bg-BG, cs-CZ, de-AT, de-DE, dk-DK, el-CY, el-GR, en-CA, en-GB, en-IE, en-US, es-AR,
/// es-ES, et-EE, fi-FI, fr-BE, fr-CA, fr-FR, fr-LU, hr-HR, hu-HU, it-IT, lb-LU, lt-LT, lv-LV,
/// mt-MT, nl-BE, nl-NL, pl-PL, pt-BR, pt-PT, ro-RO, sk-SK, sl-SI, sv-SE, uk-UA; any other is an
/// error.
///
/// ```
/// use validatorjs_rs::is_tax_id;
/// assert_eq!(is_tax_id("01-1234567", "en-US"), Ok(true));
/// assert_eq!(is_tax_id("7501010010", "bg-BG"), Ok(true));
/// assert_eq!(is_tax_id("7501010011", "bg-BG"), Ok(false));
/// assert!(is_tax_id("1", "xx-XX").is_err());
/// ```
pub fn is_tax_id(s: &str, locale: &str) -> Result<bool, Error> {
    let Some(format) = format(locale) else {
        return Err(Error::InvalidLocale(locale.to_string()));
    };
    let tin = match locale {
        "de-AT" | "fr-BE" | "nl-BE" => {
            re!(r"[-\\\/!@#$%\^&\*\(\)\+\=\[\]]+", "g").replace(s, true, "")
        }
        "de-DE" => re!(r"[\/\\]", "g").replace(s, true, ""),
        _ => s.to_string(),
    };
    // regress lets `ſ` and `K` (Kelvin) match `s`/`k` under `/i`; V8 does not, and these
    // formats have only ASCII atoms.
    let ignore_case = matches!(
        locale,
        "en-GB" | "en-IE" | "es-ES" | "fi-FI" | "it-IT" | "mt-MT" | "pt-BR"
    );
    if !format.test(&tin) || (ignore_case && !tin.is_ascii()) {
        return Ok(false);
    }
    Ok(check(locale).is_none_or(|check| check(&tin)))
}
