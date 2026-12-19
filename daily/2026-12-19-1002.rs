// Store an optional number and print it with a fallback if empty
let item = Some(42);
let val = item.unwrap_or(0);
println!("{}", val);