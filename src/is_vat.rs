//! Port of validator.js `src/lib/isVAT.js`.

use crate::error::Error;
use crate::js::re;

fn digits(s: &str) -> Vec<u32> {
    s.chars().filter_map(|c| c.to_digit(10)).collect()
}

fn au(s: &str) -> bool {
    if !re!(r"^(AU)?(\d{11})$").test(s) {
        return false;
    }
    let weights = [10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19];
    let d = digits(&re!(r"^AU").replace(s, false, ""));
    // A leading 0 becomes "-1" in the ABN, and `10 * "-"` makes the total NaN.
    if d[0] == 0 {
        return false;
    }
    let total: u32 = weights[0] * (d[0] - 1) + (1..11).map(|i| weights[i] * d[i]).sum::<u32>();
    total != 0 && total.is_multiple_of(89)
}

fn ch(s: &str) -> bool {
    if !re!(r"^(CHE[- ]?)?(\d{9}|(\d{3}\.\d{3}\.\d{3})|(\d{3} \d{3} \d{3})) ?(TVA|MWST|IVA)?$")
        .test(s)
    {
        return false;
    }
    let mut d = digits(s);
    let last = d.pop();
    let weights = [5, 4, 3, 2, 7, 6, 5, 4];
    let sum: u32 = d.iter().zip(weights).map(|(x, w)| x * w).sum();
    last == Some((11 - sum % 11) % 11)
}

fn pt(s: &str) -> bool {
    let Some(m) = re!(r"^(PT)?(\d{9})$").exec(s) else {
        return false;
    };
    let d = digits(m[2].as_deref().unwrap_or_default());
    let sum: u32 = (0..8).map(|i| d[i] * (9 - i as u32)).sum();
    let checksum = 11 - sum % 11;
    if checksum > 9 {
        d[8] == 0
    } else {
        checksum == d[8]
    }
}

fn check(country_code: &str, s: &str) -> Option<bool> {
    Some(match country_code {
        "AT" => re!(r#"^(AT)?U\d{8}$"#, "").test(s),
        "BE" => re!(r#"^(BE)?\d{10}$"#, "").test(s),
        "BG" => re!(r#"^(BG)?\d{9,10}$"#, "").test(s),
        "HR" => re!(r#"^(HR)?\d{11}$"#, "").test(s),
        "CY" => re!(r#"^(CY)?\w{9}$"#, "").test(s),
        "CZ" => re!(r#"^(CZ)?\d{8,10}$"#, "").test(s),
        "DK" => re!(r#"^(DK)?\d{8}$"#, "").test(s),
        "EE" => re!(r#"^(EE)?\d{9}$"#, "").test(s),
        "FI" => re!(r#"^(FI)?\d{8}$"#, "").test(s),
        "FR" => re!(r#"^(FR)([A-Z0-9]{2}\d{9})$"#, "").test(s),
        "DE" => re!(r#"^(DE)?\d{9}$"#, "").test(s),
        "EL" => re!(r#"^(EL)?\d{9}$"#, "").test(s),
        "HU" => re!(r#"^(HU)?\d{8}$"#, "").test(s),
        "IE" => re!(r#"^(IE)?\d{7}\w{1}(W)?$"#, "").test(s),
        "IT" => re!(r#"^(IT)?\d{11}$"#, "").test(s),
        "LV" => re!(r#"^(LV)?\d{11}$"#, "").test(s),
        "LT" => re!(r#"^(LT)?\d{9,12}$"#, "").test(s),
        "LU" => re!(r#"^(LU)?\d{8}$"#, "").test(s),
        "MT" => re!(r#"^(MT)?\d{8}$"#, "").test(s),
        "NL" => re!(r#"^(NL)?\d{9}B\d{2}$"#, "").test(s),
        "PL" => re!(r#"^(PL)?(\d{10}|(\d{3}-\d{3}-\d{2}-\d{2})|(\d{3}-\d{2}-\d{2}-\d{3}))$"#, "").test(s),
        "PT" => pt(s),
        "RO" => re!(r#"^(RO)?\d{2,10}$"#, "").test(s),
        "SK" => re!(r#"^(SK)?\d{10}$"#, "").test(s),
        "SI" => re!(r#"^(SI)?\d{8}$"#, "").test(s),
        "ES" => re!(r#"^(ES)?\w\d{7}[A-Z]$"#, "").test(s),
        "SE" => re!(r#"^(SE)?\d{12}$"#, "").test(s),
        "AL" => re!(r#"^(AL)?\w{9}[A-Z]$"#, "").test(s),
        "MK" => re!(r#"^(MK)?\d{13}$"#, "").test(s),
        "AU" => au(s),
        "BY" => re!(r#"^(УНП )?\d{9}$"#, "").test(s),
        "CA" => re!(r#"^(CA)?\d{9}$"#, "").test(s),
        "IS" => re!(r#"^(IS)?\d{5,6}$"#, "").test(s),
        "IN" => re!(r#"^(IN)?\d{15}$"#, "").test(s),
        "ID" => re!(r#"^(ID)?(\d{15}|(\d{2}.\d{3}.\d{3}.\d{1}-\d{3}.\d{3}))$"#, "").test(s),
        "IL" => re!(r#"^(IL)?\d{9}$"#, "").test(s),
        "KZ" => re!(r#"^(KZ)?\d{12}$"#, "").test(s),
        "NZ" => re!(r#"^(NZ)?\d{9}$"#, "").test(s),
        "NG" => re!(r#"^(NG)?(\d{12}|(\d{8}-\d{4}))$"#, "").test(s),
        "NO" => re!(r#"^(NO)?\d{9}MVA$"#, "").test(s),
        "PH" => re!(r#"^(PH)?(\d{12}|\d{3} \d{3} \d{3} \d{3})$"#, "").test(s),
        "RU" => re!(r#"^(RU)?(\d{10}|\d{12})$"#, "").test(s),
        "SM" => re!(r#"^(SM)?\d{5}$"#, "").test(s),
        "SA" => re!(r#"^(SA)?\d{15}$"#, "").test(s),
        "RS" => re!(r#"^(RS)?\d{9}$"#, "").test(s),
        "CH" => ch(s),
        "TR" => re!(r#"^(TR)?\d{10}$"#, "").test(s),
        "UA" => re!(r#"^(UA)?\d{12}$"#, "").test(s),
        "GB" => re!(r#"^GB((\d{3} \d{4} ([0-8][0-9]|9[0-6]))|(\d{9} \d{3})|(((GD[0-4])|(HA[5-9]))[0-9]{2}))$"#, "").test(s),
        "UZ" => re!(r#"^(UZ)?\d{9}$"#, "").test(s),
        "AR" => re!(r#"^(AR)?\d{11}$"#, "").test(s),
        "BO" => re!(r#"^(BO)?\d{7}$"#, "").test(s),
        "BR" => re!(r#"^(BR)?((\d{2}.\d{3}.\d{3}\/\d{4}-\d{2})|(\d{3}.\d{3}.\d{3}-\d{2}))$"#, "").test(s),
        "CL" => re!(r#"^(CL)?\d{8}-\d{1}$"#, "").test(s),
        "CO" => re!(r#"^(CO)?\d{10}$"#, "").test(s),
        "CR" => re!(r#"^(CR)?\d{9,12}$"#, "").test(s),
        "EC" => re!(r#"^(EC)?\d{13}$"#, "").test(s),
        "SV" => re!(r#"^(SV)?\d{4}-\d{6}-\d{3}-\d{1}$"#, "").test(s),
        "GT" => re!(r#"^(GT)?\d{7}-\d{1}$"#, "").test(s),
        "HN" => re!(r#"^(HN)?$"#, "").test(s),
        "MX" => re!(r#"^(MX)?\w{3,4}\d{6}\w{3}$"#, "").test(s),
        "NI" => re!(r#"^(NI)?\d{3}-\d{6}-\d{4}\w{1}$"#, "").test(s),
        "PA" => re!(r#"^(PA)?$"#, "").test(s),
        "PY" => re!(r#"^(PY)?\d{6,8}-\d{1}$"#, "").test(s),
        "PE" => re!(r#"^(PE)?\d{11}$"#, "").test(s),
        "DO" => re!(r#"^(DO)?(\d{11}|(\d{3}-\d{7}-\d{1})|[1,4,5]{1}\d{8}|([1,4,5]{1})-\d{2}-\d{5}-\d{1})$"#, "").test(s),
        "UY" => re!(r#"^(UY)?\d{12}$"#, "").test(s),
        "VE" => re!(r#"^(VE)?[J,G,V,E]{1}-(\d{9}|(\d{8}-\d{1}))$"#, "").test(s),
        _ => return None,
    })
}

/// Whether `s` is a VAT number of the country `country_code` (an ISO 3166-1 alpha-2 code, `EL`
/// for Greece). Australian, Swiss and Portuguese numbers also have their check digits verified.
///
/// # Errors
///
/// [`Error::InvalidCountryCode`] for a code validator.js has no rules for.
///
/// ```
/// use validatorjs_rs::is_vat;
/// assert_eq!(is_vat("GB999 9999 00", "GB"), Ok(true));
/// assert_eq!(is_vat("PT501964843", "PT"), Ok(true));
/// assert_eq!(is_vat("PT501964842", "PT"), Ok(false));
/// assert!(is_vat("123", "XX").is_err());
/// ```
pub fn is_vat(s: &str, country_code: &str) -> Result<bool, Error> {
    check(country_code, s).ok_or_else(|| Error::InvalidCountryCode(country_code.to_string()))
}
