examples! {
    "collections/";
    dynamic_array => ("3\n14\n", ["Vec<i64>",".push("]);
    array_pop => ("42\n", [".pop()","Some("]);
    dictionary_entries => ("tea: 3\nrice: 4\n", ["Dictionary<String, i64>",".items()"]);
    dictionary_lookup => ("unknown code\n", [".get(","Dictionary<String, i64>"]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
