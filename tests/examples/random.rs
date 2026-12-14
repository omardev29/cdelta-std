examples! {
    "random/";
    random_interval => ("true\n", ["cdelta_std::random::integer"]);
    random_grid => ("true\n", ["cdelta_std::random::float"]);
    seeded_random => ("true\n", ["cdelta_std::random::Rng::seeded",".integer("]);
    check_bounds => ("Bounds must be finite\n", ["cdelta_std::random::float","Err("]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
