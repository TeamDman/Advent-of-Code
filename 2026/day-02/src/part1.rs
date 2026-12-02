use derive_more::{Add, AddAssign};
use itertools::Itertools;
use std::collections::HashMap;
use std::ops::AddAssign;

pub fn solve_part(content: &str) -> eyre::Result<usize> {
    #[derive(Eq, PartialEq, Clone, Copy)]
    enum Waypoint {
        Red,
        Orange,
        Yellow,
        Green,
        Blue,
        Violet,
    }
    #[derive(Add, Default, AddAssign)]
    struct Distance(usize);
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
    let mut state = State::default();
    for char in content.chars() {
        let destination = Waypoint::from(char);
        let distance = state.waypoint.travel(destination);
        state.distance += distance;
        state.waypoint = destination;
    }
    Ok(state.distance.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part() {
        let content = "roygbv";
        let result = solve_part(content).unwrap();
        assert_eq!(result, 11);

        let content = "vbgyor";
        let result = solve_part(content).unwrap();
        assert_eq!(result, 30);

        let content = "vvvvvv";
        let result = solve_part(content).unwrap();
        assert_eq!(result, 35);
    }
}
