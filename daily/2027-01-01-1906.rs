// Defines an enum for light colors and prints a message based on the choice.
enum Light { Red, Green }
let signal = Light::Red;
match signal { Light::Red => println!("Stop!"), Light::Green => println!("Go!") }