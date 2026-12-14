#![cfg(target_os = "linux")]

use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

macro_rules! examples {
    ($group:literal; $($name:ident => ($stdout:expr, [$($rust:expr),+ $(,)?] $(, $stdin:expr, $stderr:expr $(, $args:expr)?)?);)+) => {
        const EXAMPLE_FILES: &[&str] = &[$(concat!($group, stringify!($name), ".cdt")),+];
        $(
            #[test]
            #[ignore = "requires a C∆ compiler, see examples/README.md"]
            fn $name() {
                let path = concat!($group, stringify!($name), ".cdt");
                $crate::check(path, include_str!(concat!("../../examples/", $group, stringify!($name), ".cdt")),
                    &[$($rust),+], $stdout, example_io!($($stdin, $stderr $(, $args)?)?));
            }
        )+
    };
}

macro_rules! example_io {
    () => {
        ("", "", &[])
    };
    ($stdin:expr, $stderr:expr) => {
        ($stdin, $stderr, &[])
    };
    ($stdin:expr, $stderr:expr, $args:expr) => {
        ($stdin, $stderr, $args)
    };
}

mod cli;
mod collections;
mod console;
mod files;
mod math;
mod random;
mod range;
mod schedule;
mod text;
mod time;
mod watchsys;

#[test]
fn every_example_has_a_test() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut actual = Vec::new();
    collect(&directory, &directory, &mut actual);
    let mut expected = [
        cli::FILES,
        collections::FILES,
        console::FILES,
        files::FILES,
        math::FILES,
        random::FILES,
        range::FILES,
        schedule::FILES,
        text::FILES,
        time::FILES,
        watchsys::FILES,
    ]
    .concat()
    .into_iter()
    .map(PathBuf::from)
    .collect::<Vec<_>>();
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected);
}

fn collect(root: &Path, directory: &Path, examples: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            collect(root, &path, examples);
        } else if path.extension().is_some_and(|ext| ext == "cdt") {
            examples.push(path.strip_prefix(root).unwrap().to_owned());
        }
    }
}

fn check(
    path: &str,
    source: &str,
    rust: &[&str],
    stdout: &str,
    (stdin, expected_stderr, arguments): (&str, &str, &[&str]),
) {
    eprintln!("example {path}");
    let lines = source
        .lines()
        .filter(|line| {
            let line = line.trim();
            !line.is_empty() && !line.starts_with("//")
        })
        .count();
    assert!(lines < 60, "{path} has {lines} code lines");
    let case = Scratch::new();
    fs::write(case.0.join("program.cdt"), source).unwrap();
    let compiler = env::var_os("CDT_EXAMPLE_COMPILER").unwrap_or_else(|| "cdt".into());
    let export = Command::new(compiler)
        .current_dir(&case.0)
        .args(["--release", "-O0", "-R", "-o", "rust", "program.cdt"])
        .output()
        .expect("install cdt or set CDT_EXAMPLE_COMPILER to its absolute path");
    assert!(export.status.success(), "cdt failed:\n{}", stderr(&export));
    let emitted = fs::read_to_string(case.0.join("rust/src/main.rs")).unwrap();
    for fragment in rust {
        assert!(
            emitted.contains(fragment),
            "example {path} is missing {fragment:?} in generated Rust"
        );
    }

    let project = case.0.join("rust");
    let target = project.join("target");
    let build = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(&project)
        .args(["build", "--quiet", "--frozen", "--release", "--target-dir"])
        .arg(&target)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "example {path} could not build the exported project:\n{}",
        stderr(&build)
    );
    let mut run = Command::new(target.join("release/cdt_program"))
        .current_dir(project)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    run.stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let output = run.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "example {path} failed:\n{}",
        stderr(&output)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        stdout,
        "stdout of {path}"
    );
    assert_eq!(stderr(&output), expected_stderr, "stderr of {path}");
}

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "cdelta-std-example-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}
