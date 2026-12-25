//! When which message config broadcasts next, counted in seconds.

use crate::logic::rng::Rng;

/// What a message config tells the timetable.
#[derive(Debug, Clone)]
pub struct Plan {
    pub name: String,
    pub interval: u64,
    pub startup_delay: u64,
    pub messages: usize,
    pub random: bool,
}

#[derive(Debug)]
struct Entry {
    plan: Plan,
    /// Seconds until the next message.
    left: u64,
    /// The messages still to send in this round, the next one last.
    queue: Vec<usize>,
}

#[derive(Debug, Default)]
pub struct Timetable(Vec<Entry>);

impl Timetable {
    pub fn new(plans: impl IntoIterator<Item = Plan>) -> Timetable {
        let entries = plans
            .into_iter()
            .filter(|p| p.messages > 0)
            .map(|plan| Entry {
                left: plan.startup_delay.max(1),
                queue: Vec::new(),
                plan,
            })
            .collect();
        Timetable(entries)
    }

    /// One second passes; the configs that are due, with the message each sends.
    pub fn second(&mut self, rng: &mut Rng) -> Vec<(String, usize)> {
        let mut due = Vec::new();
        for entry in &mut self.0 {
            entry.left = entry.left.saturating_sub(1);
            if entry.left > 0 {
                continue;
            }
            entry.left = entry.plan.interval.max(1);
            if entry.queue.is_empty() {
                entry.queue = (0..entry.plan.messages).rev().collect();
                if entry.plan.random {
                    rng.shuffle(&mut entry.queue);
                }
            }
            if let Some(message) = entry.queue.pop() {
                due.push((entry.plan.name.clone(), message));
            }
        }
        due
    }

    /// Seconds until a config sends again; of all of them without a name.
    pub fn next_in(&self, name: Option<&str>) -> Option<u64> {
        self.0
            .iter()
            .filter(|e| name.is_none_or(|n| e.plan.name == n))
            .map(|e| e.left)
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::{Plan, Timetable};
    use crate::logic::rng::Rng;

    fn plan(name: &str, interval: u64, startup_delay: u64, messages: usize) -> Plan {
        Plan {
            name: name.to_owned(),
            interval,
            startup_delay,
            messages,
            random: false,
        }
    }

    fn run(table: &mut Timetable, seconds: u64) -> Vec<(u64, String, usize)> {
        let mut rng = Rng::new(3);
        (1..=seconds)
            .flat_map(|at| {
                table
                    .second(&mut rng)
                    .into_iter()
                    .map(move |(n, m)| (at, n, m))
            })
            .collect()
    }

    #[test]
    fn sends_in_order_after_the_delay_and_starts_over() {
        let mut table = Timetable::new([plan("a", 10, 0, 2), plan("b", 30, 5, 1)]);
        assert_eq!(table.next_in(Some("b")), Some(5));
        let sent = run(&mut table, 35);
        let named: Vec<(u64, &str, usize)> = sent
            .iter()
            .map(|(at, n, m)| (*at, n.as_str(), *m))
            .collect();
        assert_eq!(
            named,
            [
                (1, "a", 0),
                (5, "b", 0),
                (11, "a", 1),
                (21, "a", 0),
                (31, "a", 1),
                (35, "b", 0)
            ]
        );
        assert_eq!(table.next_in(None), Some(6));
    }

    #[test]
    fn a_random_round_sends_each_message_once() {
        let mut table = Timetable::new([Plan {
            random: true,
            ..plan("a", 1, 0, 8)
        }]);
        let mut first: Vec<usize> = run(&mut table, 8).iter().map(|(_, _, m)| *m).collect();
        assert_ne!(first, (0..8).collect::<Vec<_>>());
        first.sort_unstable();
        assert_eq!(first, (0..8).collect::<Vec<_>>());
    }

    #[test]
    fn a_config_without_messages_never_runs() {
        let mut table = Timetable::new([plan("a", 1, 0, 0)]);
        assert!(run(&mut table, 5).is_empty());
        assert_eq!(table.next_in(None), None);
    }
}
