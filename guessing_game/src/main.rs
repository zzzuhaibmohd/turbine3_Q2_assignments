use std::cmp::Ordering;
use std::io::{self, Write};

use rand::Rng;

const MAX_GUESSES: u32 = 5;
const LOW: u32 = 1;
const HIGH: u32 = 100;

fn main() {
    println!();
    println!("Guess the number");
    println!("----------------");
    println!();
    println!(
        "I'm thinking of a number from {} to {}. You get {} guesses.",
        LOW, HIGH, MAX_GUESSES
    );
    println!("Wrong type or out-of-range input doesn't count.\n");

    let secret = rand::thread_rng().gen_range(LOW..=HIGH);
    let mut guesses_used = 0u32;
    let mut last_guess: Option<u32> = None;

    loop {
        if guesses_used >= MAX_GUESSES {
            println!("No guesses left. The number was {}.\n", secret);
            break;
        }

        let left = MAX_GUESSES - guesses_used;
        println!(
            "Guess {} of {} ({} left):",
            guesses_used + 1,
            MAX_GUESSES,
            left
        );

        let line = match read_line() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("read error: {e}");
                break;
            }
        };

        if line.is_empty() {
            println!("Enter a number.\n");
            continue;
        }

        let n: u32 = match line.parse() {
            Ok(v) => v,
            Err(_) => {
                println!("Not an integer. Example: 42\n");
                continue;
            }
        };

        if !(LOW..=HIGH).contains(&n) {
            println!("Stay between {} and {}.\n", LOW, HIGH);
            continue;
        }

        guesses_used += 1;
        println!("You picked {}.", n);

        match n.cmp(&secret) {
            Ordering::Equal => {
                let pl = if guesses_used == 1 { "" } else { "es" };
                println!();
                println!(
                    "Got it in {} guess{}. It was {}.\n",
                    guesses_used, pl, secret
                );
                break;
            }
            Ordering::Less => {
                println!("Too low.");
                warmer_hint(last_guess, n, secret);
                last_guess = Some(n);
            }
            Ordering::Greater => {
                println!("Too high.");
                warmer_hint(last_guess, n, secret);
                last_guess = Some(n);
            }
        }

        if guesses_used >= MAX_GUESSES {
            println!();
            println!("No guesses left. The number was {}.\n", secret);
            break;
        }

        println!();
    }
}

fn read_line() -> io::Result<String> {
    print!("> ");
    io::stdout().flush()?;

    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    Ok(buf.trim().to_string())
}

fn warmer_hint(prev: Option<u32>, guess: u32, secret: u32) {
    let Some(p) = prev else {
        return;
    };

    let before = p.abs_diff(secret);
    let now = guess.abs_diff(secret);

    let line = if now < before {
        "Closer than your last guess."
    } else if now > before {
        "Farther than your last guess."
    } else {
        "About the same distance as before; try a bigger step."
    };

    println!("{}", line);
}
