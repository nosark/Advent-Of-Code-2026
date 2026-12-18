use std::error::Error;
const PUZZLE_INPUT: &str = include_str!("../../inputs/day_two.txt");
const PROGRAM_ONE: &'static str = "roygbv";
const PROGRAM_TWO: &'static str = "vbgyor";
const PROGRAM_THREE: &'static str = "vvvvvv";
const RESULT_ONE: u32 = 11;
const RESULT_TWO: u32 = 30;
const RESULT_THREE: u32 = 35;
const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_distance_for_program(input: &str) -> Result<u32, Box<dyn Error>> {
    let mut distance: u32 = 0;
    let mut waypoints = WAYPOINTS.iter().cycle();
    let mut routes = input.trim();
    //make sure we start at 0 without consuming it...
    waypoints.next();

    for c in routes.chars() {
        for (step, &item) in (&mut waypoints).enumerate() {
            if item == c {
                distance += (step + 1) as u32;
                break;
            }
        }
    }

    Ok(distance)
}

pub fn solve_part_one(input: &str) -> Result<u32, Box<dyn Error>> {
    let result =
        get_distance_for_program(input).expect("something went wrong calculating distance");
    Ok(result)
}

pub fn solve_part_two(input: &str) -> Result<u32, Box<dyn Error>> {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod part_one {
        use super::*;

        #[test]
        fn program_one_test() {
            let result =
                solve_part_one(PROGRAM_ONE).expect("failed to get distance for program one");
            assert_eq!(result, RESULT_ONE);
        }

        #[test]
        fn program_two_test() {
            let result =
                solve_part_one(PROGRAM_TWO).expect("failed to get distance for program two");
            assert_eq!(result, RESULT_TWO);
        }

        #[test]
        fn program_three_test() {
            let result =
                solve_part_one(PROGRAM_THREE).expect("failed to get distance for program three");
            assert_eq!(result, RESULT_THREE);
        }

        #[test]
        fn part_one_final() {
            let input = PUZZLE_INPUT.trim();
            let result = solve_part_one(input).expect("failed to get distance for Puzzle Input!");
            assert_eq!(result, 3743);
        }
    }
    mod part_two {}
}
