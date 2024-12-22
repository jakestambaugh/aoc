use std::{collections::HashMap, fs};

fn main() {
    if let Ok(contents) = fs::read_to_string("./input.txt") {
        let answer = part1(&contents);
        println!("Day 11 Part 1: {answer}");
        let answer = part2(&contents);
        println!("Day 11 Part 2: {answer}");
    }
}

fn parse(input: &str) -> Vec<usize> {
    input
        .split_whitespace()
        .map(|d| d.parse::<usize>().unwrap())
        .collect()
}

struct Cache {
    cache: HashMap<(usize, usize), usize>,
}

impl Cache {
    fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    fn process_stone(&mut self, stone: usize, blinks: usize) -> usize {
        let x: usize;
        if let Some(&length) = self.cache.get(&(stone, blinks)) {
            x = length;
        } else {
            if blinks == 0 {
                x = 1;
            } else {
                let mut stone_str = stone.to_string();
                if stone == 0 {
                    x = self.process_stone(1, blinks - 1);
                } else if stone_str.len() % 2 == 0 {
                    let back = stone_str.split_off(stone_str.len() / 2);
                    assert_eq!(stone_str.len(), back.len());
                    x = self.process_stone(stone_str.parse().unwrap(), blinks - 1)
                        + self.process_stone(back.parse().unwrap(), blinks - 1);
                } else {
                    x = self.process_stone(stone * 2024, blinks - 1);
                }
            }
            self.cache.insert((stone, blinks), x);
        }
        x
    }
}

fn part1(input: &str) -> usize {
    let mut cache = Cache::new();
    parse(input)
        .iter()
        .map(|&stone| cache.process_stone(stone, 25))
        .sum()
}

fn part2(input: &str) -> usize {
    let mut cache = Cache::new();
    parse(input)
        .iter()
        .map(|&stone| cache.process_stone(stone, 75))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "125 17";

    #[test]
    fn test_part1() {
        let answer = part1(SMALL);
        assert_eq!(55312, answer);
    }
}
