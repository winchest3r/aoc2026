mod eighth;
mod eleventh;
mod fifth;
mod first;
mod fourth;
mod ninth;
mod second;
mod seventh;
mod sixth;
mod tenth;
mod third;
mod twelfth;

/// Basic trait for all solutions.
pub trait Solution {
    /// Solve part 1 of solution.
    fn part1(#[allow(unused)] input: &str) -> String {
        "unimpl".to_string()
    }

    /// Solve part 2 of solution.
    fn part2(#[allow(unused)] input: &str) -> String {
        "unimpl".to_string()
    }
}

pub mod prelude {
    pub use crate::aoc2026::Solution;
    pub use crate::aoc2026::eighth::EighthSolution;
    pub use crate::aoc2026::eleventh::EleventhSolution;
    pub use crate::aoc2026::fifth::FifthSolution;
    pub use crate::aoc2026::first::FirstSolution;
    pub use crate::aoc2026::fourth::FourthSolution;
    pub use crate::aoc2026::ninth::NinthSolution;
    pub use crate::aoc2026::second::SecondSolution;
    pub use crate::aoc2026::seventh::SeventhSolution;
    pub use crate::aoc2026::sixth::SixthSolution;
    pub use crate::aoc2026::tenth::TenthSolution;
    pub use crate::aoc2026::third::ThirdSolution;
    pub use crate::aoc2026::twelfth::TwelfthSolution;
}
