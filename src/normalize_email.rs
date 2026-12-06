//! Port of validator.js `src/lib/normalizeEmail.js`.

use crate::js::re;

/// Options for [`normalize_email`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizeEmailOptions {
    /// Lowercase the local part of every address (RFC 5321 says it is case sensitive). Default `true`.
    pub all_lowercase: bool,
    /// Lowercase the local part of Gmail addresses. Default `true`.
    pub gmail_lowercase: bool,
    /// Remove single dots from the local part of Gmail addresses (runs of dots stay). Default `true`.
    pub gmail_remove_dots: bool,
    /// Remove the `+tag` subaddress from Gmail addresses. Default `true`.
    pub gmail_remove_subaddress: bool,
    /// Turn the `googlemail.com` domain into `gmail.com`. Default `true`.
    pub gmail_convert_googlemaildotcom: bool,
    /// Lowercase the local part of Outlook.com addresses. Default `true`.
    pub outlookdotcom_lowercase: bool,
    /// Remove the `+tag` subaddress from Outlook.com addresses. Default `true`.
    pub outlookdotcom_remove_subaddress: bool,
    /// Lowercase the local part of Yahoo addresses. Default `true`.
    pub yahoo_lowercase: bool,
    /// Remove the `-tag` subaddress from Yahoo addresses. Default `true`.
    pub yahoo_remove_subaddress: bool,
    /// Lowercase the local part of Yandex addresses. Default `true`.
    pub yandex_lowercase: bool,
    /// Turn every Yandex domain into `yandex.ru`. Default `true`.
    pub yandex_convert_yandexru: bool,
    /// Lowercase the local part of iCloud addresses. Default `true`.
    pub icloud_lowercase: bool,
    /// Remove the `+tag` subaddress from iCloud addresses. Default `true`.
    pub icloud_remove_subaddress: bool,
}

impl Default for NormalizeEmailOptions {
    fn default() -> Self {
        NormalizeEmailOptions {
            all_lowercase: true,
            gmail_lowercase: true,
            gmail_remove_dots: true,
            gmail_remove_subaddress: true,
            gmail_convert_googlemaildotcom: true,
            outlookdotcom_lowercase: true,
            outlookdotcom_remove_subaddress: true,
            yahoo_lowercase: true,
            yahoo_remove_subaddress: true,
            yandex_lowercase: true,
            yandex_convert_yandexru: true,
            icloud_lowercase: true,
            icloud_remove_subaddress: true,
        }
    }
}

const ICLOUD_DOMAINS: &[&str] = &["icloud.com", "me.com"];

const OUTLOOKDOTCOM_DOMAINS: &[&str] = &[
    "hotmail.at",
    "hotmail.be",
    "hotmail.ca",
    "hotmail.cl",
    "hotmail.co.il",
    "hotmail.co.nz",
    "hotmail.co.th",
    "hotmail.co.uk",
    "hotmail.com",
    "hotmail.com.ar",
    "hotmail.com.au",
    "hotmail.com.br",
    "hotmail.com.gr",
    "hotmail.com.mx",
    "hotmail.com.pe",
    "hotmail.com.tr",
    "hotmail.com.vn",
    "hotmail.cz",
    "hotmail.de",
    "hotmail.dk",
    "hotmail.es",
    "hotmail.fr",
    "hotmail.hu",
    "hotmail.id",
    "hotmail.ie",
    "hotmail.in",
    "hotmail.it",
    "hotmail.jp",
    "hotmail.kr",
    "hotmail.lv",
    "hotmail.my",
    "hotmail.ph",
    "hotmail.pt",
    "hotmail.sa",
    "hotmail.sg",
    "hotmail.sk",
    "live.be",
    "live.co.uk",
    "live.com",
    "live.com.ar",
    "live.com.mx",
    "live.de",
    "live.es",
    "live.eu",
    "live.fr",
    "live.it",
    "live.nl",
    "msn.com",
    "outlook.at",
    "outlook.be",
    "outlook.cl",
    "outlook.co.il",
    "outlook.co.nz",
    "outlook.co.th",
    "outlook.com",
    "outlook.com.ar",
    "outlook.com.au",
    "outlook.com.br",
    "outlook.com.gr",
    "outlook.com.pe",
    "outlook.com.tr",
    "outlook.com.vn",
    "outlook.cz",
    "outlook.de",
    "outlook.dk",
    "outlook.es",
    "outlook.fr",
    "outlook.hu",
    "outlook.id",
    "outlook.ie",
    "outlook.in",
    "outlook.it",
    "outlook.jp",
    "outlook.kr",
    "outlook.lv",
    "outlook.my",
    "outlook.ph",
    "outlook.pt",
    "outlook.sa",
    "outlook.sg",
    "outlook.sk",
    "passport.com",
];

const YAHOO_DOMAINS: &[&str] = &[
    "rocketmail.com",
    "yahoo.ca",
    "yahoo.co.uk",
    "yahoo.com",
    "yahoo.de",
    "yahoo.fr",
    "yahoo.in",
    "yahoo.it",
    "ymail.com",
];

const YANDEX_DOMAINS: &[&str] = &[
    "yandex.ru",
    "yandex.ua",
    "yandex.kz",
    "yandex.com",
    "yandex.by",
    "ya.ru",
];

/// Normalizes an email address: the domain is lowercased, and Gmail, iCloud, Outlook.com, Yahoo
/// and Yandex addresses get their provider's rules (subaddress, dots, case, domain aliases).
/// `None` when a provider rule leaves the local part empty. The input is not validated.
///
/// ```
/// use validatorjs_rs::{normalize_email, NormalizeEmailOptions};
/// let opts = NormalizeEmailOptions::default();
/// assert_eq!(
///     normalize_email("Some.One+tag@GoogleMail.com", &opts).as_deref(),
///     Some("someone@gmail.com")
/// );
/// assert_eq!(normalize_email("Foo@Example.COM", &opts).as_deref(), Some("foo@example.com"));
/// assert_eq!(normalize_email("+tag@gmail.com", &opts), None);
/// ```
pub fn normalize_email(email: &str, options: &NormalizeEmailOptions) -> Option<String> {
    let (user, domain) = email.rsplit_once('@').unwrap_or(("", email));
    let mut user = user.to_string();
    let mut domain = domain.to_lowercase();
    let remove_subaddress = |user: &str| user.split('+').next().unwrap_or_default().to_string();

    if domain == "gmail.com" || domain == "googlemail.com" {
        if options.gmail_remove_subaddress {
            user = remove_subaddress(&user);
        }
        if options.gmail_remove_dots {
            user = re!(r"\.+", "g").replace_with(&user, true, |m| {
                let dots = m[0].as_deref().unwrap_or_default();
                if dots.len() > 1 {
                    dots.to_string()
                } else {
                    String::new()
                }
            });
        }
        if user.is_empty() {
            return None;
        }
        if options.all_lowercase || options.gmail_lowercase {
            user = user.to_lowercase();
        }
        if options.gmail_convert_googlemaildotcom {
            domain = "gmail.com".into();
        }
    } else if ICLOUD_DOMAINS.contains(&domain.as_str()) {
        if options.icloud_remove_subaddress {
            user = remove_subaddress(&user);
        }
        if user.is_empty() {
            return None;
        }
        if options.all_lowercase || options.icloud_lowercase {
            user = user.to_lowercase();
        }
    } else if OUTLOOKDOTCOM_DOMAINS.contains(&domain.as_str()) {
        if options.outlookdotcom_remove_subaddress {
            user = remove_subaddress(&user);
        }
        if user.is_empty() {
            return None;
        }
        if options.all_lowercase || options.outlookdotcom_lowercase {
            user = user.to_lowercase();
        }
    } else if YAHOO_DOMAINS.contains(&domain.as_str()) {
        if options.yahoo_remove_subaddress {
            if let Some((head, _)) = user.rsplit_once('-') {
                user = head.to_string();
            }
        }
        if user.is_empty() {
            return None;
        }
        if options.all_lowercase || options.yahoo_lowercase {
            user = user.to_lowercase();
        }
    } else if YANDEX_DOMAINS.contains(&domain.as_str()) {
        if options.all_lowercase || options.yandex_lowercase {
            user = user.to_lowercase();
        }
        if options.yandex_convert_yandexru {
            domain = "yandex.ru".into();
        }
    } else if options.all_lowercase {
        user = user.to_lowercase();
    }
    Some(format!("{user}@{domain}"))
}
