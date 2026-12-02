use burn::backend::Wgpu;
use burn::prelude::Backend;
use burn::tensor::cast::ToElement;
use burn::tensor::Device;
use burn::tensor::Int;
use burn::tensor::Tensor;
use burn_tch::LibTorch;
use burn_tch::LibTorchDevice;
use common::prelude::*;
use regex::Regex;

fn main() {
    let input = include_str!("./input.txt");
    let result = time_function!(part1, input);
    println!("Part 1: {}", result);
    let result = time_function!(part2, input);
    println!("Part 2: {}", result);
}

fn part1(input: &str) -> usize {
    fn inner<B: Backend>(input: &str) -> usize {
        let re = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();
        let device = <B as Backend>::Device::default();
        // let mut data: Tensor<B, 2> = Tensor::empty(2, device);
        let mut rows: Vec<Tensor<B, 1, Int>> = vec![];
        for cap in re.captures_iter(input) {
            let left = cap[1].parse::<u32>().unwrap();
            let right = cap[2].parse::<u32>().unwrap();
            rows.push(Tensor::from_data([left, right], &device));
        }
        let data = Tensor::stack::<2>(rows, 0);
        let left = data.clone().slice([None, Some((0, 1))]);
        let right = data.slice([None, Some((1, 2))]);
        let result = left.mul(right).sum().into_scalar();
        result.to_usize()
    }
    inner::<Wgpu>(input)
}

fn part2(input: &str) -> usize {
    fn inner<B: Backend>(input: &str, device: &Device<B>) -> usize {
        use burn::tensor::Tensor;
        use regex::Regex;

        // Regex to match 'mul' instructions and 'do()'/'don't()' instructions
        let regex = Regex::new(r"(mul\((\d+),(\d+)\))|(do\(\))|(don't\(\))").unwrap();
        // let device = <B as Backend>::Device::default();

        let mut enabled = true;
        let mut lefts: Vec<u32> = Vec::new();
        let mut rights: Vec<u32> = Vec::new();

        for cap in regex.captures_iter(input) {
            if let Some(_) = cap.get(4) {
                // do()
                enabled = true;
            } else if let Some(_) = cap.get(5) {
                // don't()
                enabled = false;
            } else if enabled {
                // mul(a, b)
                let left = cap[2].parse::<u32>().unwrap();
                let right = cap[3].parse::<u32>().unwrap();
                lefts.push(left);
                rights.push(right);
            }
        }

        if lefts.is_empty() {
            return 0;
        }

        // Create tensors from the collected operands
        let left_tensor = Tensor::<B, 1>::from_data(lefts.as_slice(), &device);
        let right_tensor = Tensor::<B, 1>::from_data(rights.as_slice(), &device);

        // Perform element-wise multiplication and sum the result
        let result = left_tensor.mul(right_tensor).sum().into_scalar();

        result.to_usize()
    }
    let device = LibTorchDevice::Cuda(0);
    inner::<LibTorch>(input, &device)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(include_str!("./example.txt")), 161);
    }
    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("./input.txt")), 182780583);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(include_str!("./examplep2.txt")), 48);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("./input.txt")), 90772405);
    }
}
