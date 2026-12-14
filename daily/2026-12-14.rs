// Use when parsing a collection of strings and you want to fail fast on the first invalid element.
let ids: Vec<u64> = raw_ids
    .iter()
    .map(|s| s.parse())
    .collect::<Result<_, _>>()?;