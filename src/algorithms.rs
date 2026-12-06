//! Port of validator.js `src/lib/util/algorithms.js`: check-digit algorithms shared by the
//! validators. A character that is not an ASCII digit reads as NaN in JS, which makes every
//! check fail, so the functions here return `false` for it.

fn digits(s: &str) -> Option<Vec<u32>> {
    s.chars()
        .map(|c| c.to_digit(10).filter(|_| c.is_ascii()))
        .collect()
}

/// ISO 7064 (MOD 11, 10) over the digits of `s`, the check digit being `s[10]`.
pub(crate) fn iso7064_check(s: &str) -> bool {
    let units: Vec<u16> = s.encode_utf16().collect();
    let digit =
        |u: u16| char::from_u32(u32::from(u)).and_then(|c| c.to_digit(10).filter(|_| c.is_ascii()));
    let mut check = 10;
    for &u in units.iter().take(units.len().saturating_sub(1)) {
        let Some(x) = digit(u) else { return false };
        check = if (x + check) % 10 == 0 {
            (10 * 2) % 11
        } else {
            (((x + check) % 10) * 2) % 11
        };
    }
    let check = if check == 1 { 0 } else { 11 - check };
    units.get(10).and_then(|&u| digit(u)) == Some(check)
}

/// The Luhn (mod 10) check over the digits of `s`; an empty string passes, as in JS.
pub(crate) fn luhn_check(s: &str) -> bool {
    let Some(d) = digits(s) else { return false };
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &x)| {
            if i % 2 == 1 {
                let p = x * 2;
                if p > 9 { p / 10 + p % 10 } else { p }
            } else {
                x
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

/// `digits[i] * (base - i)` summed.
pub(crate) fn reverse_multiply_and_sum(digits: &[i64], base: i64) -> i64 {
    digits.iter().zip(0..).map(|(&d, i)| d * (base - i)).sum()
}

/// The Verhoeff check over the digits of `s`.
pub(crate) fn verhoeff_check(s: &str) -> bool {
    const D: [[usize; 10]; 10] = [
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
    const P: [[usize; 10]; 8] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
        [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
        [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
        [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
        [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
        [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
        [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
    ];
    let Some(d) = digits(s) else { return false };
    let checksum = d
        .iter()
        .rev()
        .enumerate()
        .fold(0, |c, (i, &x)| D[c][P[i % 8][x as usize]]);
    checksum == 0
}
