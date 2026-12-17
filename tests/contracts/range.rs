use cdelta_std::range::Range;

macro_rules! sequence {
    ($($name:ident: ($start:expr, $stop:expr, $step:expr) => [$($item:expr),*];)*) => { $(
        #[test] fn $name() {
            let range = Range::new($start, $stop, $step).unwrap();
            let expected: &[i64] = &[$($item),*];
            assert_eq!(range.len(), expected.len() as u64);
            assert_eq!(range.is_empty(), expected.is_empty());
            assert_eq!(range.into_iter().collect::<Vec<_>>(), expected);
            for (position, value) in expected.iter().copied().enumerate() {
                assert_eq!(range.index(value), Some(position as u64));
                assert_eq!(range.get(position as i64), Some(value));
                assert_eq!(range.get(position as i64 - expected.len() as i64), Some(value));
                assert!(range.contains(value));
            }
            assert_eq!(range.get(expected.len() as i64), None);
        }
    )* };
}
sequence! {
    forward_unit: (0, 4, 1) => [0, 1, 2, 3];
    backward_unit: (4, 0, -1) => [4, 3, 2, 1];
    exact_stop_forward: (0, 6, 2) => [0, 2, 4];
    overshoot_stop_forward: (0, 7, 3) => [0, 3, 6];
    exact_stop_backward: (8, 2, -2) => [8, 6, 4];
    overshoot_stop_backward: (8, 0, -3) => [8, 5, 2];
    only_negative_forward: (-6, -1, 2) => [-6, -4, -2];
    only_negative_backward: (-1, -6, -2) => [-1, -3, -5];
    crosses_zero_forward: (-3, 4, 3) => [-3, 0, 3];
    crosses_zero_backward: (3, -4, -3) => [3, 0, -3];
    wrong_direction_forward: (5, 0, 2) => [];
    wrong_direction_backward: (0, 5, -2) => [];
    equal_endpoints: (6, 6, 1) => [];
    maximal_positive_stride: (0, 1, i64::MAX) => [0];
    minimal_negative_stride: (0, -1, i64::MIN) => [0];
    near_positive_bound: (i64::MAX - 2, i64::MAX, 1) => [i64::MAX - 2, i64::MAX - 1];
    near_negative_bound: (i64::MIN + 2, i64::MIN, -1) => [i64::MIN + 2, i64::MIN + 1];
    negative_step_overflow_boundary: (i64::MAX, i64::MIN, i64::MIN) => [i64::MAX, -1];
}
#[test]
fn rejects_zero_step() {
    assert!(Range::new(0, 3, 0).is_none());
}
#[test]
fn index_rejects_nonmember() {
    assert_eq!(Range::new(0, 5, 2).unwrap().index(3), None);
}
#[test]
fn contains_rejects_stop() {
    assert!(!Range::new(0, 5, 1).unwrap().contains(5));
}
#[test]
fn minimum_index_is_outside_short_range() {
    assert_eq!(Range::new(0, 5, 1).unwrap().get(i64::MIN), None);
}
#[test]
fn full_width_length_is_unsigned() {
    assert_eq!(Range::new(i64::MIN, i64::MAX, 1).unwrap().len(), u64::MAX);
}
