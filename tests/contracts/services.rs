use cdelta_std::{cli, random, schedule, task, thread, time, watchsys};

#[test]
fn signed_flag_diagnostic() {
    assert!(
        cli::parse_value::<i8>("number", "i8", "128")
            .unwrap_err()
            .to_string()
            .contains("number")
    );
}
#[test]
fn cli_float_rejects_nonfinite() {
    assert!(cli::parse_f32("limit", "float", "inf").is_err());
}
#[test]
fn cli_float_preserves_sign() {
    assert!(
        cli::parse_f64("limit", "float", "-0.0")
            .unwrap()
            .is_sign_negative()
    );
}
#[test]
fn random_collapsed_integer_range() {
    assert_eq!(random::integer(7, 7, 3), Ok(7));
}
#[test]
fn random_collapsed_float_grid() {
    assert_eq!(random::float(1.25, 1.25, 0.1), Ok(1.25));
}
#[test]
fn random_rejects_nan_step() {
    assert_eq!(
        random::float(0.0, 10.0, f64::NAN),
        Err(random::RandomError::InvalidRange)
    );
}
#[test]
fn random_rejects_infinite_bounds() {
    assert!(random::float(f64::INFINITY, 0.0, 1.0).is_err());
}
#[test]
fn seeded_random_stays_on_requested_integer_grid() {
    let mut seed = crate::Seed::new();
    let step = (seed.next(17) + 1) as i64;
    let mut rng = random::Rng::seeded(seed.next(u64::MAX));
    for _ in 0..512 {
        let value = rng.integer(99, -13, -step).unwrap();
        assert!((-13..=99).contains(&value));
        assert_eq!((value + 13) % step, 0);
    }
}
#[test]
fn schedule_rejects_zero_integer_interval() {
    assert!(schedule::every_int(0).is_err());
}
#[test]
fn schedule_rejects_extreme_interval() {
    assert!(schedule::every_int(i64::MAX).is_err());
}
#[test]
fn schedule_timestamp_epoch() {
    assert_eq!(schedule::timestamp("1970-01-01T00:00:00Z").unwrap(), 0);
}
#[test]
fn schedule_timestamp_rejects_invalid_date() {
    assert!(schedule::timestamp("2027-02-29T00:00:00Z").is_err());
}
#[test]
fn empty_schedule_has_no_work() {
    assert_eq!(schedule::Planner::new(None).unwrap().take().unwrap(), None);
}
#[test]
fn sleep_rejects_negative() {
    assert_eq!(time::sleep_int(-1), Err(time::TimeError));
}
#[test]
fn sleep_rejects_nan() {
    assert_eq!(time::sleep(f64::NAN), Err(time::TimeError));
}
#[test]
fn sleep_accepts_zero() {
    assert_eq!(time::sleep_int(0), Ok(()));
}
#[test]
fn clock_is_monotonic() {
    let before = time::monotonic_now();
    assert!(time::monotonic_now() >= before);
}
#[test]
fn task_returns_completed_result() {
    assert_eq!(task::run(async { Err::<i32, _>("closed") }), Err("closed"));
}
#[test]
fn task_resumes_after_two_yields() {
    assert_eq!(
        task::run(async {
            task::yield_now().await;
            task::yield_now().await;
            7
        }),
        7
    );
}
#[test]
fn thread_transfers_owned_result() {
    let text = "worker".to_owned();
    assert_eq!(
        thread::spawn(move || text).unwrap().join().unwrap(),
        "worker"
    );
}
#[test]
fn watch_reports_creation_then_deletion() {
    let folder = super::files::Scratch::new();
    let path = folder.0.join("new");
    let mut watcher = watchsys::watch(&folder.0, false).unwrap();
    assert!(watcher.poll().unwrap().is_empty());
    std::fs::write(&path, b"text").unwrap();
    assert_eq!(watcher.poll().unwrap()[0].kind(), "created");
    std::fs::remove_file(path).unwrap();
    assert_eq!(watcher.poll().unwrap()[0].kind(), "deleted");
}
