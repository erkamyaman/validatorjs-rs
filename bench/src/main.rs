use std::hint::black_box;
use std::time::Instant;

use serde_json::{Value, json};
use validatorjs_rs::*;

const MIN_CALLS: usize = 200_000;
const ROUNDS: usize = 9;

type Call = Box<dyn Fn(&str, &str) -> Value>;

fn with<O: 'static>(options: O, f: fn(&str, &str, &O) -> Value) -> Call {
    Box::new(move |s, locale| f(s, locale, &options))
}

fn call(name: &str) -> Call {
    match name {
        "isEmail" => with(EmailOptions::default(), |s, _, o| is_email(s, o).into()),
        "isURL" => with(UrlOptions::default(), |s, _, o| is_url(s, o).into()),
        "isIP" => with((), |s, _, _| is_ip(s, None).into()),
        "isUUID" => with((), |s, _, _| is_uuid(s, UuidVersion::All).into()),
        "isCreditCard" => with(CreditCardOptions::default(), |s, _, o| {
            is_credit_card(s, o).unwrap().into()
        }),
        "isIBAN" => with(IbanOptions::default(), |s, _, o| is_iban(s, o).into()),
        "isISO8601" => with(Iso8601Options::default(), |s, _, o| is_iso8601(s, o).into()),
        "isJSON" => with(JsonOptions::default(), |s, _, o| is_json(s, o).into()),
        "isStrongPassword" => with(StrongPasswordOptions::default(), |s, _, o| {
            is_strong_password(s, o).into()
        }),
        "isBase64" => with(Base64Options::default(), |s, _, o| is_base64(s, o).into()),
        "normalizeEmail" => with(NormalizeEmailOptions::default(), |s, _, o| {
            normalize_email(s, o).map_or(Value::Bool(false), Value::String)
        }),
        "isDate" => with(DateOptions::default(), |s, _, o| is_date(s, o).into()),
        "escape" => with((), |s, _, _| escape(s).into()),
        "isFQDN" => with(FqdnOptions::default(), |s, _, o| is_fqdn(s, o).into()),
        "isMACAddress" => with(MacAddressOptions::default(), |s, _, o| {
            is_mac_address(s, o).into()
        }),
        "isHexColor" => with(HexColorOptions::default(), |s, _, o| {
            is_hex_color(s, o).into()
        }),
        "isNumeric" => with(NumericOptions::default(), |s, _, o| is_numeric(s, o).into()),
        "isMobilePhone" => with(MobilePhoneOptions::default(), |s, l, o| {
            is_mobile_phone(s, l, o).unwrap().into()
        }),
        "isAlpha" => with(AlphaOptions::default(), |s, l, o| {
            is_alpha(s, l, o).unwrap().into()
        }),
        "isPostalCode" => with((), |s, l, _| is_postal_code(s, l).unwrap().into()),
        "isTaxID" => with((), |s, l, _| is_tax_id(s, l).unwrap().into()),
        _ => unreachable!("{name}"),
    }
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: validatorjs-bench inputs.json");
    let inputs: serde_json::Map<String, Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut out = serde_json::Map::new();
    for (name, cases) in &inputs {
        let cases: Vec<(String, String, Value)> = cases
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                let args = c[0].as_array().unwrap();
                let locale = args.get(1).and_then(Value::as_str).unwrap_or_default();
                (
                    args[0].as_str().unwrap().into(),
                    locale.into(),
                    c[1].clone(),
                )
            })
            .collect();
        let f = call(name);
        for (s, locale, want) in &cases {
            assert_eq!(&f(s, locale), want, "{name}({s:?}, {locale:?})");
        }
        let reps = MIN_CALLS.div_ceil(cases.len());
        let calls = reps * cases.len();
        let run = || {
            let start = Instant::now();
            for _ in 0..reps {
                for (s, locale, _) in &cases {
                    black_box(f(black_box(s), black_box(locale)));
                }
            }
            start.elapsed().as_nanos() as f64 / calls as f64
        };
        run();
        run();
        let mut times: Vec<f64> = (0..ROUNDS).map(|_| run()).collect();
        times.sort_by(f64::total_cmp);
        out.insert(
            name.clone(),
            json!({ "ns": times[ROUNDS / 2], "inputs": cases.len() }),
        );
    }
    println!("{}", Value::Object(out));
}
