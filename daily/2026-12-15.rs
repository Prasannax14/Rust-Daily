// Count the frequency of elements in a collection using the entry API.
let mut counts = std::collections::HashMap::new();
for item in items {
    *counts.entry(item).or_insert(0) += 1;
}