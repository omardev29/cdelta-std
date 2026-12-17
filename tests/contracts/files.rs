use cdelta_std::files::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "cdelta-contract-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn unicode_text_round_trip() {
    let folder = Scratch::new();
    let file = folder.0.join("é.txt");
    write_text(&file, "Δ🙂\0").unwrap();
    assert_eq!(read_text(file).unwrap(), "Δ🙂\0");
}
#[test]
fn missing_file_does_not_exist() {
    let folder = Scratch::new();
    assert!(!exists(folder.0.join("missing")).unwrap());
}
#[test]
fn existing_folder_counts_as_existing() {
    let folder = Scratch::new();
    assert!(exists(&folder.0).unwrap());
}
#[test]
fn reading_non_utf8_as_text_fails() {
    let folder = Scratch::new();
    let path = folder.0.join("binary");
    write_bytes(&path, &[0xff]).unwrap();
    assert!(read_text(path).is_err());
}
#[test]
fn reads_bytes_above_ascii() {
    let folder = Scratch::new();
    let path = folder.0.join("binary");
    write_bytes(&path, &[0, 0xff]).unwrap();
    assert_eq!(read_bytes(path).unwrap(), [0, 0xff]);
}
#[test]
fn rejects_an_unknown_open_mode() {
    let folder = Scratch::new();
    assert!(open(folder.0.join("file"), "?").is_err());
}
#[test]
fn truncating_open_creates_empty_file() {
    let folder = Scratch::new();
    let path = folder.0.join("file");
    write_text(&path, "original").unwrap();
    drop(open(&path, "w").unwrap());
    assert_eq!(read_bytes(path).unwrap(), b"");
}
#[test]
fn append_preserves_existing_bytes() {
    let folder = Scratch::new();
    let path = folder.0.join("file");
    write_text(&path, "first").unwrap();
    let mut handle = open(&path, "a").unwrap();
    assert_eq!(write(&mut handle, b"second").unwrap(), 6);
    assert_eq!(read_bytes(path).unwrap(), b"firstsecond");
}
#[test]
fn bounded_reads_advance_the_cursor() {
    let folder = Scratch::new();
    let path = folder.0.join("file");
    write_text(&path, "abcdef").unwrap();
    let mut handle = open(&path, "r").unwrap();
    assert_eq!(read(&mut handle, 2).unwrap(), b"ab");
    assert_eq!(read(&mut handle, 9).unwrap(), b"cdef");
    assert_eq!(read(&mut handle, 1).unwrap(), b"");
}
#[test]
fn negative_read_size_fails() {
    let folder = Scratch::new();
    let path = folder.0.join("file");
    write_text(&path, "a").unwrap();
    assert!(read(&mut open(path, "r").unwrap(), -1).is_err());
}
#[test]
fn zero_read_preserves_position() {
    let folder = Scratch::new();
    let path = folder.0.join("file");
    write_text(&path, "a").unwrap();
    let mut handle = open(path, "r").unwrap();
    assert_eq!(read(&mut handle, 0).unwrap(), b"");
    assert_eq!(read(&mut handle, 1).unwrap(), b"a");
}
