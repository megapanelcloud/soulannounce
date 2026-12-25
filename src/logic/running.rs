//! The displays that are running. One task takes them all, steps them without a lock and
//! puts them back; what is ended meanwhile is not put back.

/// Something that runs for one player.
pub trait Shown {
    fn owner(&self) -> u128;
    /// Whether it stands beside others of its owner and counts towards a limit.
    fn stacks(&self) -> bool;
}

#[derive(Debug)]
pub struct Running<D> {
    waiting: Vec<D>,
    in_step: bool,
    /// The owners of the stacking ones that are out for a step.
    stepping: Vec<u128>,
    /// What was ended during the step: one owner, or everything.
    ended: Vec<Option<u128>>,
}

impl<D> Default for Running<D> {
    fn default() -> Self {
        Running {
            waiting: Vec::new(),
            in_step: false,
            stepping: Vec::new(),
            ended: Vec::new(),
        }
    }
}

impl<D: Shown> Running<D> {
    pub fn push(&mut self, one: D) {
        self.waiting.push(one);
    }

    /// Everything, for a step; [`Running::finish`] must follow.
    pub fn take(&mut self) -> Vec<D> {
        self.in_step = true;
        let stacking = self.waiting.iter().filter(|d| d.stacks());
        self.stepping = stacking.map(Shown::owner).collect();
        std::mem::take(&mut self.waiting)
    }

    /// Takes back what goes on, before what was added during the step. Returns what was
    /// ended during the step and is for the caller to remove.
    #[must_use]
    pub fn finish(&mut self, kept: Vec<D>) -> Vec<D> {
        let ended = std::mem::take(&mut self.ended);
        self.in_step = false;
        self.stepping.clear();
        let (gone, mut kept): (Vec<D>, Vec<D>) = kept
            .into_iter()
            .partition(|d| ended.iter().any(|e| e.is_none_or(|o| o == d.owner())));
        kept.append(&mut self.waiting);
        self.waiting = kept;
        gone
    }

    /// Ends those of `owner`, or all with `None`. Returns those to remove now; the ones out
    /// for a step follow from [`Running::finish`].
    #[must_use]
    pub fn end(&mut self, owner: Option<u128>) -> Vec<D> {
        if self.in_step {
            self.ended.push(owner);
            self.stepping.retain(|s| owner.is_some_and(|o| o != *s));
        }
        let (gone, kept) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|d| owner.is_none_or(|o| o == d.owner()));
        self.waiting = kept;
        gone
    }

    /// How many stacking ones `owner` has, those out for a step included.
    pub fn stacked(&self, owner: u128) -> usize {
        let waiting = self.waiting.iter();
        let waiting = waiting.filter(|d| d.stacks() && d.owner() == owner);
        waiting.count() + self.stepping.iter().filter(|s| **s == owner).count()
    }
}

#[cfg(test)]
mod tests {
    use super::{Running, Shown};

    #[derive(Debug, PartialEq)]
    struct One(u128, u32);

    impl Shown for One {
        fn owner(&self) -> u128 {
            self.0
        }
        fn stacks(&self) -> bool {
            true
        }
    }

    #[test]
    fn what_ends_during_a_step_does_not_come_back() {
        let mut running = Running::default();
        running.push(One(1, 0));
        running.push(One(2, 0));
        let out = running.take();
        assert_eq!(running.stacked(1), 1);
        assert!(running.end(Some(1)).is_empty());
        assert_eq!(running.stacked(1), 0);
        // The same player is back before the step is over.
        running.push(One(1, 1));
        assert_eq!(running.finish(out), [One(1, 0)]);
        assert_eq!(running.take(), [One(2, 0), One(1, 1)]);
    }

    #[test]
    fn a_stop_during_a_step_ends_everything() {
        let mut running = Running::default();
        running.push(One(1, 0));
        let out = running.take();
        assert!(running.end(None).is_empty());
        assert_eq!(running.finish(out), [One(1, 0)]);
        assert!(running.take().is_empty());
    }
}
