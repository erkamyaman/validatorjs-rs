use validatorjs_rs::{
    InOptions, LengthOptions, NormalizeEmailOptions, blacklist, is_in, is_length, ltrim,
    normalize_email, rtrim, trim, whitelist,
};

#[test]
fn an_emoji_in_the_second_argument_counts_as_its_two_utf16_units() {
    let g = "\u{1F600}";
    let s = "\u{1F600}x\u{1F600}";
    assert_eq!(trim(s, Some(g)), "x");
    assert_eq!(ltrim(s, Some(g)), "x\u{1F600}");
    assert_eq!(rtrim(s, Some(g)), "\u{1F600}x");
    assert_eq!(blacklist("\u{1F600}x", g).as_deref(), Some("x"));
    assert_eq!(whitelist("\u{1F600}x", g).as_deref(), Some("\u{1F600}"));
}

#[test]
fn a_range_from_an_emoji_is_out_of_order_as_in_js() {
    assert_eq!(blacklist("abc", "\u{1F600}-\u{1F610}"), None);
    assert_eq!(whitelist("abc", "\u{1F600}-\u{1F610}"), None);
}

#[test]
fn a_long_text_with_emoji_is_read_once() {
    let smiles = "\u{1F600}".repeat(50_000);
    let start = std::time::Instant::now();
    let exactly = LengthOptions {
        min: 50_000,
        max: Some(50_000),
        ..Default::default()
    };
    assert!(is_length(&smiles, &exactly));
    let email = format!("{}@gmail.com", "\u{1F600}a.".repeat(20_000));
    let normal = normalize_email(&email, &NormalizeEmailOptions::default());
    assert_eq!(
        normal,
        Some(format!("{}@gmail.com", "\u{1F600}a".repeat(20_000)))
    );
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
}

#[test]
fn nothing_is_in_an_empty_string() {
    assert!(!is_in("", &InOptions::SubstringOf("".into())));
    assert!(is_in("", &InOptions::SubstringOf("a".into())));
}
