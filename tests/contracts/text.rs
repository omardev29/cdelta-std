use cdelta_std::text::*;

macro_rules! integer {
    ($($name:ident: $input:literal => $expected:expr;)*) => { $(
        #[test]
        fn $name() { assert_eq!(parse_int($input), $expected); }
    )* };
}
integer! {
    integer_zero: "0" => Ok(0);
    integer_negative: "-42" => Ok(-42);
    integer_explicit_positive: "+42" => Ok(42);
    integer_leading_zeroes: "0042" => Ok(42);
    integer_negative_zero: "-0" => Ok(0);
    integer_maximum: "9223372036854775807" => Ok(i64::MAX);
    integer_minimum: "-9223372036854775808" => Ok(i64::MIN);
    integer_overflow: "9223372036854775808" => Err(ParseError);
    integer_underflow: "-9223372036854775809" => Err(ParseError);
    integer_unicode_whitespace: "\u{2003}42\u{3000}" => Ok(42);
    integer_line_breaks: "\r\n42\t" => Ok(42);
    integer_empty: "" => Err(ParseError);
    integer_only_whitespace: "\t " => Err(ParseError);
    integer_sign_alone: "-" => Err(ParseError);
    integer_decimal_point: "42.0" => Err(ParseError);
    integer_internal_whitespace: "4 2" => Err(ParseError);
    integer_underscores: "4_2" => Err(ParseError);
    integer_hexadecimal: "0x2a" => Err(ParseError);
    integer_unicode_digits: "４２" => Err(ParseError);
    integer_trailing_nul: "42\0" => Err(ParseError);
}
macro_rules! float {
    ($($name:ident: $input:literal => $expected:expr;)*) => { $(
        #[test]
        fn $name() { assert_eq!(parse_float($input).map(f64::to_bits), $expected.map(f64::to_bits)); }
    )* };
}
float! {
    float_positive_zero: "0.0" => Ok(0.0);
    float_negative_zero: "-0.0" => Ok(-0.0);
    float_decimal: "2.5" => Ok(2.5);
    float_exponent: "-1.25e2" => Ok(-125.0);
    float_whitespace: "\u{2003}1.5\t" => Ok(1.5);
    float_missing_leading_digit: ".5" => Ok(0.5);
    float_missing_trailing_digit: "5." => Ok(5.0);
    float_subnormal: "5e-324" => Ok(f64::from_bits(1));
    float_underflow: "1e-9999" => Ok(0.0);
    float_overflow: "1e9999" => Err(ParseError);
    float_nan: "NaN" => Err(ParseError);
    float_positive_infinity: "+inf" => Err(ParseError);
    float_negative_infinity: "-Infinity" => Err(ParseError);
    float_empty: "" => Err(ParseError);
    float_comma_decimal_separator: "1,5" => Err(ParseError);
    float_missing_exponent: "5e" => Err(ParseError);
}
macro_rules! unicode {
    ($($name:ident: $text:literal => $bytes:literal, $chars:literal;)*) => { $(
        #[test]
        fn $name() { assert_eq!(len_bytes($text), $bytes); assert_eq!(len_chars($text), $chars); }
    )* };
}
unicode! {
    unicode_empty: "" => 0, 0;
    unicode_ascii: "abc" => 3, 3;
    unicode_two_bytes: "é" => 2, 1;
    unicode_three_bytes: "漢" => 3, 1;
    unicode_four_bytes: "🙂" => 4, 1;
    unicode_combining_accent: "e\u{301}" => 3, 2;
    unicode_family_joiners: "👨‍👩‍👧‍👦" => 25, 7;
    unicode_nul: "\0" => 1, 1;
}
#[test]
fn find_reports_byte_offset() {
    assert_eq!(find("é漢abc", "a"), Some(5));
}
#[test]
fn find_returns_first_match() {
    assert_eq!(find("ééé", "é"), Some(0));
}
#[test]
fn find_empty_needle() {
    assert_eq!(find("abc", ""), Some(0));
}
#[test]
fn find_absent_needle() {
    assert_eq!(find("abc", "é"), None);
}
#[test]
fn prefix_is_case_sensitive() {
    assert!(!starts_with("Éclair", "é"));
}
#[test]
fn suffix_supports_multibyte_text() {
    assert!(ends_with("ab🙂", "🙂"));
}
#[test]
fn trim_keeps_internal_whitespace() {
    assert_eq!(trim("\t a b \u{3000}"), "a b");
}
#[test]
fn trim_all_unicode_whitespace() {
    assert_eq!(trim("\u{2003}\t\u{3000}"), "");
}
#[test]
fn split_keeps_empty_fields() {
    assert_eq!(split(",a,,", ",").collect::<Vec<_>>(), ["", "a", "", ""]);
}
#[test]
fn split_accepts_multibyte_delimiter() {
    assert_eq!(split("a🙂b🙂", "🙂").collect::<Vec<_>>(), ["a", "b", ""]);
}
