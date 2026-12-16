// Use when processing a collection where you want to short-circuit and abort on the first error.
let numbers: Result<Vec<i32>, _> = raw_strings
    .iter()
    .map(|s| s.parse::<i32>())
    .collect();