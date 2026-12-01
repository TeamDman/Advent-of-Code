use itertools::Itertools;
use std::collections::HashMap;
use std::ops::AddAssign;

pub fn part_1(content: &str) -> eyre::Result<usize> {
    let mut ids: HashMap<usize, usize> = HashMap::new();
    for line in content.lines() {
        let id = line.parse::<usize>()?;
        let quantity = ids.entry(id).or_default();
        quantity.add_assign(1);
    }
    let top_3 = ids
        .iter()
        .sorted_unstable_by_key(|(_id, quantity)| **quantity)
        .rev()
        .take(3);
    let answer = top_3.map(|(id, _quantity)| id).product();

    Ok(answer)
}
