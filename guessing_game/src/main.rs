use colored::*;
use rand::Rng; // Rng is a trait
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Starting the guessing game!");

    // initialising a mutable string
    let mut guess = String::new();
    let secret_number: u32 = rand::thread_rng().gen_range(1, 101);
    println!("secret:{}", secret_number);

    // taking string input and appending to a mutable string buffer (guess)
    // handling the error using .expect()
    loop {
        println!("Input your guess:");
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // converting the guess string to a number
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // comparing
        match guess.cmp(&secret_number) {
            Ordering::Greater => println!("{}", "Too big".red()),
            Ordering::Less => print!("{}", "Too small".red()),
            Ordering::Equal => {
                println!("{}", "You win!".green());
                break;
            }
        }
    }
}
