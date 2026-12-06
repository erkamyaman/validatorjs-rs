//! Port of validator.js `src/lib/isIBAN.js`.

use crate::js::{Re, re};

/// The countries [`is_iban`] has an IBAN format for, in validator.js's order (its `ibanLocales`).
pub const IBAN_LOCALES: &[&str] = &[
    "AD", "AE", "AL", "AT", "AZ", "BA", "BE", "BG", "BH", "BR", "BY", "CH", "CR", "CY", "CZ", "DE",
    "DK", "DO", "DZ", "EE", "EG", "ES", "FI", "FO", "FR", "GB", "GE", "GI", "GL", "GR", "GT", "HR",
    "HU", "IE", "IL", "IQ", "IR", "IS", "IT", "JO", "KW", "KZ", "LB", "LC", "LI", "LT", "LU", "LV",
    "MA", "MC", "MD", "ME", "MK", "MR", "MT", "MU", "MZ", "NL", "NO", "PK", "PL", "PS", "PT", "QA",
    "RO", "RS", "SA", "SC", "SE", "SI", "SK", "SM", "SV", "TL", "TN", "TR", "UA", "VA", "VG", "XK",
];

fn country_format(code: &str) -> Option<&'static Re> {
    Some(match code {
        "AD" => re!(r"^(AD[0-9]{2})\d{8}[A-Z0-9]{12}$"),
        "AE" => re!(r"^(AE[0-9]{2})\d{3}\d{16}$"),
        "AL" => re!(r"^(AL[0-9]{2})\d{8}[A-Z0-9]{16}$"),
        "AT" => re!(r"^(AT[0-9]{2})\d{16}$"),
        "AZ" => re!(r"^(AZ[0-9]{2})[A-Z0-9]{4}\d{20}$"),
        "BA" => re!(r"^(BA[0-9]{2})\d{16}$"),
        "BE" => re!(r"^(BE[0-9]{2})\d{12}$"),
        "BG" => re!(r"^(BG[0-9]{2})[A-Z]{4}\d{6}[A-Z0-9]{8}$"),
        "BH" => re!(r"^(BH[0-9]{2})[A-Z]{4}[A-Z0-9]{14}$"),
        "BR" => re!(r"^(BR[0-9]{2})\d{23}[A-Z]{1}[A-Z0-9]{1}$"),
        "BY" => re!(r"^(BY[0-9]{2})[A-Z0-9]{4}\d{20}$"),
        "CH" => re!(r"^(CH[0-9]{2})\d{5}[A-Z0-9]{12}$"),
        "CR" => re!(r"^(CR[0-9]{2})\d{18}$"),
        "CY" => re!(r"^(CY[0-9]{2})\d{8}[A-Z0-9]{16}$"),
        "CZ" => re!(r"^(CZ[0-9]{2})\d{20}$"),
        "DE" => re!(r"^(DE[0-9]{2})\d{18}$"),
        "DK" => re!(r"^(DK[0-9]{2})\d{14}$"),
        "DO" => re!(r"^(DO[0-9]{2})[A-Z]{4}\d{20}$"),
        "DZ" => re!(r"^(DZ\d{24})$"),
        "EE" => re!(r"^(EE[0-9]{2})\d{16}$"),
        "EG" => re!(r"^(EG[0-9]{2})\d{25}$"),
        "ES" => re!(r"^(ES[0-9]{2})\d{20}$"),
        "FI" => re!(r"^(FI[0-9]{2})\d{14}$"),
        "FO" => re!(r"^(FO[0-9]{2})\d{14}$"),
        "FR" => re!(r"^(FR[0-9]{2})\d{10}[A-Z0-9]{11}\d{2}$"),
        "GB" => re!(r"^(GB[0-9]{2})[A-Z]{4}\d{14}$"),
        "GE" => re!(r"^(GE[0-9]{2})[A-Z0-9]{2}\d{16}$"),
        "GI" => re!(r"^(GI[0-9]{2})[A-Z]{4}[A-Z0-9]{15}$"),
        "GL" => re!(r"^(GL[0-9]{2})\d{14}$"),
        "GR" => re!(r"^(GR[0-9]{2})\d{7}[A-Z0-9]{16}$"),
        "GT" => re!(r"^(GT[0-9]{2})[A-Z0-9]{4}[A-Z0-9]{20}$"),
        "HR" => re!(r"^(HR[0-9]{2})\d{17}$"),
        "HU" => re!(r"^(HU[0-9]{2})\d{24}$"),
        "IE" => re!(r"^(IE[0-9]{2})[A-Z]{4}\d{14}$"),
        "IL" => re!(r"^(IL[0-9]{2})\d{19}$"),
        "IQ" => re!(r"^(IQ[0-9]{2})[A-Z]{4}\d{15}$"),
        "IR" => re!(r"^(IR[0-9]{2})\d{22}$"),
        "IS" => re!(r"^(IS[0-9]{2})\d{22}$"),
        "IT" => re!(r"^(IT[0-9]{2})[A-Z]{1}\d{10}[A-Z0-9]{12}$"),
        "JO" => re!(r"^(JO[0-9]{2})[A-Z]{4}\d{22}$"),
        "KW" => re!(r"^(KW[0-9]{2})[A-Z]{4}[A-Z0-9]{22}$"),
        "KZ" => re!(r"^(KZ[0-9]{2})\d{3}[A-Z0-9]{13}$"),
        "LB" => re!(r"^(LB[0-9]{2})\d{4}[A-Z0-9]{20}$"),
        "LC" => re!(r"^(LC[0-9]{2})[A-Z]{4}[A-Z0-9]{24}$"),
        "LI" => re!(r"^(LI[0-9]{2})\d{5}[A-Z0-9]{12}$"),
        "LT" => re!(r"^(LT[0-9]{2})\d{16}$"),
        "LU" => re!(r"^(LU[0-9]{2})\d{3}[A-Z0-9]{13}$"),
        "LV" => re!(r"^(LV[0-9]{2})[A-Z]{4}[A-Z0-9]{13}$"),
        "MA" => re!(r"^(MA[0-9]{26})$"),
        "MC" => re!(r"^(MC[0-9]{2})\d{10}[A-Z0-9]{11}\d{2}$"),
        "MD" => re!(r"^(MD[0-9]{2})[A-Z0-9]{20}$"),
        "ME" => re!(r"^(ME[0-9]{2})\d{18}$"),
        "MK" => re!(r"^(MK[0-9]{2})\d{3}[A-Z0-9]{10}\d{2}$"),
        "MR" => re!(r"^(MR[0-9]{2})\d{23}$"),
        "MT" => re!(r"^(MT[0-9]{2})[A-Z]{4}\d{5}[A-Z0-9]{18}$"),
        "MU" => re!(r"^(MU[0-9]{2})[A-Z]{4}\d{19}[A-Z]{3}$"),
        "MZ" => re!(r"^(MZ[0-9]{2})\d{21}$"),
        "NL" => re!(r"^(NL[0-9]{2})[A-Z]{4}\d{10}$"),
        "NO" => re!(r"^(NO[0-9]{2})\d{11}$"),
        "PK" => re!(r"^(PK[0-9]{2})[A-Z0-9]{4}\d{16}$"),
        "PL" => re!(r"^(PL[0-9]{2})\d{24}$"),
        "PS" => re!(r"^(PS[0-9]{2})[A-Z]{4}[A-Z0-9]{21}$"),
        "PT" => re!(r"^(PT[0-9]{2})\d{21}$"),
        "QA" => re!(r"^(QA[0-9]{2})[A-Z]{4}[A-Z0-9]{21}$"),
        "RO" => re!(r"^(RO[0-9]{2})[A-Z]{4}[A-Z0-9]{16}$"),
        "RS" => re!(r"^(RS[0-9]{2})\d{18}$"),
        "SA" => re!(r"^(SA[0-9]{2})\d{2}[A-Z0-9]{18}$"),
        "SC" => re!(r"^(SC[0-9]{2})[A-Z]{4}\d{20}[A-Z]{3}$"),
        "SE" => re!(r"^(SE[0-9]{2})\d{20}$"),
        "SI" => re!(r"^(SI[0-9]{2})\d{15}$"),
        "SK" => re!(r"^(SK[0-9]{2})\d{20}$"),
        "SM" => re!(r"^(SM[0-9]{2})[A-Z]{1}\d{10}[A-Z0-9]{12}$"),
        "SV" => re!(r"^(SV[0-9]{2})[A-Z0-9]{4}\d{20}$"),
        "TL" => re!(r"^(TL[0-9]{2})\d{19}$"),
        "TN" => re!(r"^(TN[0-9]{2})\d{20}$"),
        "TR" => re!(r"^(TR[0-9]{2})\d{5}[A-Z0-9]{17}$"),
        "UA" => re!(r"^(UA[0-9]{2})\d{6}[A-Z0-9]{19}$"),
        "VA" => re!(r"^(VA[0-9]{2})\d{18}$"),
        "VG" => re!(r"^(VG[0-9]{2})[A-Z]{4}\d{16}$"),
        "XK" => re!(r"^(XK[0-9]{2})\d{16}$"),
        _ => return None,
    })
}

/// Options for [`is_iban`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IbanOptions {
    /// When set, only these countries are accepted, and a code that is not in
    /// [`IBAN_LOCALES`] makes every IBAN invalid. Default `None`.
    pub whitelist: Option<Vec<String>>,
    /// When set, these countries are rejected. Default `None`.
    pub blacklist: Option<Vec<String>>,
}

fn has_valid_format(s: &str, options: &IbanOptions) -> bool {
    let stripped = re!(r"[\s\-]+", "gi").replace(s, true, "").to_uppercase();
    let country: String = stripped.chars().take(2).collect();
    if let Some(whitelist) = &options.whitelist {
        if !whitelist
            .iter()
            .all(|code| IBAN_LOCALES.contains(&code.as_str()))
        {
            return false;
        }
        if !whitelist.contains(&country) {
            return false;
        }
    }
    if options
        .blacklist
        .as_ref()
        .is_some_and(|b| b.contains(&country))
    {
        return false;
    }
    country_format(&country).is_some_and(|re| re.test(&stripped))
}

fn has_valid_checksum(s: &str) -> bool {
    let stripped = re!(r"[^A-Z0-9]+", "gi").replace(s, true, "").to_uppercase();
    let (head, tail) = stripped.split_at(stripped.len().min(4));
    let mut digits = String::with_capacity(stripped.len() * 2);
    for c in tail.chars().chain(head.chars()) {
        match c {
            'A'..='Z' => {
                let n = c as u32 - 55;
                digits.push(char::from(b'0' + (n / 10) as u8));
                digits.push(char::from(b'0' + (n % 10) as u8));
            }
            _ => digits.push(c),
        }
    }
    let remainder = digits.as_bytes().chunks(7).fold(0u64, |acc, chunk| {
        let chunk = std::str::from_utf8(chunk).unwrap_or_default();
        let value = if !chunk.is_empty() && chunk.bytes().all(|b| b.is_ascii_digit()) {
            chunk.bytes().fold(acc, |v, b| v * 10 + u64::from(b - b'0'))
        } else {
            format!("{acc}{chunk}").parse::<u64>().unwrap_or(0)
        };
        value % 97
    });
    remainder == 1
}

/// Whether `s` is an IBAN: the country's format (spaces and hyphens ignored, any case) and a
/// valid mod-97 checksum.
///
/// ```
/// use validatorjs_rs::{is_iban, IbanOptions};
/// assert!(is_iban("GB82 WEST 1234 5698 7654 32", &IbanOptions::default()));
/// assert!(!is_iban("GB82 WEST 1234 5698 7654 33", &IbanOptions::default()));
/// let only_dk = IbanOptions { whitelist: Some(vec!["DK".into()]), ..Default::default() };
/// assert!(!is_iban("GB82WEST12345698765432", &only_dk));
/// ```
pub fn is_iban(s: &str, options: &IbanOptions) -> bool {
    has_valid_format(s, options) && has_valid_checksum(s)
}
