use derive_more::{Add, AddAssign, Mul, MulAssign};
use itertools::Itertools;
use std::collections::HashMap;
use std::fmt::Display;
use std::fmt::Write;
use std::ops::AddAssign;

pub fn solve_part(content: &str) -> eyre::Result<usize> {
    #[derive(Eq, PartialEq, Clone, Copy, Hash)]
    enum Waypoint {
        Red,
        Orange,
        Yellow,
        Green,
        Blue,
        Violet,
    }
    #[derive(
        Add, Default, AddAssign, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Mul, MulAssign,
    )]
    struct Distance(usize);
    impl Display for Distance {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.0)
        }
    }
    impl Waypoint {
        fn succ(self) -> Self {
            match self {
                Waypoint::Red => Waypoint::Orange,
                Waypoint::Orange => Waypoint::Yellow,
                Waypoint::Yellow => Waypoint::Green,
                Waypoint::Green => Waypoint::Blue,
                Waypoint::Blue => Waypoint::Violet,
                Waypoint::Violet => Waypoint::Red,
            }
        }
        fn travel(mut self, destination: Self) -> Distance {
            let mut distance = Distance::default();
            loop {
                self = self.succ();
                distance += Distance(1);
                if self == destination {
                    break;
                }
            }
            distance
        }
    }
    impl From<char> for Waypoint {
        fn from(c: char) -> Self {
            match c {
                'r' => Waypoint::Red,
                'o' => Waypoint::Orange,
                'y' => Waypoint::Yellow,
                'g' => Waypoint::Green,
                'b' => Waypoint::Blue,
                'v' => Waypoint::Violet,
                _ => panic!("Invalid waypoint character: {}", c),
            }
        }
    }
    impl Display for Waypoint {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let c = match self {
                Waypoint::Red => 'r',
                Waypoint::Orange => 'o',
                Waypoint::Yellow => 'y',
                Waypoint::Green => 'g',
                Waypoint::Blue => 'b',
                Waypoint::Violet => 'v',
            };
            write!(f, "{}", c)
        }
    }
    struct State {
        waypoint: Waypoint,
        distance: Distance,
    }
    impl Default for State {
        fn default() -> Self {
            Self {
                waypoint: Waypoint::Red,
                distance: Distance(0),
            }
        }
    }
    #[derive(Default)]
    struct WaypointBag {
        bag: HashMap<Waypoint, usize>,
    }
    impl WaypointBag {
        fn take_max_succ(&mut self, current: Waypoint) -> Option<(Waypoint, usize, Distance)> {
            self.bag
                .keys()
                .map(|&waypoint| {
                    let distance = current.travel(waypoint);
                    (waypoint, distance)
                })
                .max_by_key(|(_waypoint, distance)| *distance)
                .map(|(waypoint, distance)| (waypoint, distance))
                .and_then(|(waypoint, distance)| {
                    self.bag
                        .remove(&waypoint)
                        .map(|count| (waypoint, count, distance))
                })
        }
        fn entry(&mut self, waypoint: Waypoint) -> &mut usize {
            self.bag.entry(waypoint).or_insert(0)
        }
    }
    // Determine how many of each waypoint we have remaining
    let mut waypoint_bag: WaypointBag = WaypointBag::default();
    for char in content.chars() {
        let waypoint = Waypoint::from(char);
        waypoint_bag.entry(waypoint).add_assign(1);
    }

    let mut state = State::default();
    let mut diag = String::new();
    while let Some((waypoint, count, distance)) = waypoint_bag.take_max_succ(state.waypoint) {
        let incr = distance + waypoint.travel(waypoint) * (count - 1);
        // println!("incr: {incr}");
        state.distance += incr;
        state.waypoint = waypoint;
        write!(&mut diag, "{}", waypoint.to_string().repeat(count))?;
    }
    println!("diagnostic: {}", diag);

    Ok(state.distance.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part() {
        let test_cases = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (input, expected) in test_cases {
            let result = solve_part(input).unwrap();
            assert_eq!(result, expected, "Input: {}", input);
        }
    }
}
