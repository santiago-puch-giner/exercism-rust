pub fn reverse(input: &str) -> String {
    let rev_iter = input.chars().rev();
    let rev_string: String = rev_iter.collect();
    rev_string
}
