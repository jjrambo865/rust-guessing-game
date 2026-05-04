use crate::enums::{GameOutcome, GuessResult, Hint, Level};
use std::io::{self, BufRead, Write};

pub fn select_level() -> Level {
    println!("\n  Select difficulty:");
    println!("  1 — Easy   (0 to 100)");
    println!("  2 — Medium (100 to 1000)");
    println!("  3 — Hard   (1000 to 10000)");
    loop {
        print!("\n  Enter 1, 2 or 3: ");
        io::stdout().flush().ok();
        match read_line().trim() {
            "1" => return Level::Easy,
            "2" => return Level::Medium,
            "3" => return Level::Hard,
            _ => println!("  Invalid. Enter 1, 2 or 3."),
        }
    }
}

pub fn play(level: Level, secret: u32) {
    let (low, high) = level.range();
    let max = level.max_attempts();
    println!(
        "\n  {} — {} to {}  |  {} attempts\n",
        level_label(&level),
        low,
        high,
        max
    );

    for attempt in 1..=max {
        print!("  Your guess: ");
        io::stdout().flush().ok();

        let guess = match read_line().trim().parse::<u32>() {
            Ok(n) => n,
            Err(_) => {
                println!("  Please enter a valid number.");
                continue;
            }
        };

        let result = match guess.cmp(&secret) {
            std::cmp::Ordering::Equal => GuessResult::Correct,
            std::cmp::Ordering::Less => GuessResult::TooLow,
            std::cmp::Ordering::Greater => GuessResult::TooHigh,
        };

        let left = max - attempt;
        let hint = hint_text(&result, guess, secret, high - low);
        println!("  {}{}  ({} left)", direction_text(&result), hint, left);

        match result {
            GuessResult::Correct => {
                print_outcome(GameOutcome::Won {
                    attempts_used: attempt,
                });
                return;
            }
            _ if attempt == max => {
                print_outcome(GameOutcome::Lost { secret });
                return;
            }
            _ => {}
        }
    }
}

fn direction_text(r: &GuessResult) -> &'static str {
    match r {
        GuessResult::TooLow => "Too low! ",
        GuessResult::TooHigh => "Too high!",
        GuessResult::Correct => "Correct! ",
    }
}

fn hint_text(result: &GuessResult, guess: u32, secret: u32, range: u32) -> String {
    if *result == GuessResult::Correct {
        return String::new();
    }
    let label = match Hint::from_distance(secret.abs_diff(guess), range) {
        Hint::VeryFar => "very far off",
        Hint::Far => "quite far",
        Hint::Warm => "getting warm",
        Hint::Close => "close!",
        Hint::VeryClose => "very close!",
    };
    format!("  — {}", label)
}

fn print_outcome(outcome: GameOutcome) {
    println!();
    match outcome {
        GameOutcome::Won { attempts_used } => {
            println!("  You won in {} attempt(s)!", attempts_used)
        }
        GameOutcome::Lost { secret } => {
            println!("  The number was {}. Better luck next time!", secret)
        }
    }
    println!();
}

fn level_label(level: &Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Medium => "Medium",
        Level::Hard => "Hard",
    }
}

fn read_line() -> String {
    io::stdin()
        .lock()
        .lines()
        .next()
        .and_then(|l| l.ok())
        .unwrap_or_default()
}
