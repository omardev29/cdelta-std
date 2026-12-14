examples! {
    "files/";
    text_round_trip => ("Qué tal\n", ["cdelta_std::files::write_text","cdelta_std::files::read_text"]);
    native_path => ("true\n", ["cdelta_std::files::PathBuf::from","cdelta_std::files::exists"]);
    missing_file => ("using defaults\n", ["cdelta_std::files::exists","\"using defaults\""]);
    binary_round_trip => ("137\n4\n", ["cdelta_std::files::write_bytes","cdelta_std::files::read_bytes"]);
    bounded_reads => ("2\n30\n", ["cdelta_std::files::open","cdelta_std::files::read(&mut"]);
    append_file => ("1\nAB\n", ["cdelta_std::files::open","cdelta_std::files::write(&mut"]);
    recover_file_error => ("Welcome\n", ["cdelta_std::files::read_text","Err("]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
