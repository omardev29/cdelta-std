//! Build with rustc --edition 2024 tools/update-tzdb.rs and run from the crate root.
//! Requires IANA tzdata installed at /usr/share/zoneinfo and zdump with -i support.
#[allow(dead_code)]
#[path = "../src/schedule/calendar/civil.rs"]
mod civil;

use std::{collections::{BTreeMap, HashMap}, env, fs, process::Command};

fn offset(text: &str) -> i32 {
    let (sign, digits) = text.split_at(1);
    let hours: i32 = digits[..2].parse().unwrap();
    let minutes: i32 = digits.get(2..4).unwrap_or("0").parse().unwrap();
    let seconds: i32 = digits.get(4..6).unwrap_or("0").parse().unwrap();
    (hours * 3600 + minutes * 60 + seconds) * if sign == "-" { -1 } else { 1 }
}

fn main() {
    let source = fs::read_to_string(env::args_os().nth(1).unwrap_or("/usr/share/zoneinfo/tzdata.zi".into())).unwrap();
    let version = source.lines().next().unwrap().strip_prefix("# version ").unwrap();
    let mut zones = BTreeMap::new();
    let mut unique = HashMap::<Vec<u8>, u32>::new();
    let mut records = Vec::new();
    for line in source.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let name = match fields.as_slice() {
            ["Z" | "Zone", name, ..] | ["L" | "Link", _, name] => *name,
            _ => continue,
        };
        let output = Command::new("zdump").args(["-i", "-c", "1970,2101", name]).output().unwrap();
        assert!(output.status.success(), "{name}");
        let report = String::from_utf8(output.stdout).unwrap();
        let mut lines = report.lines().filter(|line| line.contains('\t'));
        let first = lines.next().unwrap();
        let initial = offset(first.split_whitespace().nth(2).unwrap());
        let mut list = Vec::new();
        let mut previous = initial;
        for line in lines {
            let mut fields = line.split_whitespace();
            let day = civil::date(fields.next().unwrap()).unwrap();
            let time = civil::clock(fields.next().unwrap()).unwrap();
            let next = offset(fields.next().unwrap());
            let utc = day * civil::DAY + time - i64::from(next);
            if next != previous {
                list.push((utc, next));
                previous = next;
            }
        }
        let mut encoded = initial.to_le_bytes().to_vec();
        encoded.extend(u16::try_from(list.len()).unwrap().to_le_bytes());
        for (utc, next) in list {
            encoded.extend(utc.to_le_bytes());
            encoded.extend(next.to_le_bytes());
        }
        let pointer = *unique.entry(encoded.clone()).or_insert_with(|| {
            let pointer = u32::try_from(records.len()).unwrap();
            records.extend(encoded);
            pointer
        });
        zones.insert(name, pointer);
    }
    let mut names = Vec::new();
    for (name, pointer) in zones {
        names.push(u8::try_from(name.len()).unwrap());
        names.extend(name.as_bytes());
        names.extend(pointer.to_le_bytes());
    }
    let mut out = vec![u8::try_from(version.len()).unwrap()];
    out.extend(version.as_bytes());
    out.extend(u32::try_from(names.len()).unwrap().to_le_bytes());
    out.extend(names);
    out.extend(records);
    fs::write("src/schedule/calendar/tzdb.bin", out).unwrap();
}
