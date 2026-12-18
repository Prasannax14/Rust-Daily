// Define two colors and print a message based on the chosen one.
enum Color { Red, Blue }
let c = Color::Red;
match c { Color::Red => println!("Red"), Color::Blue => println!("Blue") }