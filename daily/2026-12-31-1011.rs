// Checks if a value is present inside an Option and prints it.
let number = Some(5);
if let Some(n) = number {
    println!("Number is {}", n);
}