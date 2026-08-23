/// Check a Luhn checksum.
///
/// The pseudo-formula is:
///     - Reverse digits
///     - Sum digits at odd positions (odd_sum)
///     - For digits at even positions (even_sum):
///         - Double them
///         - Sum tens and units
///         - Sum all transformed digits
///     - (odd_sum + even_sum) ends in zero
pub fn is_valid(code: &str) -> bool {
    let rev_digits: Result<Vec<u32>, ()> = code
        .chars()
        .rev()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_digit(10).ok_or(()))
        .collect();

    // If any character can't be parsed as a digit, invalid Luhn checksum
    let rev_digits = match rev_digits {
        Err(_) => return false,
        Ok(digits) => digits,
    };

    // At least two digits
    if rev_digits.len() < 2 {
        return false;
    }

    let odd_nums = rev_digits.iter().step_by(2);
    let even_nums = rev_digits.iter().skip(1).step_by(2);

    let odd_sum: u32 = odd_nums.sum();
    let even_sum: u32 = even_nums
        .map(|d| {
            let double = d * 2;
            (double / 10) + (double % 10)
        })
        .sum();

    (odd_sum + even_sum).is_multiple_of(10)
}
