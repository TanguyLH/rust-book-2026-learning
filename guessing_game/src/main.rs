use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn follow_up(remaining: i8, secret_number: i16) {
    if remaining == 0 {
        println!("You lost ! the secret_number was {secret_number}");
    } else {
        println!("{} tries remaining", remaining);
    }
}

fn main() {
    println!("Welcome to Guess The Number!");
    println!("Please input your guess.");

    let secret_number = rand::rng().random_range(1..100);

    let guess_count = 3;
    let mut found = false;
    let mut i: i8 = 1;

    while i <= guess_count && !found {
        let mut guess = String::new();
        let int_guess: i16;

        println!("Try n°{}", i);

        match io::stdin().read_line(&mut guess) {
            Err(error) => {
                println!("Coudln't read your guess. Error: {error}");
                continue;
            }
            Ok(_) => match guess.trim().parse() {
                Ok(res) => int_guess = res,
                Err(error) => {
                    println!("Error: {error}. Please input a valid number between 0 and 100");
                    continue;
                }
            },
        }

        match int_guess.cmp(&secret_number) {
            Ordering::Less => println!("You're too low!"),
            Ordering::Greater => println!("You're too high "),
            Ordering::Equal => {
                println!("yaaaaasss");
                found = true;
            }
        }

        if !found {
            follow_up(guess_count - i, secret_number);
        }

        i += 1;
    }
}
