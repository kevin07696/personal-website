//! The current season, which picks the site's colors.
//!
//! Seasons change at the exact moment of each equinox and solstice, in UTC, not
//! on a fixed date. The formula is from Jean Meeus, *Astronomical Algorithms*,
//! chapter 27, and is good to about a minute for the years 2000 to 3000.

use std::fmt;

use jiff::{Timestamp, tz::TimeZone};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Spring,
    Summer,
    Fall,
    Winter,
}

impl fmt::Display for Season {
    /// The name the stylesheet uses, as in `<html data-season="winter">`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Fall => "fall",
            Season::Winter => "winter",
        })
    }
}

/// The season right now.
pub fn today() -> Season {
    at(Timestamp::now())
}

/// The season at a given moment, in the northern hemisphere.
pub fn at(moment: Timestamp) -> Season {
    let now = moment.as_second() as f64;
    let year = moment.to_zoned_datetime(TimeZone::UTC).year();
    let passed = TURNS
        .iter()
        .filter(|turn| now >= turn_time(year, turn))
        .count();
    // January starts in the winter that began last December.
    [
        Season::Winter,
        Season::Spring,
        Season::Summer,
        Season::Fall,
        Season::Winter,
    ][passed]
}

/// Average Julian day of the March equinox, June solstice, September equinox
/// and December solstice, as powers of thousands of years since 2000.
const TURNS: [[f64; 5]; 4] = [
    [2451623.80984, 365242.37404, 0.05169, -0.00411, -0.00057],
    [2451716.56767, 365241.62603, 0.00325, 0.00888, -0.00030],
    [2451810.21715, 365242.01767, -0.11575, 0.00337, 0.00078],
    [2451900.05952, 365242.74049, -0.06223, -0.00823, 0.00032],
];

/// The pull of the Moon and planets, which shifts each turn by a few minutes:
/// amplitude, phase and speed, with angles in degrees.
const PULLS: [(f64, f64, f64); 24] = [
    (485.0, 324.96, 1934.136),
    (203.0, 337.23, 32964.467),
    (199.0, 342.08, 20.186),
    (182.0, 27.85, 445267.112),
    (156.0, 73.14, 45036.886),
    (136.0, 171.52, 22518.443),
    (77.0, 222.54, 65928.934),
    (74.0, 296.72, 3034.906),
    (70.0, 243.58, 9037.513),
    (58.0, 119.81, 33718.147),
    (52.0, 297.17, 150.678),
    (50.0, 21.02, 2281.226),
    (45.0, 247.54, 29929.562),
    (44.0, 325.15, 31555.956),
    (29.0, 60.93, 4443.417),
    (18.0, 155.12, 67555.328),
    (17.0, 288.79, 4562.452),
    (16.0, 198.04, 62894.029),
    (14.0, 199.76, 31436.921),
    (12.0, 95.39, 14577.848),
    (12.0, 287.11, 31931.756),
    (12.0, 320.81, 34777.259),
    (9.0, 227.73, 1222.114),
    (8.0, 15.45, 16859.074),
];

/// The exact moment of a turn in a given year, in Unix seconds.
fn turn_time(year: i16, turn: &[f64; 5]) -> f64 {
    let millennia = f64::from(year - 2000) / 1000.0;
    let average = turn.iter().rev().fold(0.0, |sum, c| sum * millennia + c);

    let centuries = (average - 2451545.0) / 36525.0;
    let w = (35999.373 * centuries - 2.47).to_radians();
    let orbit = 1.0 + 0.0334 * w.cos() + 0.0007 * (2.0 * w).cos();
    let pull: f64 = PULLS
        .iter()
        .map(|(size, phase, speed)| size * (phase + speed * centuries).to_radians().cos())
        .sum();

    let julian_day = average + 0.00001 * pull / orbit;
    (julian_day - UNIX_EPOCH_JULIAN_DAY) * 86_400.0 - CLOCK_OFFSET
}

const UNIX_EPOCH_JULIAN_DAY: f64 = 2440587.5;

/// The formula uses a perfectly steady clock, which runs about 69 seconds ahead
/// of UTC this decade.
const CLOCK_OFFSET: f64 = 69.0;

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::{ToSpan, civil::date};

    fn utc(y: i16, mo: i8, d: i8, h: i8, mi: i8) -> Timestamp {
        let moment = date(y, mo, d)
            .at(h, mi, 0, 0)
            .to_zoned_datetime(TimeZone::UTC);
        moment.unwrap().timestamp()
    }

    /// Published times, to the minute.
    #[test]
    fn seasons_change_at_the_published_equinoxes_and_solstices() {
        for (y, mo, d, h, mi, before, after) in [
            (2024, 3, 20, 3, 6, Season::Winter, Season::Spring),
            (2024, 6, 20, 20, 51, Season::Spring, Season::Summer),
            (2024, 9, 22, 12, 44, Season::Summer, Season::Fall),
            (2024, 12, 21, 9, 20, Season::Fall, Season::Winter),
            (2026, 3, 20, 14, 46, Season::Winter, Season::Spring),
            (2026, 6, 21, 8, 24, Season::Spring, Season::Summer),
            (2026, 9, 23, 0, 5, Season::Summer, Season::Fall),
            (2026, 12, 21, 20, 50, Season::Fall, Season::Winter),
            (2027, 3, 20, 20, 25, Season::Winter, Season::Spring),
            (2027, 6, 21, 14, 11, Season::Spring, Season::Summer),
            (2027, 9, 23, 6, 2, Season::Summer, Season::Fall),
            (2027, 12, 22, 2, 42, Season::Fall, Season::Winter),
        ] {
            let turn = utc(y, mo, d, h, mi);
            assert_eq!(at(turn - 2.minutes()), before, "just before {turn}");
            assert_eq!(at(turn + 2.minutes()), after, "just after {turn}");
        }
    }

    #[test]
    fn new_year_is_still_winter() {
        let new_year = utc(2027, 1, 1, 0, 0);
        assert_eq!(at(new_year), Season::Winter);
        assert_eq!(at(new_year - 1.second()), Season::Winter);
    }

    /// Every season needs its own colors, or the page would lose its background.
    #[test]
    fn stylesheet_has_colors_for_every_season() {
        let css = include_str!("../static/site.css");
        for season in [Season::Spring, Season::Summer, Season::Fall, Season::Winter] {
            assert!(
                css.contains(&format!("[data-season=\"{season}\"]")),
                "{season}"
            );
        }
    }
}
