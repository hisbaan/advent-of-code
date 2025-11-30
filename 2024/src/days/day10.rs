use std::collections::HashSet;

use crate::Problem;

pub struct Day10 {}

impl Problem for Day10 {
  fn part1(&self, input: &[String]) -> String {
    let array: Vec<Vec<usize>> = input
      .iter()
      .map(|i| {
        i.chars()
          .map(|c| c.to_digit(10).unwrap() as usize)
          .collect()
      })
      .collect();

    let mut trailheads: Vec<(usize, usize)> = Vec::new();
    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == 0 {
          trailheads.push((x, y));
        }
      }
    }

    let mut total = 0;

    for trailhead in trailheads {
      total += part1_dfs(&array, &mut HashSet::new(), trailhead);
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let array: Vec<Vec<usize>> = input
      .iter()
      .map(|i| {
        i.chars()
          .map(|c| c.to_digit(10).unwrap() as usize)
          .collect()
      })
      .collect();

    let mut trailheads: Vec<(usize, usize)> = Vec::new();
    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == 0 {
          trailheads.push((x, y));
        }
      }
    }

    let mut total = 0;

    for trailhead in trailheads {
      total += part2_dfs(&array, trailhead);
    }

    return total.to_string();
  }
}

fn part1_dfs(
  array: &Vec<Vec<usize>>,
  visited: &mut HashSet<(usize, usize)>,
  pos: (usize, usize),
) -> usize {
  let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];

  visited.insert(pos);
  let mut total = if array[pos.1][pos.0] == 9 { 1 } else { 0 };
  for dir in directions {
    let ny = dir.1 + pos.1 as isize;
    let nx = dir.0 + pos.0 as isize;

    if ny < 0 || ny as usize >= array.len() || nx < 0 || nx as usize >= array[0].len() {
      continue;
    }
    let nyu = ny as usize;
    let nxu = nx as usize;

    if array[pos.1][pos.0] + 1 != array[nyu][nxu] {
      continue;
    }
    if visited.get(&(nxu, nyu)).is_some() {
      continue;
    }

    total += part1_dfs(&array, visited, (nxu, nyu));
  }
  return total;
}

fn part2_dfs(
  array: &Vec<Vec<usize>>,
  // visited: &mut HashSet<(usize, usize)>,
  pos: (usize, usize),
) -> usize {
  let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];

  // visited.insert(pos);
  if array[pos.1][pos.0] == 9 {
    return 1;
  }
  let mut total = 0;
  for dir in directions {
    let ny = dir.1 + pos.1 as isize;
    let nx = dir.0 + pos.0 as isize;

    if ny < 0 || ny as usize >= array.len() || nx < 0 || nx as usize >= array[0].len() {
      continue;
    }
    let nyu = ny as usize;
    let nxu = nx as usize;

    if array[pos.1][pos.0] + 1 != array[nyu][nxu] {
      continue;
    }
    // if visited.get(&(nxu, nyu)).is_some() {
    //     continue;
    // }

    total += part2_dfs(&array, (nxu, nyu));
  }
  return total;
}
