//! What the device remembers of the play stats it has sent, so that the player
//! can have them deleted: the key each batch of a day went with. A key is drawn
//! anew each day and says nothing of whose it is; only who holds it can name
//! the batches to the server (`tools/stats-worker`), which deletes them.

use crate::ranking::{is_key, read_keyed};

/// The keys of the play stats sent, and those the server is to delete by.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SharedStats {
    /// The days on which stats were shared and the key of each, the last one
    /// last.
    days: Vec<(u32, String)>,
    /// The keys of what the player wants deleted, until the server has said
    /// that it is.
    erasing: Vec<String>,
    /// The keys it has deleted by, and the day it did: once more on a later one,
    /// for what was still on its way to it then.
    erased: Vec<(u32, String)>,
}

impl SharedStats {
    /// The most days remembered. The server keeps stats for twelve months, so
    /// what is older than this many days of play is gone there.
    const MOST_DAYS: usize = 400;
    /// The most keys one request to delete may hold, as the server has it.
    const MOST_KEYS: usize = 100;
    /// What the server answers once they are deleted.
    const ERASED: &str = "erased";

    /// Whether `day` still needs a key before any stats may go.
    pub fn wants_key(&self, day: u32) -> bool {
        self.days.last().is_none_or(|(of, _)| *of != day)
    }

    /// From now on stats go with `key`, `day`'s, or with the one the day had
    /// before (a clock set back and forth).
    pub fn begin(&mut self, day: u32, key: String) {
        let known = self.days.iter().position(|(of, _)| *of == day);
        let entry = known.map_or((day, key), |at| self.days.remove(at));
        self.days.push(entry);
        let over = self.days.len().saturating_sub(SharedStats::MOST_DAYS);
        self.days.drain(..over);
    }

    /// The key stats go with now. Without one none may: nobody could have them
    /// deleted.
    pub fn key(&self) -> Option<&str> {
        self.days.last().map(|(_, key)| key.as_str())
    }

    /// The player wants all of them deleted. Stats shared after this go with a
    /// new key.
    pub fn erase(&mut self) {
        self.erasing.extend(self.days.drain(..).map(|(_, key)| key));
    }

    /// Whether the server is yet to delete what the player wants deleted.
    pub fn erasing(&self) -> bool {
        !self.erasing.is_empty()
    }

    /// The keys to ask the server to delete by next on `day`, if any.
    pub fn to_erase(&self, day: u32) -> Option<Vec<String>> {
        let again = self.erased.iter().filter(|(on, _)| *on != day).map(|(_, key)| key);
        let keys: Vec<String> =
            self.erasing.iter().chain(again).take(SharedStats::MOST_KEYS).cloned().collect();
        (!keys.is_empty()).then_some(keys)
    }

    /// The request for `keys`, as the server reads it.
    pub fn request(keys: &[String]) -> String {
        format!("{{\"schema\":1,\"ask\":\"erase\",\"keys\":[\"{}\"]}}", keys.join("\",\""))
    }

    /// The server answered the request for `keys` on `day` with `told`. Returns whether
    /// they are deleted; anything but its word for it leaves them to be asked
    /// for again.
    pub fn answered(&mut self, day: u32, keys: &[String], told: &str) -> bool {
        let erased = told.trim() == SharedStats::ERASED;
        if erased {
            self.erased.retain(|(_, key)| !keys.contains(key));
            let done = self.erasing.extract_if(.., |key| keys.contains(key));
            self.erased.extend(done.map(|key| (day, key)));
        }
        erased
    }

    /// `key=value` lines for the profile, read back by [`SharedStats::read`].
    pub(crate) fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (field, keyed) in [("days", &self.days), ("erased", &self.erased)] {
            if !keyed.is_empty() {
                let keyed: Vec<String> = keyed.iter().map(|(day, key)| format!("{day},{key}")).collect();
                lines.push(format!("shared.{field}={}", keyed.join(";")));
            }
        }
        if !self.erasing.is_empty() {
            lines.push(format!("shared.erasing={}", self.erasing.join(";")));
        }
        lines
    }

    /// Reads one line [`SharedStats::to_lines`] wrote (`field` is the key after
    /// `shared.`). Returns whether the field is one of its own.
    pub(crate) fn read(&mut self, field: &str, value: &str) -> bool {
        match field {
            "days" => self.days = value.split(';').filter_map(read_keyed).collect(),
            "erased" => self.erased = value.split(';').filter_map(read_keyed).collect(),
            "erasing" => {
                self.erasing = value.split(';').filter(|key| is_key(key)).map(str::to_owned).collect();
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ranking::key_of;

    fn key(n: u64) -> String {
        key_of(0, n)
    }

    /// Shared on `days` days, the day's number its key's.
    fn shared(days: u32) -> SharedStats {
        let mut stats = SharedStats::default();
        for day in 1..=days {
            assert!(stats.wants_key(day));
            stats.begin(day, key(day.into()));
        }
        stats
    }

    fn read_back(stats: &SharedStats) -> SharedStats {
        let mut read = SharedStats::default();
        for line in stats.to_lines() {
            let (name, value) = line.split_once('=').unwrap();
            assert!(read.read(name.strip_prefix("shared.").unwrap(), value), "{line}");
        }
        read
    }

    #[test]
    fn a_day_has_one_key_and_the_next_another() {
        let mut stats = SharedStats::default();
        assert_eq!(stats.key(), None, "nothing goes without one");
        stats.begin(7, key(1));
        assert!(!stats.wants_key(7) && stats.wants_key(8));
        stats.begin(8, key(2));
        assert_eq!(stats.key(), Some(key(2).as_str()));
        // The clock goes back a day: that day's own again.
        stats.begin(7, key(3));
        assert_eq!(stats.key(), Some(key(1).as_str()));
        stats.erase();
        assert_eq!(stats.to_erase(8).unwrap(), [key(2), key(1)]);
    }

    #[test]
    fn erased_keys_are_asked_for_until_the_server_says_so_and_never_used_again() {
        let mut stats = shared(3);
        assert_eq!(stats.to_erase(3), None);
        stats.erase();
        assert!(stats.key().is_none() && stats.wants_key(3), "the same day starts on a new one");
        stats.begin(3, key(9));
        let keys = stats.to_erase(3).unwrap();
        assert_eq!(keys, [key(1), key(2), key(3)]);
        for refusal in
            ["", "not a request", "not found", "<html>Sign in</html>", "day 3\nleague 1\nplayers 0\n"]
        {
            assert!(!stats.answered(3, &keys, refusal));
            assert_eq!(stats.to_erase(3).as_ref(), Some(&keys), "{refusal}");
        }
        assert!(stats.erasing() && stats.answered(3, &keys, "erased\n"));
        assert_eq!((stats.to_erase(3), stats.key()), (None, Some(key(9).as_str())));
    }

    /// Stats that were still on their way when the player had them deleted
    /// reach the server behind the request.
    #[test]
    fn what_was_on_its_way_is_deleted_on_a_later_day() {
        let mut stats = shared(2);
        stats.erase();
        let keys = stats.to_erase(2).unwrap();
        assert!(stats.answered(2, &keys, "erased"));
        assert!(!stats.erasing() && stats.to_erase(2).is_none());
        let mut stats = read_back(&stats);
        assert_eq!(stats.to_erase(3).as_ref(), Some(&keys));
        assert!(!stats.erasing(), "the player was told that it is done");
        assert!(!stats.answered(3, &keys, "") && stats.to_erase(4).is_some());
        assert!(stats.answered(4, &keys, "erased"));
        assert_eq!(stats, SharedStats::default(), "twice is enough");
    }

    #[test]
    fn a_year_of_play_goes_in_requests_the_server_takes() {
        let mut stats = shared(SharedStats::MOST_DAYS as u32 + 5);
        assert_eq!(read_back(&stats), stats);
        stats.erase();
        assert_eq!(read_back(&stats), stats);
        let mut asked = Vec::new();
        while let Some(keys) = stats.to_erase(500) {
            assert!(SharedStats::request(&keys).len() < 4_096, "the server's MAX_BODY");
            assert!(stats.answered(500, &keys, "erased"));
            asked.extend(keys);
        }
        let first = key(6);
        assert_eq!((asked.len(), asked.first()), (SharedStats::MOST_DAYS, Some(&first)));
    }

    /// The server's own tests read the same line.
    #[test]
    fn the_request_is_the_one_the_server_reads() {
        let kept = include_str!("../../../../tools/stats-worker/test/erase.txt").trim();
        assert_eq!(SharedStats::request(&[key(1), key_of(0xa, 2)]), kept);
    }

    #[test]
    fn a_damaged_line_loses_only_what_cant_be_read() {
        let mut stats = SharedStats::default();
        assert!(stats.read("days", &format!("x;3,{};4,short;;", key(3))));
        assert!(stats.read("erasing", &format!("{};no\"key", key(4))));
        assert!(stats.read("erased", &format!("2,{};z", key(5))));
        assert!(!stats.read("else", ""));
        assert_eq!(stats.key(), Some(key(3).as_str()));
        assert_eq!(stats.to_erase(3).unwrap(), [key(4), key(5)]);
    }
}
