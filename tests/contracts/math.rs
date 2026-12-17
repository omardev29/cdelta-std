use cdelta_std::math::{MathError, checked_add, checked_div, checked_mul};

use crate::Seed;

macro_rules! contract {
    ($module:ident, $ty:ty) => {
        mod $module {
            use super::*;
            type N = $ty;

            #[test]
            fn add_zero_left() {
                assert_eq!(checked_add(0, N::MAX), Ok(N::MAX));
            }
            #[test]
            fn add_zero_right() {
                assert_eq!(checked_add(N::MIN, 0), Ok(N::MIN));
            }
            #[test]
            fn add_to_exact_limit() {
                assert_eq!(checked_add(N::MAX - 1, 1), Ok(N::MAX));
            }
            #[test]
            fn add_above_limit() {
                assert_eq!(checked_add(N::MAX, 1), Err(MathError::Overflow));
            }
            #[test]
            fn add_two_maxima() {
                assert_eq!(checked_add(N::MAX, N::MAX), Err(MathError::Overflow));
            }
            #[test]
            fn add_matches_reference_for_generated_pairs() {
                let mut seed = Seed::new();
                for _ in 0..128 {
                    let a = seed.next(u64::MAX) as N;
                    let b = seed.next(u64::MAX) as N;
                    assert_eq!(
                        checked_add(a, b),
                        a.checked_add(b).ok_or(MathError::Overflow)
                    );
                }
            }

            #[test]
            fn multiply_by_zero_left() {
                assert_eq!(checked_mul(0, N::MAX), Ok(0));
            }
            #[test]
            fn multiply_by_zero_right() {
                assert_eq!(checked_mul(N::MIN, 0), Ok(0));
            }
            #[test]
            fn multiply_by_one_left() {
                assert_eq!(checked_mul(1, N::MIN), Ok(N::MIN));
            }
            #[test]
            fn multiply_by_one_right() {
                assert_eq!(checked_mul(N::MAX, 1), Ok(N::MAX));
            }
            #[test]
            fn multiply_small_positive_values() {
                assert_eq!(checked_mul(3 as N, 7), Ok(21));
            }
            #[test]
            fn multiply_above_limit() {
                assert_eq!(checked_mul(N::MAX, 2), Err(MathError::Overflow));
            }
            #[test]
            fn multiply_below_limit() {
                assert_eq!(checked_mul(N::MAX / 2, 2), Ok(N::MAX - 1));
            }
            #[test]
            fn multiply_matches_reference_for_generated_pairs() {
                let mut seed = Seed::new();
                for _ in 0..128 {
                    let a = seed.next(u64::MAX) as N;
                    let b = seed.next(9) as N;
                    assert_eq!(
                        checked_mul(a, b),
                        a.checked_mul(b).ok_or(MathError::Overflow)
                    );
                }
            }

            #[test]
            fn divide_by_one() {
                assert_eq!(checked_div(N::MIN, 1), Ok(N::MIN));
            }
            #[test]
            fn divide_self() {
                assert_eq!(checked_div(N::MAX, N::MAX), Ok(1));
            }
            #[test]
            fn divide_zero_numerator() {
                assert_eq!(checked_div(0, N::MAX), Ok(0));
            }
            #[test]
            fn divide_by_zero() {
                assert_eq!(checked_div(N::MAX, 0), Err(MathError::ZeroDivisor));
            }
            #[test]
            fn divide_zero_by_zero() {
                assert_eq!(checked_div(0 as N, 0), Err(MathError::ZeroDivisor));
            }
            #[test]
            fn divide_truncates_fraction() {
                assert_eq!(checked_div(11 as N, 2), Ok(5));
            }
            #[test]
            fn divide_small_numerator() {
                assert_eq!(checked_div(1, N::MAX), Ok(0));
            }
            #[test]
            fn divide_matches_reference_for_generated_pairs() {
                let mut seed = Seed::new();
                for _ in 0..128 {
                    let a = seed.next(u64::MAX) as N;
                    let b = seed.next(u64::MAX) as N;
                    let error = if b == 0 {
                        MathError::ZeroDivisor
                    } else {
                        MathError::Overflow
                    };
                    assert_eq!(checked_div(a, b), a.checked_div(b).ok_or(error));
                }
            }
        }
    };
}

contract!(signed_8, i8);
contract!(signed_16, i16);
contract!(signed_32, i32);
contract!(signed_64, i64);
contract!(unsigned_8, u8);
contract!(unsigned_16, u16);
contract!(unsigned_32, u32);
contract!(unsigned_64, u64);
contract!(native_unsigned, usize);

macro_rules! signed_edges {
    ($module:ident, $ty:ty) => {
        mod $module {
            use super::*;
            type N = $ty;
            #[test]
            fn add_below_minimum() {
                assert_eq!(checked_add(N::MIN, -1), Err(MathError::Overflow));
            }
            #[test]
            fn opposite_signs_cancel() {
                assert_eq!(checked_add(N::MAX, -N::MAX), Ok(0));
            }
            #[test]
            fn multiply_minimum_by_negative_one() {
                assert_eq!(checked_mul(N::MIN, -1), Err(MathError::Overflow));
            }
            #[test]
            fn multiply_two_negatives() {
                assert_eq!(checked_mul(-3 as N, -7), Ok(21));
            }
            #[test]
            fn divide_minimum_by_negative_one() {
                assert_eq!(checked_div(N::MIN, -1), Err(MathError::Overflow));
            }
            #[test]
            fn divide_negative_rounds_toward_zero() {
                assert_eq!(checked_div(-11 as N, 2), Ok(-5));
            }
        }
    };
}
signed_edges!(edges_i8, i8);
signed_edges!(edges_i16, i16);
signed_edges!(edges_i32, i32);
signed_edges!(edges_i64, i64);
