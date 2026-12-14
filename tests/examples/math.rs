examples! {
    "math/";
    rounding => ("-3\n-2\n6.5\n", [".round()",".trunc()",".abs()"]);
    numeric_bounds => ("100\n130\n100\n", [".min(",".max(",".clamp("]);
    distance => ("5\n", [".sqrt()","f64"]);
    checked_arithmetic => ("counter full\n", ["cdelta_std::math::checked_add","Err("]);
    checked_division => ("144\nCannot divide by zero\n", ["cdelta_std::math::checked_mul","cdelta_std::math::checked_div"]);
}

pub(super) const FILES: &[&str] = EXAMPLE_FILES;
