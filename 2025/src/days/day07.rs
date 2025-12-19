use std::{collections::HashMap};

use crate::Problem;

pub struct Day07 {}

impl Problem for Day07 {
  fn part1(&self, input: &[String]) -> String {
    let grid: Vec<Vec<char>> = input.iter().map(|line| line.chars().collect()).collect();
    let mut beams: Vec<bool> = vec![false; grid[0].len()];

    let s_pos = grid[0].iter().position(|&c| c == 'S').unwrap();
    beams[s_pos] = true;

    let mut split_count = 0;
    for y in 1..grid.len() - 1 {
      let mut next_beams: Vec<bool> = vec![false; grid[0].len()];
      for x in 0..grid[y].len() {
        if beams[x] {
          match grid[y + 1][x] {
            '.' => {
              next_beams[x] = true;
            }
            '^' => {
              next_beams[x - 1] = true;
              next_beams[x + 1] = true;
              split_count += 1;
            }
            _ => {
              panic!("unrecognized character");
            }
          };
        }
      }
      beams = next_beams;
    }

    return split_count.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let grid: Vec<Vec<char>> = input.iter().map(|line| line.chars().collect()).collect();
    let mut cache: HashMap<(usize, usize), usize> = HashMap::new();

    let x = grid[0].iter().position(|&c| c == 'S').unwrap();

    return part2_helper(&grid, x, 0, &mut cache).to_string();
  }
}

fn part2_helper(grid: &Vec<Vec<char>>, x: usize, y: usize, cache: &mut HashMap<(usize, usize), usize>) -> usize {
  if y == grid.len() - 1 {
    cache.insert((x, y), 1);
    return 1;
  }

  if let Some(val) = cache.get(&(x, y)) {
    return *val;
  }

  let mut num_paths = 0;
  match grid[y + 1][x] {
    '.' => {
      let val = part2_helper(grid, x, y + 1, cache);
      cache.insert((x, y), val);
      num_paths += val;
    },
    '^' => {
      let left = part2_helper(grid, x - 1, y + 1, cache);
      let right = part2_helper(grid, x + 1, y + 1, cache);
      cache.insert((x, y), left + right);
      num_paths += left + right;
    }
    _ => {
      panic!("unrecognized character");
    }
  };

  return num_paths;
}

#[test]
fn part_1_example() {
  let input = &[
    ".......S.......",
    "...............",
    ".......^.......",
    "...............",
    "......^.^......",
    "...............",
    ".....^.^.^.....",
    "...............",
    "....^.^...^....",
    "...............",
    "...^.^...^.^...",
    "...............",
    "..^...^.....^..",
    "...............",
    ".^.^.^.^.^...^.",
    "...............",
  ]
  .map(String::from);
  assert_eq!((Day07 {}).part1(input), "21");
}

#[test]
fn part_2_example() {
  let input = &[
    ".......S.......",
    "...............",
    ".......^.......",
    "...............",
    "......^.^......",
    "...............",
    ".....^.^.^.....",
    "...............",
    "....^.^...^....",
    "...............",
    "...^.^...^.^...",
    "...............",
    "..^...^.....^..",
    "...............",
    ".^.^.^.^.^...^.",
    "...............",
  ]
  .map(String::from);
  assert_eq!((Day07 {}).part2(input), "40".to_string());
}
