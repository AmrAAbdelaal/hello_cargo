use std::io;

fn main() {
    let mut input = String::new();
    println!("Enter a number:");
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let input = input.trim();
    let number: i32 = input.parse().expect("Please enter a valid number");
    println!("The number is: {}", number);


}
