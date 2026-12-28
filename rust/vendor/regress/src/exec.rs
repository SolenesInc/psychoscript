//! Execution engine bits.

use crate::api::Match;
use crate::insn::CompiledRegex;
use crate::position::PositionType;

/// A trait for finding the next match in a regex.
/// This is broken out from Executor to avoid needing to thread lifetimes
/// around.
pub trait MatchProducer: core::fmt::Debug {
    /// The position type of our indexer.
    type Position: PositionType;

    /// \return an initial position for the given start offset.
    fn initial_position(&self, offset: usize) -> Option<Self::Position>;

    /// Attempt to match at the given location.
    /// \return either the Match and the position to start looking for the next
    /// match, or None on failure.
    fn next_match(
        &mut self,
        pos: Self::Position,
        next_start: &mut Option<Self::Position>,
    ) -> Option<Match>;

    /// Limit how many steps all further matches take together. A match that runs out of them fails.
    fn limit_steps(&mut self, _steps: u64) {}

    /// How many steps are left. After a failed match, 0 says that it may have failed for lack of them.
    fn steps_left(&self) -> u64 {
        u64::MAX
    }
}

/// A trait for executing a regex.
pub trait Executor<'r, 't>: MatchProducer {
    /// The ASCII variant.
    type AsAscii: Executor<'r, 't>;

    /// Construct a new Executor.
    fn new(re: &'r CompiledRegex, text: &'t str) -> Self;
}

/// A struct which enables iteration over matches.
#[derive(Debug)]
pub struct Matches<Producer: MatchProducer> {
    mp: Producer,
    position: Option<Producer::Position>,
}

impl<Producer: MatchProducer> Matches<Producer> {
    pub fn new(mp: Producer, start: usize) -> Self {
        let position = mp.initial_position(start);
        Matches { mp, position }
    }

    /// Limit how many steps the matches take together: one for each instruction, one for each byte
    /// or code unit that a loop over single characters or a back reference reads, and one for each
    /// group that a lookaround copies. An iterator that runs out of them ends, and `steps_left` is
    /// then 0. Only the backtracking engine counts them.
    pub fn with_step_limit(mut self, steps: u64) -> Self {
        self.mp.limit_steps(steps);
        self
    }

    /// How many steps are left of the limit.
    pub fn steps_left(&self) -> u64 {
        self.mp.steps_left()
    }
}

impl<Producer: MatchProducer> Iterator for Matches<Producer> {
    type Item = Match;
    fn next(&mut self) -> Option<Self::Item> {
        let pos = self.position?;
        self.mp.next_match(pos, &mut self.position)
    }
}
