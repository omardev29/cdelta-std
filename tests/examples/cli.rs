examples! {
    "cli/";
    greet => ("HELLO, Ada!\n", ["cdt_cli_run()", "cli::arguments"], "", "", &["Ada", "--loud"]);
    options => ("15 cm\n", ["cdt_cli_run()", "parse_value::<i64>"], "", "", &["3", "--scale=5", "--units", "cm"]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
