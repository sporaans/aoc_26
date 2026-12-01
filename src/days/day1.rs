#![allow(dead_code)]

use anyhow::Result;
use itertools::Itertools;

pub fn task1(input: &str) -> Result<i32> {
    let ids: Vec<&str> =input.trim().split('\n').collect();

    let counts = ids.into_iter().counts();

    let top_ids: Vec<&str> = counts
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .collect();

    let mut result = 1;
    for id in top_ids {
        let id_int = id.parse::<i32>()?;
        result = result * id_int;
    }

    Ok(result)
}

pub fn task2(input: &str) -> Result<i32> {
    let ids: Vec<&str> =input.trim().split('\n').collect();

    let counts = ids.into_iter().counts();

    let top_ids: Vec<&str> = counts
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .take(3)
        .map(|(id, _)| id)
        .collect();

    let mut result = 1;
    for id in top_ids {
        let id_int = id.parse::<i32>()?;
        result = result * id_int;
    }

    Ok(result)
}