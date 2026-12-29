use validatorjs_rs::{blacklist, ltrim, rtrim, trim, whitelist};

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
