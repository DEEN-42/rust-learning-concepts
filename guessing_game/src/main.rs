use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_no: i32 = rand::random_range(1..=100);

    // println!("The secret number is: {}", secret_no);
    loop {
        println!("Please input your guess.");

        let mut guess: String = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read user input");

        //variable shadowing: same variable name but different type, can be done in rust
        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please input a valid number!");
                continue;
            }
        };

        match guess.cmp(&secret_no) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal =>{
                println!("You win!");
                break;
            } 
        }

        // println!("You guessed: {}", guess);
    }
}
