//! Durations as the config files write them: `3 minutes`, `10m`, `30 sec`, `2hrs`.

/// The longest duration taken: a year.
const LONGEST: u64 = 31_536_000;

/// The seconds of a duration; `None` for a text that is none or longer than a year.
pub fn seconds(text: &str) -> Option<u64> {
    let text = text.trim();
    let digits = text.find(|c: char| !c.is_ascii_digit())?;
    let (number, unit) = text.split_at_checked(digits)?;
    let number: u64 = number.parse().ok()?;
    let each = match unit.trim_start().to_ascii_lowercase().as_str() {
        "s" | "sec" | "secs" | "second" | "seconds" => 1,
        "m" | "min" | "mins" | "minute" | "minutes" => 60,
        "h" | "hr" | "hrs" | "hour" | "hours" => 3600,
        _ => return None,
    };
    number.checked_mul(each).filter(|total| *total <= LONGEST)
}

/// Seconds as a player reads them: `45 s`, `3 min`, `1 h 30 min`.
pub fn human(seconds: u64) -> String {
    let parts = [
        (seconds / 3600, "h"),
        (seconds / 60 % 60, "min"),
        (seconds % 60, "s"),
    ];
    let shown: Vec<String> = parts
        .iter()
        .filter(|(number, _)| *number > 0)
        .map(|(number, unit)| format!("{number} {unit}"))
        .collect();
    if shown.is_empty() {
        return "0 s".to_owned();
    }
    shown.join(" ")
}

#[cfg(test)]
mod tests {
    use super::{human, seconds};

    #[test]
    fn reads_like_a_person_says_it() {
        assert_eq!(human(0), "0 s");
        assert_eq!(human(45), "45 s");
        assert_eq!(human(180), "3 min");
        assert_eq!(human(5400), "1 h 30 min");
        assert_eq!(human(3601), "1 h 1 s");
    }

    #[test]
    fn takes_the_ways_the_original_writes_them() {
        assert_eq!(seconds("3 minutes"), Some(180));
        assert_eq!(seconds("10m"), Some(600));
        assert_eq!(seconds("30 sec"), Some(30));
        assert_eq!(seconds("2hrs"), Some(7200));
        assert_eq!(seconds("0 seconds"), Some(0));
    }

    #[test]
    fn refuses_what_is_no_duration() {
        for wrong in [
            "",
            "3",
            "minutes",
            "-1s",
            "1.5 m",
            "3 days",
            "99999999999999999999s",
            "9000000h",
        ] {
            assert_eq!(seconds(wrong), None, "{wrong}");
        }
    }
}
