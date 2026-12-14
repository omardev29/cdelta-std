examples! {
    "console/";
    console_input => ("Name? Year? Ada / 2027\n", ["cdelta_std::console::input::<String>","cdelta_std::console::input::<i64>"], "Ada\n2027\n", "");
    input_validation => ("Count? Expected an integer\n", ["cdelta_std::console::input::<i64>","Err("], "two\n", "");
    console_streams => ("status: ready\n", ["cdelta_std::console::write_stdout","cdelta_std::console::write_stderr"], "", "diagnostic: demo\n");
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
