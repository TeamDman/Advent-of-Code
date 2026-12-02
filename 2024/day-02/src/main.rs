use burn::prelude::Backend;
use burn::tensor::Tensor;
use common::prelude::*;
use itertools::Itertools;
use rayon::iter::ParallelIterator;
use rayon::str::ParallelString;

fn main() {
    let input = include_str!("./input.txt");
    let result = time_function!(part1, input);
    println!("Part 1: {}", result);
    let result = time_function!(part2, input);
    println!("Part 2: {}", result);
}

struct Report(Vec<u32>);
impl Report {
    pub fn is_safe(&self) -> bool {
        // must be: monotonic
        // must be: pairwise difference 1<=n<=3
        let is_diff_okay = self.0.iter().tuple_windows().all(|(a, b)| {
            let diff = a.abs_diff(*b);
            1 <= diff && diff <= 3
        });
        let is_monotonic = self.0.iter().tuple_windows().all(|(a, b)| a <= b)
            || self.0.iter().tuple_windows().all(|(a, b)| a >= b);
        is_diff_okay && is_monotonic
    }
    pub fn is_p2_unsafe(&self, debug: bool) -> bool {
        if debug {
            println!("Checking: {:?}", self.0);
        }
        fn computation<B: Backend>(data: &Vec<u32>, debug: bool) -> bool {
            let device: <B as Backend>::Device = Default::default();
            let data_len = data.len();
            let mut rows = Vec::new();

            // Create a matrix where each row is the data with one index removed
            for i in 0..data_len {
                let row: Vec<u32> = data
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, &val)| if idx != i { Some(val) } else { None })
                    .collect();
                rows.push(row);
            }

            for row in rows {
                let row_tensor: Tensor<B, 1> = Tensor::from_data(row.as_slice(), &device);
                // Check monotonicity
                let row_len = data_len - 1;
                let slice1 = row_tensor.clone().slice([0..row_len - 1]);
                let slice2 = row_tensor.slice([1..row_len]);

                let monotonic_increasing = slice1
                    .clone()
                    .lower_equal(slice2.clone())
                    .into_data()
                    .as_slice::<bool>()
                    .unwrap()
                    .iter()
                    .all(|&x| x);
                let monotonic_decreasing = slice1
                    .clone()
                    .greater_equal(slice2.clone())
                    .into_data()
                    .as_slice::<bool>()
                    .unwrap()
                    .iter()
                    .all(|&x| x);

                // Check pairwise differences
                let diffs = slice2 - slice1;
                let diff_check = diffs
                    .clone()
                    .greater_equal(Tensor::from_data([1], &device))
                    .into_data()
                    .as_slice::<bool>()
                    .unwrap()
                    .iter()
                    .all(|&x| x)
                    && diffs
                        .lower_equal(Tensor::from_data([3], &device))
                        .into_data()
                        .as_slice::<bool>()
                        .unwrap()
                        .iter()
                        .all(|&x| x);
                
                if debug {
                    print!("Row: {:?}", row);
                    print!(" Monotonic increasing: {:?}", monotonic_increasing);
                    print!(" Monotonic decreasing: {:?}", monotonic_decreasing);
                    println!(" Diff check: {:?}", diff_check);
                }

                if (monotonic_increasing || monotonic_decreasing) && diff_check {
                    return true;
                }
            }

            false
        }

        computation::<burn::backend::Wgpu>(&self.0, debug)
    }
}
impl From<Vec<u32>> for Report {
    fn from(v: Vec<u32>) -> Self {
        Self(v)
    }
}
struct ProblemInput(Vec<Report>);
impl From<Vec<Report>> for ProblemInput {
    fn from(v: Vec<Report>) -> Self {
        Self(v)
    }
}
fn parse_input(input: &str) -> ProblemInput {
    input
        .par_lines()
        .map(|line| {
            line.split_ascii_whitespace()
                .map(|x| x.parse().unwrap())
                .collect_vec()
                .into()
        })
        .collect::<Vec<Report>>()
        .into()
}

fn part1(input: &str) -> usize {
    let input = parse_input(input);
    input.0.iter().filter(|r| r.is_safe()).count()
}

fn part2(input: &str) -> usize {
    let input = parse_input(input);
    input.0.iter().filter(|r| r.is_p2_unsafe(true)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(include_str!("./example.txt")), 2);
    }
    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("./input.txt")), 591);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(include_str!("./example.txt")), 4);
    }

    #[test]
    fn test_part2() {
        assert!(part2(include_str!("./input.txt")) < 655);
        assert_eq!(part2(include_str!("./input.txt")), 0);
    }
}
