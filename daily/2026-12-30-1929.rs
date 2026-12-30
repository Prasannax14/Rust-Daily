// Define traffic light colors and print a message for the red light
enum Light { Red, Green }
let light = Light::Red;
match light { Light::Red => println!("Stop!"), Light::Green => println!("Go!") }