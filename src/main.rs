use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("Hello, world!");
    println!("Welcome to the Guessing Game!");

    let sec_number = rand::thread_rng().gen_range(1..=100);
    
    loop {
        println!("Please input your number");

        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("Failed to read the line");

        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        println!("You guessed: {guess} ");


        match guess.cmp(&sec_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
