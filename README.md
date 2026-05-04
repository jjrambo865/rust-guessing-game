# Guessing Game — Idiomatic Rust

A number guessing game built with enum-driven design and exhaustive match.
No raw strings in logic. No if-else chains. No infinite loops.

## What makes this different

- Every concept is an enum — `Level`, `GuessResult`, `Hint`, `GameOutcome`
- All control flow uses `match` — the compiler enforces every case is handled
- The `for` loop over attempts replaces a `while true` — it cannot run forever
- Three difficulty levels with a percentage-based proximity hint system

## File structure

- `enums.rs` — all data types and their behaviour
- `game.rs` — level selection, game loop, display logic
- `main.rs` — entry point, random number generation

## Difficulty levels

| Level  | Range         | Attempts |
|--------|---------------|----------|
| Easy   | 0 – 100       | 10       |
| Medium | 100 – 1000    | 10       |
| Hard   | 1000 – 10000  | 10       |

## Running

```bash
cargo run
```