examples! {
    "text/";
    trim_view => ("delta\n", ["cdelta_std::text::trim"]);
    split_fields => ("apples\npears\nplums\n", ["cdelta_std::text::split","for ", "String::from"]);
    prefix_and_suffix => ("true\ntrue\n", ["cdelta_std::text::starts_with","cdelta_std::text::ends_with"]);
    find_offset => ("5\n", ["cdelta_std::text::find","Some("]);
    find_missing => ("No directory component\n", ["cdelta_std::text::find","None"]);
    utf8_lengths => ("4\n5\n", ["cdelta_std::text::len_chars","cdelta_std::text::len_bytes"]);
    parse_numbers => ("12\n2.5\n", ["cdelta_std::text::parse_int","cdelta_std::text::parse_float"]);
    parse_failure => ("Enter a decimal integer\n", ["cdelta_std::text::parse_int","Err("]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
