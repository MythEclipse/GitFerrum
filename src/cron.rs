//! Minimal five-field cron expressions (`minute hour day-of-month month day-of-week`), evaluated
//! in UTC. Supported per field: `*`, `*/n`, a number, `a-b`, `a-b/n` and comma lists. Month and
//! weekday names (JAN-DEC, SUN-SAT) are accepted; weekday 7 means Sunday.

/// Days since 1970-01-01 to (year, month 1-12, day 1-31) in the proleptic Gregorian calendar
/// (Howard Hinnant's civil_from_days).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = (z - era * 146_097) as u64;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// The five fields of a cron expression, or `None` when it is not a valid expression.
fn parse(expression: &str) -> Option<[Vec<u32>; 5]> {
    let fields: Vec<&str> = expression.split_whitespace().collect();
    if fields.len() != 5 {
        return None;
    }
    let bounds: [(u32, u32); 5] = [(0, 59), (0, 23), (1, 31), (1, 12), (0, 7)];
    let mut parsed = [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for (index, field) in fields.iter().enumerate() {
        let (low, high) = bounds[index];
        let values = parse_field(field, index, low, high)?;
        parsed[index] = values;
    }

    Some(parsed)
}

fn parse_field(field: &str, position: usize, low: u32, high: u32) -> Option<Vec<u32>> {
    let mut values: Vec<u32> = Vec::new();
    for item in field.split(',') {
        let (range, step) = match item.split_once('/') {
            Some((range, step)) => (range, step.parse::<u32>().ok().filter(|step| *step > 0)?),
            None => (item, 1),
        };
        let (start, end) = if range == "*" {
            (low, high)
        } else if let Some((start, end)) = range.split_once('-') {
            (parse_value(start, position)?, parse_value(end, position)?)
        } else {
            let value = parse_value(range, position)?;
            (value, if item.contains('/') { high } else { value })
        };
        if start < low || end > high || start > end {
            return None;
        }
        let mut value = start;
        while value <= end {
            values.push(value);
            value += step;
        }
    }
    values.sort_unstable();
    values.dedup();
    if position == 4 && values.contains(&7) && !values.contains(&0) {
        values.push(0);
    }
    if values.is_empty() {
        return None;
    }

    Some(values)
}

fn parse_value(text: &str, position: usize) -> Option<u32> {
    if let Ok(value) = text.parse::<u32>() {
        return Some(value);
    }
    let upper = text.to_ascii_uppercase();
    let names: &[&str] = match position {
        3 => &[
            "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
        ],
        4 => &["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"],
        _ => return None,
    };

    names
        .iter()
        .position(|name| *name == upper)
        .map(|index| index as u32 + if position == 3 { 1 } else { 0 })
}

/// Whether `expression` is a valid five-field cron expression.
pub fn valid(expression: &str) -> bool {
    parse(expression).is_some()
}

/// Whether `unix` (seconds, UTC) falls on a minute matched by `expression`. Invalid expressions
/// never match.
pub fn matches(expression: &str, unix: i64) -> bool {
    let Some(fields) = parse(expression) else {
        return false;
    };
    let days = unix.div_euclid(86_400);
    let seconds = unix.rem_euclid(86_400);
    let (minute, hour) = ((seconds / 60) as u32 % 60, (seconds / 3600) as u32 % 24);
    let (_, month, day) = civil_from_days(days);
    let weekday = (days + 4).rem_euclid(7) as u32;

    fields[0].contains(&minute)
        && fields[1].contains(&hour)
        && fields[2].contains(&day)
        && fields[3].contains(&month)
        && fields[4].contains(&weekday)
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn basic_expressions_match_the_expected_minutes() {
        // 2024-01-01 00:30:00 UTC, a Monday.
        let unix = 1_704_069_000;
        assert!(matches("*/15 * * * *", unix));
        assert!(matches("30 0 * * *", unix));
        assert!(matches("30 0 1 JAN MON", unix));
        assert!(matches("0,30 0 1-7 1 1-5", unix));
        assert!(!matches("0 0 * * *", unix));
        assert!(!matches("30 1 * * *", unix));
        assert!(!matches("30 0 * * SUN", unix));
    }

    #[test]
    fn invalid_expressions_never_match() {
        let unix = 1_704_069_000;
        assert!(!matches("* * * *", unix));
        assert!(!matches("60 * * * *", unix));
        assert!(!matches("*/0 * * * *", unix));
        assert!(!matches("a b c d e", unix));
        assert!(!matches("0 0 31 2 *", unix));
    }

    #[test]
    fn sunday_can_be_seven_or_zero() {
        // 2024-01-07 00:00:00 UTC was a Sunday.
        let unix = 1_704_585_600;
        assert!(matches("0 0 * * 7", unix));
        assert!(matches("0 0 * * 0", unix));
        assert!(matches("0 0 * * SUN", unix));
        assert!(!matches("0 0 * * 7", unix + 86_400));
    }
}
