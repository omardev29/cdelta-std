# C∆ standard library

`cdelta-std` is the independent Rust implementation of C∆ standard library services. The [C∆ 2027 draft](https://github.com/omardev29/cdt/blob/main/docs/standard-2027.md) defines the language-facing contracts.

The 0.1 crate provides console I/O, compact integer ranges, collections, text, file access, checked math, randomness, clocks and sleep, cooperative scheduling, filesystem polling, and typed CLI parsing. Each runtime module has a Cargo feature. The default enables the complete API. Backends can disable default features and select module features such as `console` or `time`. It has no third-party dependencies and is built and tested on Linux. Later backends can share the Rust implementation through a versioned C ABI facade as those services are added.

Explore the [runnable C∆ examples by module](examples/README.md).
The calendar planner uses [versioned IANA timezone data](src/schedule/calendar/TZDB.md).
The CLI supports typed subcommands, short aliases, repeatable options,
and explicit configuration files.

The reference toolchain is Rust 1.100.1 and its bundled Cargo. The manifest declares a minimum Rust version, so newer compatible stable toolchains can be used with `cargo +stable test --frozen` or an explicit toolchain override.

```sh
cargo test --frozen
```

The hosted `thread` feature supports owned native thread handles. A
handle waits for its worker when dropped. The separate `task` feature
provides a single-threaded executor for C∆ coroutines.

## Library conformance

The contract suite tests standard-library operations and their boundary
conditions directly in Rust. Runnable C∆ samples also exercise library
calls through the public compiler interface. The compiler repository
owns language conformance, including syntax, typing, control flow and
code generation. Library calls can serve as fixtures in those tests.

Linux CI distributes exact test names across 20 non-overlapping shards.
Set `CDT_TEST_SEED` to a decimal integer to replay generated data.

```sh
cargo test --frozen --lib --test contracts
```
