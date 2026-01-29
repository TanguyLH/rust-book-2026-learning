use rand::Rng;
use std::io;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");

    let mut guess = String::new();

    let secret_number = rand::rng().random_range(1..100);
    let guess_count = 3;
    let mut found = false;
    let mut i: i8 = 0;
    while i < guess_count && !found {
        println!("Try n°{}", i + 1);
        match io::stdin().read_line(&mut guess) {
            Err(error) => println!("Coudln't read your guess. Error: {error}"),
            Ok(_) => (),
        }
        let mut int_guess: i16 = 0;
        match guess.trim().parse::<i16>() {
            Ok(res) => int_guess = res,
            Err(error) => println!("Error: {error}"),
        }
        if guess == secret_number.to_string() {
            println!("yaaaaasss");
            found = true;
        } else {
            println!(
                "You're {} !",
                if int_guess > secret_number {
                    "too high"
                } else {
                    "too low"
                }
            );
            let remaining = guess_count - (i + 1);
            if remaining == 0 {
                println!("You lost ! the secret_number was {secret_number}");
            } else {
                println!("{} tries remaining", remaining);
            }
        }
        i += 1;
    }
}
