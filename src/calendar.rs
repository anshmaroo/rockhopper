use std::collections::BTreeMap;

// Taken out of program order: a younger instruction can reserve cycles before an older one's,
// so every cycle of a reservation is checked.

// resources that can be claimed out of program order. largely for backend units. every cycle has to be checked
// since things are dynamic (younger instructions can reserve cycles before older ones)
#[derive(Clone, Debug)]
pub struct Calendar {
    copies: usize,
    busy_copies: BTreeMap<u64, usize>,
}

impl Calendar {
    pub fn new(copies: usize) -> Self {
        assert!(copies > 0, "a unit needs at least one copy");
        Self { copies, busy_copies: BTreeMap::new() }
    }

    pub fn earliest_free(&self, from: u64, cycles: u64) -> u64 {
        let mut start = from;
        while let Some(full) = (start..start + cycles).find(|&cycle| self.is_full(cycle)) {
            start = full + 1;
        }
        start
    }

    pub fn reserve(&mut self, at: u64, cycles: u64) {
        for cycle in at..at + cycles {
            let busy = self.busy_copies.entry(cycle).or_default();
            assert!(*busy < self.copies, "unit full at cycle {cycle}");
            *busy += 1;
        }
    }

    pub fn forget_before(&mut self, cycle: u64) {
        self.busy_copies = self.busy_copies.split_off(&cycle);
    }

    fn is_full(&self, cycle: u64) -> bool {
        self.busy_copies.get(&cycle).is_some_and(|&busy| busy >= self.copies)
    }
}
