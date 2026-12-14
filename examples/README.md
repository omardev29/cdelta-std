# C∆ standard library examples

Each file is a standalone C∆ program. Use a compiler that implements the demonstrated library contract. The commands below use [cdt](https://github.com/omardev29/cdt#install-with-cargo).

| Module | Examples |
| --- | --- |
| [CLI](cli/) | Typed arguments, short aliases, subcommands, and a configuration file |
| [Collections](collections/) | Growing arrays, popping values, ordered dictionaries, and lookups |
| [Console](console/) | Typed input, validation, and separate output streams |
| [Files](files/) | Text and bytes, native paths, bounded reads, appends, and errors |
| [Math](math/) | Checked arithmetic, rounding, numeric bounds, and square roots |
| [Random](random/) | Integer and float intervals, seeded generators, and invalid bounds |
| [Range](range/) | Reverse iteration and lazy slices |
| [Schedule](schedule/) | Waiting for ticks, cron rules, one-shot jobs, and persistent state |
| [Text](text/) | UTF-8 lengths, parsing, trimming, splitting, and searching |
| [Time](time/) | Clocks, sleep, and elapsed time |
| [Watchsys](watchsys/) | Watching a file or a directory and inspecting changes |

From the repository root, build and run a console or CLI example.

```sh
cdt --release examples/console/console_input.cdt -o ask
printf 'Ada\n2027\n' | ./ask
cdt --release examples/cli/options.cdt -o scale
./scale 3 --scale=5 --units cm
cdt --release examples/cli/subcommands.cdt -o reports
./reports list Full --config examples/cli/report.conf
```

Examples that write files use `cdt-example-` filenames. Run those executables in a scratch directory. Add `-R -verbose-rust` to inspect the generated Rust.

The integration suite checks that every example has a test, builds the emitted Rust, and checks its output. Run it with an installed cdt, or set `CDT_EXAMPLE_COMPILER` to the absolute path of a compatible executable.

```sh
cargo test --frozen --test examples -- --include-ignored --test-threads=2
```
