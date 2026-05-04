#[derive(Debug, Clone, PartialEq)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

impl Level {
    pub fn range(&self) -> (u32, u32) {
        match self {
            Level::Easy => (0, 100),
            Level::Medium => (100, 1_000),
            Level::Hard => (1_000, 10_000),
        }
    }

    pub fn max_attempts(&self) -> u32 {
        10
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GuessResult {
    TooLow,
    TooHigh,
    Correct,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hint {
    VeryFar,
    Far,
    Warm,
    Close,
    VeryClose,
}

impl Hint {
    pub fn from_distance(distance: u32, range_size: u32) -> Self {
        match (distance * 100) / range_size.max(1) {
            p if p > 50 => Hint::VeryFar,
            p if p > 25 => Hint::Far,
            p if p > 10 => Hint::Warm,
            p if p > 5 => Hint::Close,
            _ => Hint::VeryClose,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameOutcome {
    Won { attempts_used: u32 },
    Lost { secret: u32 },
}
