mod enums;
mod game;

use rand::Rng;

fn main() {
    println!("\n  ══════════════════════════");
    println!("       Guessing Game");
    println!("  ══════════════════════════");

    let level = game::select_level();
    let (low, high) = level.range();
    let secret = rand::thread_rng().gen_range(low..high);

    game::play(level, secret);
}
