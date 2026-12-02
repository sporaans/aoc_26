#![allow(dead_code)]

use anyhow::{Result,bail};
use std::cmp::Reverse;

pub fn task1(input: &str) -> Result<i32> {
    let input_chars: Vec<char> = input.trim().chars().collect();
    let mut input_int: Vec<i32> = input_chars
        .iter()
        .map(|&c| match c {
            'r' => Ok(0),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            _ => bail!("Invalid charecter: {c}"),
        })
        .collect::<Result<Vec<_>,_>>()?;

    input_int.insert(0,0 );
    let mut result = 0;
    
    for pair in input_int.windows(2) {
        let distance = if pair[0] < pair[1] {
            pair[1] - pair[0]
        } else {
            6 - pair[0] + pair[1]
        };
        // println!("pairs {},{}", pair[0], pair[1]);
        // println!("distance {}", distance);
        result += distance 
    }

    Ok(result)
}

pub fn task2(input: &str) -> Result<i32> {
let input_chars: Vec<char> = input.trim().chars().collect();
    let mut input_int: Vec<i32> = input_chars
        .iter()
        .map(|&c| match c {
            'r' => Ok(0),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            _ => bail!("Invalid charecter: {c}"),
        })
        .collect::<Result<Vec<_>,_>>()?;

    input_int.sort_by_key(|&x| (x != 0,Reverse(x)));
    input_int.insert(0,0 );
    println!("{:?}",input_int);
    let mut result = 0;
    
    for pair in input_int.windows(2) {

        let distance = if pair[0] < pair[1] {
            pair[1] - pair[0]
        } else {
            6 - pair[0] + pair[1]
        };
        // println!("pairs {},{}", pair[0], pair[1]);
        // println!("distance {}", distance);
        result += distance 
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{task1, task2};

    #[test]
    fn task1_returns_expected_results() -> anyhow::Result<()> {
        let cases = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];

        for (input, expected) in cases {
            assert_eq!(task1(input)?, expected, "input: {input:?}");
        }

        Ok(())
    }

    #[test]
    fn task2_returns_expected_results() -> anyhow::Result<()> {
        let cases = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, expected) in cases {
            assert_eq!(task2(input)?, expected, "input: {input:?}");
        }

        Ok(())
    }
}
