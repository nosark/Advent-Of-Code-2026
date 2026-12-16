use std::collections::HashMap;
use std::error::Error;
pub const INPUT: &str = include_str!("../../../inputs/day_one.txt");
pub const EXAMPLE_INPUT: &str = include_str!("../../../inputs/ex_day_one.txt");

fn build_frequency_counter(input: &str) -> Result<HashMap<i32, i32>, Box<dyn Error>> {
    let mut freq_ctr = HashMap::<i32, i32>::new();
    for line in input.lines() {
        let num = line.trim().parse::<i32>()?;
        *freq_ctr.entry(num).or_insert(0) += 1;
    }

    Ok(freq_ctr)
}

pub fn part_one_solve(input: &str) -> Result<i32, Box<dyn Error>> {
    let mut gizmos: Vec<_> = build_frequency_counter(input)?.into_iter().collect();
    let mut product = 1;
    gizmos.select_nth_unstable_by(3, |a, b| b.1.cmp(&a.1));
    gizmos.truncate(3);

    for i in 0..gizmos.len() {
        product *= gizmos[i].0;
    }
    Ok(product)
}

pub fn part_two_solve(input: &str) -> Result<i32, Box<dyn Error>> {
    let mut thingamabobs: Vec<_> = build_frequency_counter(input)?.into_iter().collect();

    thingamabobs.select_nth_unstable_by(3, |a, b| a.1.cmp(&b.1));
    let product = thingamabobs[0].0 * thingamabobs[1].0 * thingamabobs[2].0;

    Ok(product)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod part_one {
        use super::*;

        #[test]
        fn example_part_one_pass() {
            let result = part_one_solve(EXAMPLE_INPUT).expect("failed to solve part one (example)");
            assert_eq!(result, 186276)
        }

        #[test]
        fn part_one_pass() {
            let result = part_one_solve(INPUT).expect("failed to solve part one (real)");
            assert_eq!(result, 52416072)
        }
    }

    mod part_two {
        use super::*;

        #[test]
        fn example_part_two_pass() {
            let result = part_two_solve(EXAMPLE_INPUT).expect("failed to solve part two(example)");
            assert_eq!(result, 193050)
        }

        #[test]
        fn part_two_pass() {
            let result = part_two_solve(INPUT).expect("failed to solve part two");
            assert_eq!(result, 21901376)
        }
    }
}
