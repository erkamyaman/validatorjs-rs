//! Port of validator.js `src/lib/isISO31661Alpha3.js`.

use crate::js::re;

const CODES: &[&str] = &[
    "AFG", "ALA", "ALB", "DZA", "ASM", "AND", "AGO", "AIA", "ATA", "ATG", "ARG", "ARM", "ABW",
    "AUS", "AUT", "AZE", "BHS", "BHR", "BGD", "BRB", "BLR", "BEL", "BLZ", "BEN", "BMU", "BTN",
    "BOL", "BES", "BIH", "BWA", "BVT", "BRA", "IOT", "BRN", "BGR", "BFA", "BDI", "KHM", "CMR",
    "CAN", "CPV", "CYM", "CAF", "TCD", "CHL", "CHN", "CXR", "CCK", "COL", "COM", "COG", "COD",
    "COK", "CRI", "CIV", "HRV", "CUB", "CUW", "CYP", "CZE", "DNK", "DJI", "DMA", "DOM", "ECU",
    "EGY", "SLV", "GNQ", "ERI", "EST", "ETH", "FLK", "FRO", "FJI", "FIN", "FRA", "GUF", "PYF",
    "ATF", "GAB", "GMB", "GEO", "DEU", "GHA", "GIB", "GRC", "GRL", "GRD", "GLP", "GUM", "GTM",
    "GGY", "GIN", "GNB", "GUY", "HTI", "HMD", "VAT", "HND", "HKG", "HUN", "ISL", "IND", "IDN",
    "IRN", "IRQ", "IRL", "IMN", "ISR", "ITA", "JAM", "JPN", "JEY", "JOR", "KAZ", "KEN", "KIR",
    "PRK", "KOR", "KWT", "KGZ", "LAO", "LVA", "LBN", "LSO", "LBR", "LBY", "LIE", "LTU", "LUX",
    "MAC", "MKD", "MDG", "MWI", "MYS", "MDV", "MLI", "MLT", "MHL", "MTQ", "MRT", "MUS", "MYT",
    "MEX", "FSM", "MDA", "MCO", "MNG", "MNE", "MSR", "MAR", "MOZ", "MMR", "NAM", "NRU", "NPL",
    "NLD", "NCL", "NZL", "NIC", "NER", "NGA", "NIU", "NFK", "MNP", "NOR", "OMN", "PAK", "PLW",
    "PSE", "PAN", "PNG", "PRY", "PER", "PHL", "PCN", "POL", "PRT", "PRI", "QAT", "REU", "ROU",
    "RUS", "RWA", "BLM", "SHN", "KNA", "LCA", "MAF", "SPM", "VCT", "WSM", "SMR", "STP", "SAU",
    "SEN", "SRB", "SYC", "SLE", "SGP", "SXM", "SVK", "SVN", "SLB", "SOM", "ZAF", "SGS", "SSD",
    "ESP", "LKA", "SDN", "SUR", "SJM", "SWZ", "SWE", "CHE", "SYR", "TWN", "TJK", "TZA", "THA",
    "TLS", "TGO", "TKL", "TON", "TTO", "TUN", "TUR", "TKM", "TCA", "TUV", "UGA", "UKR", "ARE",
    "GBR", "USA", "UMI", "URY", "UZB", "VUT", "VEN", "VNM", "VGB", "VIR", "WLF", "ESH", "YEM",
    "ZMB", "ZWE",
];

/// Options for [`is_iso31661_alpha3`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Iso31661Alpha3Options {
    /// Extra codes to accept, such as `XKX`. Entries that are not three ASCII letters are
    /// ignored. Default empty.
    pub user_assigned_codes: Vec<String>,
}

/// Whether `s` is an ISO 3166-1 alpha-3 country code, such as `FRA` (any case).
///
/// ```
/// use validatorjs_rs::{is_iso31661_alpha3, Iso31661Alpha3Options};
/// assert!(is_iso31661_alpha3("fra", &Iso31661Alpha3Options::default()));
/// assert!(!is_iso31661_alpha3("XKX", &Iso31661Alpha3Options::default()));
/// let kosovo = Iso31661Alpha3Options { user_assigned_codes: vec!["XKX".into()] };
/// assert!(is_iso31661_alpha3("xkx", &kosovo));
/// ```
pub fn is_iso31661_alpha3(s: &str, options: &Iso31661Alpha3Options) -> bool {
    let upper = s.to_uppercase();
    options
        .user_assigned_codes
        .iter()
        .any(|code| re!(r"^[a-zA-Z]{3}$").test(code) && code.to_uppercase() == upper)
        || CODES.contains(&upper.as_str())
}
