examples! {
    "schedule/";
    wait_for_ticks => ("3\n2\n1\n", ["cdelta_std::schedule::every", ".wait()"]);
    check_pending => ("No hourly work yet\nQuick job ready\n", ["cdelta_std::schedule::every_int", ".pending()"]);
    invalid_interval => ("Set a positive interval\n", ["cdelta_std::schedule::every_int", "Err("]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
