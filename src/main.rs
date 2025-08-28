// Step 1 - Generate a Random Number
// Step 2 - Take User Guess as input
// Step 3 - Compare Random Number with User Guess
use rand::Rng;
// use std::io;

fn main() {
    let mut tries: u32 = 0;
    let mut min = 1;
    let mut max = 100;
    //Step 1
    let random_number: u32 = rand::thread_rng().gen_range(1..=100);
    // Step 2
    println!("Welcome To The Guessing Game!\n");
    loop {
        // let mut user_guess: String = String::new();

        println!("Enter Your Guess: (1-100)");
        // io::stdin()
        //     .read_line(&mut user_guess)
        //     .expect("There was an error reading input.");
        let user_guess: u32 = rand::thread_rng().gen_range(min..=max);

        // if user_guess.trim() == "quit" {
        //     println!("Quitting...");
        //     break;
        // }
        // let user_guess: u32 = match user_guess.trim().parse() {
        //     Ok(num) => num,
        //     Err(_) => {
        //         println!("Invalid input. Please enter a number between 1 and 100.");
        //         continue;
        //     }
        // };
        tries = tries + 1;
        // Step 3
        match user_guess.cmp(&random_number) {
            std::cmp::Ordering::Less => {
                println!("{user_guess} Too Low!");
                min = user_guess + 1;
            }
            std::cmp::Ordering::Greater => {
                println!("{user_guess} Too High!");
                max = user_guess - 1;
            }
            std::cmp::Ordering::Equal => {
                println!("{random_number} Correct!");
                println!("You took {} tries!", tries);
                break;
            }
        }
    }
}
