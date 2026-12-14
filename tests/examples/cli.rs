examples! {
    "cli/";
    greet => ("HELLO, Ada!\n", ["cdt_cli_run()", "cli::arguments"], "", "", &["Ada", "--loud"]);
    options => ("15 cm\n", ["cdt_cli_run()", "parse_value::<i64>"], "", "", &["3", "--scale=5", "--units", "cm"]);
    subcommands => ("Full report\nmonthly\nfinance\nLimit: 5\nCount: 3\n", ["cli::Command", "List reports", "Short|Full"], "", "", &["list", "Full", "--config", concat!(env!("CARGO_MANIFEST_DIR"), "/examples/cli/report.conf")]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
