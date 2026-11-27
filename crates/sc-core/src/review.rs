//! FSRS-5 复习排程：纯函数、无时钟、无持久化。

use std::fmt;

const DAY_MS: u64 = 86_400_000;
const DECAY: f64 = -0.5;
const FACTOR: f64 = 19.0 / 81.0;
const DEFAULT_RETENTION: f64 = 0.9;
const MAX_INTERVAL_DAYS: u32 = 36_500;

/// FSRS-5 默认权重。
pub const FSRS5_WEIGHTS: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925,
    1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];

/// 四档复习评级。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewRating {
    /// 完全忘记。
    Again,
    /// 有困难但想起。
    Hard,
    /// 正常掌握。
    Good,
    /// 非常轻松。
    Easy,
}

impl ReviewRating {
    /// 解析稳定文本。
    pub fn parse(value: &str) -> Result<ReviewRating, ReviewError> {
        match value {
            "again" | "forgot" => Ok(ReviewRating::Again),
            "hard" | "fuzzy" => Ok(ReviewRating::Hard),
            "good" => Ok(ReviewRating::Good),
            "easy" => Ok(ReviewRating::Easy),
            _ => Err(ReviewError::new("review.invalid_rating", "rating")),
        }
    }

    /// FSRS 权重索引（评级 1..=4）。
    pub fn value(self) -> u8 {
        match self {
            ReviewRating::Again => 1,
            ReviewRating::Hard => 2,
            ReviewRating::Good => 3,
            ReviewRating::Easy => 4,
        }
    }
}

/// 可持久化的记忆状态。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReviewMemory {
    /// 稳定度，单位为天。
    pub stability: f64,
    /// 难度，范围 1..=10。
    pub difficulty: f64,
    /// 复习次数。
    pub reps: u32,
    /// 遗忘次数。
    pub lapses: u32,
    /// 上次复习时间（毫秒）。
    pub last_review_ms: u64,
}

impl ReviewMemory {
    /// 尚未复习的初始状态。
    pub const fn new() -> Self {
        Self {
            stability: 0.0,
            difficulty: 0.0,
            reps: 0,
            lapses: 0,
            last_review_ms: 0,
        }
    }
}

impl Default for ReviewMemory {
    fn default() -> Self {
        Self::new()
    }
}

/// 一次排程结果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReviewUpdate {
    /// 更新后的记忆状态。
    pub memory: ReviewMemory,
    /// 距下次复习的天数。
    pub interval_days: u32,
    /// 复习时的可提取概率。
    pub retrievability: f64,
    /// 下次到期时间（毫秒）。
    pub due_at_ms: u64,
}

/// 排程错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewError {
    /// 稳定错误码。
    pub code: &'static str,
    /// 失败字段。
    pub field: &'static str,
}

impl ReviewError {
    const fn new(code: &'static str, field: &'static str) -> Self {
        Self { code, field }
    }
}

impl fmt::Display for ReviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} ({})", self.code, self.field)
    }
}

impl std::error::Error for ReviewError {}

/// 计算一次 FSRS-5 排程。
///
/// `elapsed_days` 由调用方根据可信时钟计算；首次复习传 `0`。
pub fn schedule_review(
    previous: Option<&ReviewMemory>,
    rating: ReviewRating,
    elapsed_days: f64,
    now_ms: u64,
    desired_retention: Option<f64>,
) -> Result<ReviewUpdate, ReviewError> {
    let retention = desired_retention.unwrap_or(DEFAULT_RETENTION);
    if !(0.7..=0.99).contains(&retention) {
        return Err(ReviewError::new(
            "review.invalid_retention",
            "desired_retention",
        ));
    }
    if !elapsed_days.is_finite() || elapsed_days < 0.0 {
        return Err(ReviewError::new("review.invalid_elapsed", "elapsed_days"));
    }
    let mut memory = previous.copied().unwrap_or_default();
    let retrievability;
    if memory.reps == 0 || memory.stability <= 0.0 {
        memory.stability = initial_stability(rating);
        memory.difficulty = initial_difficulty(rating);
        retrievability = 1.0;
    } else {
        retrievability = forgetting_curve(memory.stability, elapsed_days);
        memory.difficulty = next_difficulty(memory.difficulty, rating);
        memory.stability =
            next_stability(memory.stability, memory.difficulty, retrievability, rating);
    }
    memory.reps = memory.reps.saturating_add(1);
    memory.last_review_ms = now_ms;
    if matches!(rating, ReviewRating::Again) && elapsed_days > 0.0 {
        memory.lapses = memory.lapses.saturating_add(1);
    }
    memory.difficulty = memory.difficulty.clamp(1.0, 10.0);
    memory.stability = memory.stability.clamp(0.01, 36_500.0);
    let interval_days = next_interval_days(memory.stability, retention);
    let due_at_ms = now_ms.saturating_add(u64::from(interval_days).saturating_mul(DAY_MS));
    Ok(ReviewUpdate {
        memory,
        interval_days,
        retrievability,
        due_at_ms,
    })
}

fn initial_stability(rating: ReviewRating) -> f64 {
    FSRS5_WEIGHTS[usize::from(rating.value().saturating_sub(1))]
}

fn initial_difficulty(rating: ReviewRating) -> f64 {
    initial_difficulty_for_grade(rating.value())
}

fn initial_difficulty_for_grade(grade: u8) -> f64 {
    let exponent = FSRS5_WEIGHTS[5] * (f64::from(grade) - 1.0);
    FSRS5_WEIGHTS[4] - exponent.exp() + 1.0
}

fn next_difficulty(difficulty: f64, rating: ReviewRating) -> f64 {
    let delta = f64::from(rating.value()) - 3.0;
    let next = FSRS5_WEIGHTS[7] * initial_difficulty_for_grade(4)
        + (1.0 - FSRS5_WEIGHTS[7]) * (difficulty - FSRS5_WEIGHTS[6] * delta);
    next.clamp(1.0, 10.0)
}

fn next_stability(
    stability: f64,
    difficulty: f64,
    retrievability: f64,
    rating: ReviewRating,
) -> f64 {
    if matches!(rating, ReviewRating::Again) {
        return FSRS5_WEIGHTS[11]
            * difficulty.powf(-FSRS5_WEIGHTS[12])
            * ((stability + 1.0).powf(FSRS5_WEIGHTS[13]) - 1.0)
            * (FSRS5_WEIGHTS[14] * (1.0 - retrievability)).exp();
    }
    let hard_penalty = if matches!(rating, ReviewRating::Hard) {
        FSRS5_WEIGHTS[15]
    } else {
        1.0
    };
    let easy_bonus = if matches!(rating, ReviewRating::Easy) {
        FSRS5_WEIGHTS[16]
    } else {
        1.0
    };
    stability
        * (1.0
            + FSRS5_WEIGHTS[8].exp()
                * (11.0 - difficulty)
                * stability.powf(-FSRS5_WEIGHTS[9])
                * ((1.0 - retrievability) * FSRS5_WEIGHTS[10]).exp_m1()
                * hard_penalty
                * easy_bonus)
}

fn forgetting_curve(stability: f64, elapsed_days: f64) -> f64 {
    (1.0 + FACTOR * elapsed_days / stability.max(0.01)).powf(DECAY)
}

fn next_interval_days(stability: f64, desired_retention: f64) -> u32 {
    let raw = stability / FACTOR * (desired_retention.powf(1.0 / DECAY) - 1.0);
    raw.ceil().clamp(1.0, f64::from(MAX_INTERVAL_DAYS)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_review_rating_intervals_are_monotonic() {
        let mut previous = 0;
        for rating in [
            ReviewRating::Again,
            ReviewRating::Hard,
            ReviewRating::Good,
            ReviewRating::Easy,
        ] {
            let update = match schedule_review(None, rating, 0.0, 1_700_000_000_000, None) {
                Ok(update) => update,
                Err(error) => panic!("{error}"),
            };
            if !matches!(rating, ReviewRating::Again) {
                assert!(update.interval_days >= previous);
            }
            previous = update.interval_days;
        }
    }

    #[test]
    fn forgetting_increases_lapses_and_shortens_interval() {
        let first = match schedule_review(None, ReviewRating::Good, 0.0, 1_700_000_000_000, None) {
            Ok(update) => update,
            Err(error) => panic!("{error}"),
        };
        let forgotten = match schedule_review(
            Some(&first.memory),
            ReviewRating::Again,
            10.0,
            1_700_864_000_000,
            None,
        ) {
            Ok(update) => update,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(forgotten.memory.lapses, 1);
        assert!(forgotten.interval_days <= first.interval_days.max(2));
    }

    #[test]
    fn scheduling_is_deterministic() {
        let first = schedule_review(None, ReviewRating::Good, 0.0, 10_000, None);
        let second = schedule_review(None, ReviewRating::Good, 0.0, 10_000, None);
        assert_eq!(first, second);
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        assert_eq!(
            schedule_review(None, ReviewRating::Good, -1.0, 0, None).map_err(|error| error.code),
            Err("review.invalid_elapsed")
        );
        assert_eq!(
            schedule_review(None, ReviewRating::Good, 0.0, 0, Some(0.5))
                .map_err(|error| error.code),
            Err("review.invalid_retention")
        );
    }
}
