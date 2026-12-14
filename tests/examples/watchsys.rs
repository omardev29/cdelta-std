examples! {
    "watchsys/";
    watch_config => ("created\n", ["cdelta_std::watchsys::watch", ".poll()", ".kind()"]);
    watch_directory => ("created\n", ["cdelta_std::watchsys::watch", ".poll()", "true"]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
