// taken in program order: everyone holding a slot took it earlier and can only give it back, so
// room at the moment a slot is taken means room for the whole hold.

// resources claimed + released in program order
#[derive(Clone, Debug)]
pub struct Pool {
    capacity: usize,
    release_cycles: Vec<u64>,
}

impl Pool {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "a pool needs at least one slot");
        Self { capacity, release_cycles: Vec::new() }
    }

    pub fn next_free_cycle(&self) -> u64 {
        let held = self.release_cycles.len();
        if held < self.capacity {
            return 0;
        }
        let must_leave = held - self.capacity + 1;
        let mut releases = self.release_cycles.clone();
        releases.sort_unstable();
        releases[must_leave - 1]
    }

    pub fn hold(&mut self, from: u64, until: u64) {
        // `from` never goes backwards, so whoever left by now can be forgotten
        self.release_cycles.retain(|&release| release > from);
        assert!(self.release_cycles.len() < self.capacity, "pool full at cycle {from}");
        self.release_cycles.push(until);
    }

    pub fn hold_one_cycle(&mut self, at: u64) {
        self.hold(at, at + 1);
    }
}
