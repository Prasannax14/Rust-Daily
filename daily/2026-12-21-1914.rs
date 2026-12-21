// Defines a traffic light enum and prints a message based on its value.
enum Light { Red, Green }
let light = Light::Red;
match light { Light::Red => println!("Stop!"), Light::Green => println!("Go!") }