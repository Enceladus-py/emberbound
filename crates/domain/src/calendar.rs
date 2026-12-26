//! The twelve-animal calendar (#624), as the old Turks counted their years:
//! every run passes in the year of an animal, which tilts the whole of it by a
//! [`Bargain`]. A year passes with every run, so the next is always known. The
//! first runs have none, nor has the daily trial. The numbers are data:
//! `assets/data/calendar.ron`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::tuning::TuningError;
use crate::wishes::Bargain;

/// The animals, in the calendar's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Year {
    Mouse,
    Ox,
    Leopard,
    Hare,
    Dragon,
    Snake,
    Horse,
    Sheep,
    Monkey,
    Rooster,
    Dog,
    Pig,
}

impl Year {
    pub const ALL: [Year; 12] = [
        Year::Mouse,
        Year::Ox,
        Year::Leopard,
        Year::Hare,
        Year::Dragon,
        Year::Snake,
        Year::Horse,
        Year::Sheep,
        Year::Monkey,
        Year::Rooster,
        Year::Dog,
        Year::Pig,
    ];
}

/// The calendar, as read from `assets/data/calendar.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    pub after_runs: u32,
    pub years: BTreeMap<Year, Bargain>,
}

/// The shipped calendar, embedded in every build.
pub const SHIPPED_CALENDAR: &str = include_str!("../../../assets/data/calendar.ron");

impl Default for Calendar {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Calendar {
    /// The calendar every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_CALENDAR).unwrap_or_else(|error| panic!("assets/data/calendar.ron: {error}"))
    }

    /// Reads and validates a calendar file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let calendar: Calendar = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        for year in Year::ALL {
            let bargain = calendar
                .years
                .get(&year)
                .ok_or_else(|| TuningError(format!("calendar.years: {year:?} is missing")))?;
            bargain.check(&format!("calendar.years.{year:?}"))?;
        }
        Ok(calendar)
    }

    /// The year of the next run after `runs` finished ones.
    pub fn year(&self, runs: u32) -> Option<Year> {
        let past = runs.checked_sub(self.after_runs)?;
        Some(Year::ALL[past as usize % Year::ALL.len()])
    }

    /// The fewest finished runs that bring `year`: for scenarios and replays.
    pub fn runs_before(&self, year: Year) -> u32 {
        self.after_runs + Year::ALL.iter().position(|&other| other == year).unwrap_or(0) as u32
    }

    /// The year and what it does, as a run carries it.
    pub fn bargain(&self, year: Year) -> (Year, Bargain) {
        (year, self.years.get(&year).copied().unwrap_or(Bargain::NONE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_runs_have_no_year_and_then_they_follow_in_order() {
        let calendar = Calendar::shipped();
        assert!((0..calendar.after_runs).all(|runs| calendar.year(runs).is_none()));
        for (index, year) in Year::ALL.into_iter().enumerate() {
            let runs = calendar.after_runs + index as u32;
            assert_eq!(calendar.year(runs), Some(year));
            assert_eq!(calendar.year(runs + 12), Some(year), "the calendar begins again");
            assert_eq!(calendar.runs_before(year), runs);
        }
    }

    #[test]
    fn every_year_gives_and_takes_and_none_is_like_another() {
        let calendar = Calendar::shipped();
        let mut seen: Vec<Bargain> = Vec::new();
        for year in Year::ALL {
            let (_, it) = calendar.bargain(year);
            assert!(it.gives() && it.takes(), "{year:?}: {it:?}");
            assert!(!seen.contains(&it), "{year:?}");
            seen.push(it);
        }
    }

    #[test]
    fn a_calendar_without_every_animal_is_refused() {
        let text = SHIPPED_CALENDAR.replace("        Pig: (embers: 1.6, feet: 0.87),\n", "");
        let text = text.replace("        Pig: (embers: 1.6, feet: 0.87),\r\n", "");
        assert!(Calendar::from_ron(&text).unwrap_err().to_string().contains("Pig is missing"));
        let text = SHIPPED_CALENDAR.replace("wounds: 0.82", "wounds: 0.0");
        assert!(Calendar::from_ron(&text).unwrap_err().to_string().contains("Ox"));
    }
}
