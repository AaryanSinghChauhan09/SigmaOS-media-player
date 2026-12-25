//! Playback queue — order, repeat modes, deterministic shuffle, state JSON.

use crate::track::Track;
use serde::{Deserialize, Serialize};

/// Repeat mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    /// Play through once, then stop.
    #[default]
    Off,
    /// Loop the whole queue.
    All,
    /// Repeat the current track.
    One,
}

/// Queue state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Queue {
    /// Tracks in order.
    pub tracks: Vec<Track>,
    /// Index of current track.
    #[serde(default)]
    pub current: usize,
    /// Repeat mode.
    #[serde(default)]
    pub repeat: Repeat,
    /// Shuffle enabled.
    #[serde(default)]
    pub shuffle: bool,
    /// Shuffle permutation (indices into tracks) when shuffled.
    #[serde(default)]
    pub order: Vec<usize>,
    /// Position within `order` when shuffled.
    #[serde(default)]
    pub order_pos: usize,
}

impl Queue {
    /// New queue from tracks.
    pub fn new(tracks: Vec<Track>) -> Self {
        Self {
            tracks,
            current: 0,
            repeat: Repeat::Off,
            shuffle: false,
            order: Vec::new(),
            order_pos: 0,
        }
    }

    /// Current track, if any.
    pub fn current_track(&self) -> Option<&Track> {
        self.tracks.get(self.current)
    }

    /// Playback cursor: index into the effective order.
    /// In shuffle mode this is `order_pos`; otherwise it equals `current`.
    fn cursor(&self) -> usize {
        if self.shuffle && !self.order.is_empty() {
            self.order_pos
        } else {
            self.current
        }
    }

    /// Advance to next track per repeat/shuffle rules. Returns false at end.
    pub fn advance(&mut self) -> bool {
        let n = self.tracks.len();
        if n == 0 {
            return false;
        }
        if self.repeat == Repeat::One {
            return true; // stay
        }
        let pos = self.cursor();
        let next_pos = pos + 1;
        if next_pos < n {
            self.advance_to(next_pos);
            return true;
        }
        if self.repeat == Repeat::All {
            self.advance_to(0);
            return true;
        }
        false
    }

    /// Go to previous track (no wrap at start, even with repeat-all —
    /// matches common player behavior where prev at track start restarts).
    pub fn retreat(&mut self) -> bool {
        if self.tracks.is_empty() {
            return false;
        }
        let pos = self.cursor();
        if pos == 0 {
            return false;
        }
        self.advance_to(pos - 1);
        true
    }

    /// Move the cursor to position `pos` in the effective order.
    fn advance_to(&mut self, pos: usize) {
        if self.shuffle && !self.order.is_empty() {
            self.order_pos = pos;
            self.current = self.order[pos];
        } else {
            self.current = pos;
            self.order_pos = 0;
        }
    }

    /// Jump to track index `i` (0-based into `tracks`).
    pub fn jump(&mut self, i: usize) -> bool {
        if i >= self.tracks.len() {
            return false;
        }
        self.current = i;
        if self.shuffle && !self.order.is_empty() {
            if let Some(p) = self.order.iter().position(|&x| x == i) {
                self.order_pos = p;
            }
        }
        true
    }

    /// Enable/disable shuffle; generates a deterministic permutation on enable.
    pub fn set_shuffle(&mut self, on: bool, seed: u64) {
        self.shuffle = on;
        if on {
            self.order = shuffled_order(self.tracks.len(), seed);
            // start playback at the beginning of the shuffled order
            self.order_pos = 0;
            self.current = self.order.first().copied().unwrap_or(0);
        } else {
            self.order.clear();
            self.order_pos = 0;
        }
    }

    /// Set repeat mode.
    pub fn set_repeat(&mut self, r: Repeat) {
        self.repeat = r;
    }
}

/// Deterministic Fisher-Yates via xorshift64* — stable for a given seed.
pub fn shuffled_order(n: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut state = seed.max(1);
    let mut next = move || {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        state.wrapping_mul(0x2545F4914F6CDD1D)
    };
    for i in (1..n).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracks(n: usize) -> Vec<Track> {
        (0..n)
            .map(|i| Track::from_location(&format!("/t{i}.mp3")))
            .collect()
    }

    #[test]
    fn next_advances_until_end() {
        // Arrange
        let mut q = Queue::new(tracks(3));
        // Act + Assert
        assert!(q.advance());
        assert_eq!(q.current, 1);
        assert!(q.advance());
        assert_eq!(q.current, 2);
        assert!(!q.advance()); // repeat off → stop
        assert_eq!(q.current, 2);
    }

    #[test]
    fn repeat_all_wraps() {
        // Arrange
        let mut q = Queue::new(tracks(2));
        q.set_repeat(Repeat::All);
        // Act
        q.advance();
        q.advance();
        // Assert — wrapped to 0
        assert_eq!(q.current, 0);
    }

    #[test]
    fn repeat_one_stays() {
        // Arrange
        let mut q = Queue::new(tracks(3));
        q.set_repeat(Repeat::One);
        // Act
        q.advance();
        // Assert
        assert_eq!(q.current, 0);
    }

    #[test]
    fn prev_no_wrap_at_start() {
        // Arrange
        let mut q = Queue::new(tracks(2));
        // Act + Assert
        assert!(!q.retreat());
        q.advance();
        assert!(q.retreat());
        assert_eq!(q.current, 0);
    }

    #[test]
    fn jump_bounds_checked() {
        // Arrange
        let mut q = Queue::new(tracks(2));
        // Act + Assert
        assert!(q.jump(1));
        assert_eq!(q.current, 1);
        assert!(!q.jump(5));
    }

    #[test]
    fn shuffle_deterministic_and_covers_all() {
        // Arrange
        let mut q = Queue::new(tracks(10));
        // Act
        q.set_shuffle(true, 42);
        let first = q.order.clone();
        q.set_shuffle(true, 42);
        // Assert
        assert_eq!(first, q.order);
        let mut sorted = first.clone();
        sorted.sort();
        assert_eq!(sorted, (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn shuffle_next_visits_all_once() {
        // Arrange
        let mut q = Queue::new(tracks(5));
        q.set_shuffle(true, 7);
        let mut seen = vec![q.current];
        // Act — walk the whole order
        for _ in 0..10 {
            if !q.advance() {
                break;
            }
            seen.push(q.current);
        }
        // Assert — first 5 visits are a permutation (repeat off stops at end)
        let mut uniq = seen.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(
            uniq.len(),
            5,
            "seen={seen:?} order={:?} cur={}",
            q.order,
            q.current
        );
    }

    #[test]
    fn state_roundtrip_json() {
        // Arrange
        let mut q = Queue::new(tracks(3));
        q.advance();
        q.set_repeat(Repeat::All);
        // Act
        let json = serde_json::to_string(&q).unwrap();
        let back: Queue = serde_json::from_str(&json).unwrap();
        // Assert
        assert_eq!(back, q);
    }
}
