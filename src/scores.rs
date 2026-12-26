//! The local high scores: the ten best runs, in `scores.txt` beside the
//! save (`save::Store`), and the ten best of those whose seed the player
//! asked for, in `scores-seeded.txt` (Chig). Plain text, one run a line, so it can be read
//! outside the game; lines that make no sense are skipped.

use crate::alien_script::SHIFTING;
use crate::game::{fmt_points, Game, RunState};
use crate::save::{Store, VERSION};

/// How many runs the list keeps.
pub const KEPT: usize = 10;
const TITLE: &str =
    "# Roguelike high scores: score, floor, turns, date (UTC), version, how it ended, victory, subject code";

/// What the line of a victory has after how it ended.
const VICTORY: &str = "victory";

/// Which high scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoreList {
    /// Runs whose seed nobody chose.
    Drawn,
    /// Runs from a typed-in code or `--seed=`.
    Seeded,
}

impl ScoreList {
    pub const ALL: [ScoreList; 2] = [ScoreList::Drawn, ScoreList::Seeded];

    /// The list a run goes on.
    pub fn of(game: &Game) -> ScoreList {
        if game.seeded {
            ScoreList::Seeded
        } else {
            ScoreList::Drawn
        }
    }

    fn file(self) -> &'static str {
        match self {
            ScoreList::Drawn => "scores.txt",
            ScoreList::Seeded => "scores-seeded.txt",
        }
    }
}

/// One finished run.
#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    pub score: f32,
    pub floor: u32,
    pub turns: u64,
    /// "2026-12-21".
    pub date: String,
    pub version: String,
    /// How it ended.
    pub cause: String,
    pub won: bool,
    /// The run's subject code; empty for a run from before 0.7.5.
    pub code: String,
}

impl Score {
    /// The run that just ended.
    pub fn of(game: &Game) -> Score {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Score {
            score: game.score,
            floor: game.depth,
            turns: game.player_turns,
            date: date(secs),
            version: VERSION.to_string(),
            // The list is read outside the game too, where nothing shifts.
            cause: game.cause_of_death.as_deref().unwrap_or("You died.").replace(SHIFTING, "?"),
            won: game.state == RunState::Won,
            code: game.subject_code().unwrap_or_default(),
        }
    }

    fn line(&self) -> String {
        let cause = self.cause.replace(['\t', '\n', '\r'], " ");
        let won = if self.won { VICTORY } else { "" };
        let Score { floor, turns, date, version, code, .. } = self;
        // Older versions wrote six fields, and a seventh on a victory only.
        let line = format!("{}\t{floor}\t{turns}\t{date}\t{version}\t{cause}\t{won}\t{code}", fmt_points(self.score));
        line.trim_end().to_string()
    }

    fn parse(line: &str) -> Option<Score> {
        let mut f = line.splitn(8, '\t').map(str::trim);
        Some(Score {
            score: f.next()?.parse().ok().filter(|s: &f32| s.is_finite())?,
            floor: f.next()?.parse().ok()?,
            turns: f.next()?.parse().ok()?,
            date: f.next()?.to_string(),
            version: f.next()?.to_string(),
            cause: f.next()?.to_string(),
            won: f.next() == Some(VICTORY),
            code: f.next().unwrap_or_default().to_string(),
        })
    }
}

/// The UTC day `secs` seconds after 1970 began, as "2026-12-21" (days to a
/// calendar date with years that start in March, so leap days come last).
fn date(secs: u64) -> String {
    let days = secs / 86_400 + 719_468;
    let era = days / 146_097;
    let doe = days % 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The scores in a file's text, best first (the older of two equal ones
/// first), at most `KEPT`.
fn parse(text: &str) -> Vec<Score> {
    let mut list: Vec<Score> = text.lines().filter_map(Score::parse).collect();
    list.sort_by(|a, b| b.score.total_cmp(&a.score));
    list.truncate(KEPT);
    list
}

impl Store {
    /// The high scores of a list, best first.
    pub fn scores(&self, list: ScoreList) -> Vec<Score> {
        self.read(list.file()).map(|b| parse(&String::from_utf8_lossy(&b))).unwrap_or_default()
    }

    /// Put a finished run on a list if it is good enough.
    pub fn add_score(&self, list: ScoreList, score: &Score) -> Result<(), String> {
        let lines = |list: &[Score]| list.iter().map(|s| s.line() + "\n").collect::<String>();
        let best = parse(&(lines(&self.scores(list)) + &score.line()));
        self.write(list.file(), format!("{TITLE}\n{}", lines(&best)).as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_calendar_days() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(951_782_400), "2000-02-29");
        assert_eq!(date(1_798_761_599), "2026-12-31");
        assert_eq!(date(1_798_761_600), "2027-01-01");
    }

    #[test]
    fn junk_lines_are_skipped() {
        let good = "12.5\t3\t240\t2026-12-21\t0.4.8\tLost your last head to a rat";
        let list = parse(&format!("{TITLE}\n\nnonsense\nNaN\t1\t1\ta\tb\tc\n{good}\n1\t2"));
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].line(), good);
        assert!(!list[0].won);
    }

    #[test]
    fn a_cause_keeps_no_shifting_letters() {
        let mut g = crate::test_util::human_game(3);
        g.cause_of_death = Some(format!("Killed by the {SHIFTING}{SHIFTING}x"));
        assert_eq!(Score::of(&g).cause, "Killed by the ??x");
    }

    #[test]
    fn a_victory_is_kept_as_one() {
        let line = "80\t11\t2400\t2026-12-25\t0.7.0\tVictory: one of them\tvictory";
        let score = Score::parse(line).expect("a run");
        assert!(score.won && score.cause == "Victory: one of them");
        assert_eq!(score.line(), line);
    }

    #[test]
    fn the_code_comes_last_whether_the_run_was_won_or_not() {
        for won in ["", VICTORY] {
            let line = format!("80\t11\t2400\t2026-12-26\t0.7.4\tHow it ended\t{won}\tK7Q-4MX");
            let score = Score::parse(&line).expect("a run");
            assert_eq!((score.won, score.code.as_str()), (!won.is_empty(), "K7Q-4MX"));
            assert_eq!(score.line(), line);
        }
        let mut g = crate::test_util::human_game(3);
        g.arena = false;
        assert_eq!(Score::of(&g).code, "222-225");
        g.arena = true;
        assert_eq!(Score::of(&g).code, "", "no code gives the test hall");
    }
}
