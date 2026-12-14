examples! {
    "time/";
    wall_and_monotonic_time => ("true\ntrue\n", ["cdelta_std::time::monotonic_now","cdelta_std::time::wall_now"]);
    sleep => ("Timer complete\n", ["cdelta_std::time::sleep"]);
    measure_interval => ("true\n", ["cdelta_std::time::sleep","cdelta_std::time::monotonic_now"]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
