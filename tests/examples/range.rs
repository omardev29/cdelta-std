examples! {
    "range/";
    range_slice => ("3\n6\n", ["cdelta_std::range::Range::new",".slice("]);
    reverse_range => ("5\n3\n1\n", ["cdelta_std::range::Range::new"]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
