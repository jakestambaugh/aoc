use std::{
    collections::{HashSet, VecDeque},
    fs,
};

fn main() {
    if let Ok(contents) = fs::read_to_string("./input.txt") {
        let answer = part1(&contents);
        println!("Day 12 Part 1: {answer}");
        let answer = part2(&contents);
        println!("Day 12 Part 2: {answer}");
    }
}

struct Grid {
    g: Vec<Vec<char>>,
}

struct Region {
    points: HashSet<(usize, usize)>,
    max_i: usize,
    max_j: usize,
}

impl Region {
    fn new(max_i: usize, max_j: usize) -> Self {
        Self {
            points: HashSet::new(),
            max_i,
            max_j,
        }
    }

    fn put(&mut self, i: usize, j: usize) {
        self.points.insert((i, j));
    }

    fn to_option(self) -> Option<Self> {
        if self.points.len() == 0 {
            None
        } else {
            Some(self)
        }
    }

    fn area(&self) -> usize {
        self.points.len()
    }

    fn perimeter(&self) -> usize {
        self.points
            .iter()
            .map(|&(i, j)| {
                let up = if i > 0 && self.points.contains(&(i - 1, j)) {
                    0
                } else {
                    1
                };
                let down = if self.points.contains(&(i + 1, j)) {
                    0
                } else {
                    1
                };
                let left = if j > 0 && self.points.contains(&(i, j - 1)) {
                    0
                } else {
                    1
                };
                let right = if self.points.contains(&(i, j + 1)) {
                    0
                } else {
                    1
                };
                up + down + left + right
            })
            .sum()
    }

    fn sides(&self) -> usize {
        self.points
            .iter()
            .filter(|&&(i, j)| self.is_corner(i, j))
            .count()
    }

    fn is_corner(&self, i: usize, j: usize) -> bool {
        let up = i == 0 || i > 0 && self.points.contains(&(i - 1, j));
        let down = i == self.max_i || self.points.contains(&(i + 1, j));
        let left = j == 0 || j > 0 && self.points.contains(&(i, j - 1));
        let right = j == self.max_j || self.points.contains(&(i, j + 1));
        up != down && left != right
    }
}

impl Grid {
    fn all_regions(&self) -> Vec<Region> {
        let mut visited = vec![vec![false; self.g[0].len()]; self.g.len()];
        let mut regions: Vec<Region> = Vec::new();
        for i in 0..self.g.len() {
            for j in 0..self.g[0].len() {
                if let Some(region) = self.flood_fill(&mut visited, i, j, self.g[i][j]) {
                    regions.push(region);
                }
            }
        }
        regions
    }

    fn flood_fill(
        &self,
        visited: &mut Vec<Vec<bool>>,
        i: usize,
        j: usize,
        c: char,
    ) -> Option<Region> {
        let mut current_region = Region::new(self.g.len() - 1, self.g[0].len() - 1);

        let mut queue = VecDeque::new();
        queue.push_back((i, j));

        while let Some((y, x)) = queue.pop_front() {
            if visited[y][x] {
                continue;
            }
            visited[y][x] = true;
            current_region.put(y, x);
            if y > 0 && self.g[y - 1][x] == c {
                queue.push_back((y - 1, x));
            }
            if y < self.g.len() - 1 && self.g[y + 1][x] == c {
                queue.push_back((y + 1, x));
            }
            if x > 0 && self.g[y][x - 1] == c {
                queue.push_back((y, x - 1));
            }
            if x < self.g[0].len() - 1 && self.g[y][x + 1] == c {
                queue.push_back((y, x + 1));
            }
        }
        current_region.to_option()
    }
}

fn parse(input: &str) -> Grid {
    let mut lines = Vec::new();
    for line in input.lines() {
        let mut chars = Vec::new();
        for c in line.chars() {
            chars.push(c);
        }
        lines.push(chars);
    }
    Grid { g: lines }
}

fn part1(input: &str) -> usize {
    let grid = parse(input);
    let regions = grid.all_regions();
    regions
        .iter()
        .map(|region| region.area() * region.perimeter())
        .sum()
}

fn draw(grid: &Grid, regions: &Vec<Region>) {
    let mut output = Grid { g: grid.g.clone() };
    regions.iter().for_each(|r| {
        r.points
            .iter()
            .filter(|p| r.is_corner(p.0, p.1))
            .for_each(|p| output.g[p.0][p.1] = '+')
    });
    for row in output.g {
        for c in row {
            print!("{c}");
        }
        println!();
    }
}

fn part2(input: &str) -> usize {
    let grid = parse(input);
    let regions = grid.all_regions();
    draw(&grid, &regions);
    regions
        .iter()
        .map(|region| {
            let a = region.area() * region.sides();
            println!("{} * {} = {}", region.area(), region.sides(), a);
            a
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "AAAA
BBCD
BBCC
EEEC";

    const XO: &str = "OOOOO
OXOXO
OOOOO
OXOXO
OOOOO";

    const LARGE: &str = "RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE";

    const ESHAPE: &str = "EEEEE
EXXXX
EEEEE
EXXXX
EEEEE";

    const AB: &str = "AAAAAA
AAABBA
AAABBA
ABBAAA
ABBAAA
AAAAAA";

    #[test]
    fn test_part1_small() {
        let answer = part1(SMALL);
        assert_eq!(140, answer);
    }

    #[test]
    fn test_part1_xo() {
        let answer = part1(XO);
        assert_eq!(772, answer);
    }

    #[test]
    fn test_part1_large() {
        let answer = part1(LARGE);
        assert_eq!(1930, answer);
    }

    #[test]
    fn test_part2_small() {
        let answer = part2(SMALL);
        assert_eq!(80, answer);
    }

    #[test]
    fn test_part2_xo() {
        let answer = part2(XO);
        assert_eq!(436, answer);
    }

    #[test]
    fn test_part2_eshape() {
        let answer = part2(ESHAPE);
        assert_eq!(236, answer);
    }

    #[test]
    fn test_part2_ab() {
        let answer = part2(AB);
        assert_eq!(368, answer);
    }

    #[test]
    fn test_part2_large() {
        let answer = part2(LARGE);
        assert_eq!(1206, answer);
    }
}
