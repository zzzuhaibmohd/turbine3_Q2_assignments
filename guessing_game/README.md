# Number Guessing Game

A small command-line game written in Rust. The program picks a secret integer between **1** and **100**; you have **5** guesses to find it. After each wrong guess you get a short hint comparing your distance to the secret versus your previous guess.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable recommended), which installs `cargo` and `rustc`.

Verify your toolchain:

```bash
rustc --version
cargo --version
```

## Run the game

From the repository root:

```bash
cd guessing_game
cargo run
```

## How to play

1. Enter a whole number between **1** and **100** when prompted (`>`).
2. You have **5** valid guesses. The game tells you **Too low.** or **Too high.** after each wrong guess.
3. Starting with your **second** valid guess, you may see whether you moved **closer** or **farther** from the secret compared to your last guess.
4. **Invalid input does not use a guess**: non-integers, empty lines, and numbers outside **1–100** are rejected and you can try again.

## Sample output

Below is an example session.

```
Guess the number
----------------

I'm thinking of a number from 1 to 100. You get 5 guesses.
Wrong type or out-of-range input doesn't count.

Guess 1 of 5 (5 left):
> 50
You picked 50.
Too high.

Guess 2 of 5 (4 left):
> 25
You picked 25.
Too low.
Closer than your last guess.

Guess 3 of 5 (3 left):
> 37    
You picked 37.
Too high.
Farther than your last guess.

Guess 4 of 5 (2 left):
> 32
You picked 32.
Too high.
Closer than your last guess.

Guess 5 of 5 (1 left):
> 29
You picked 29.
Too high.
Closer than your last guess.

No guesses left. The number was 26.

```

## Project layout

```text
turbin3/
├── README.md                 # This file
├── .gitignore
└── guessing_game/
    ├── Cargo.toml            # Package manifest & dependencies
    ├── Cargo.lock            # Locked dependency versions
    └── src/
        └── main.rs           # Game logic
```

## Dependencies

- [`rand`](https://crates.io/crates/rand) — random secret number generation (`rand = "0.8.5"` as in [The Rust Programming Language](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html) guessing-game chapter).
