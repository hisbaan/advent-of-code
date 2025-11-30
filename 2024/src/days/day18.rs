use std::collections::{HashMap, HashSet};

use crate::Problem;

pub struct Day18 {}

impl Problem for Day18 {
  fn part1(&self, input: &[String]) -> String {
    let positions = input
      .iter()
      .map(|c| {
        c.split(",")
          .map(|n| n.parse::<usize>().unwrap())
          .collect::<Vec<usize>>()
      })
      .collect::<Vec<Vec<usize>>>();
    let size = 71;
    let mut array = vec![vec!['.'; size]; size];

    // add positions
    for i in 0..1024 {
      array[positions[i][1]][positions[i][0]] = '#';
    }

    // solve maze
    if let Some((sol, _)) = solve(&array) {
      return sol.to_string();
    }
    return "no solution".to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let positions = input
      .iter()
      .map(|c| {
        c.split(",")
          .map(|n| n.parse::<usize>().unwrap())
          .collect::<Vec<usize>>()
      })
      .collect::<Vec<Vec<usize>>>();
    let size = 71;
    let mut array = vec![vec!['.'; size]; size];

    let init = 1024;
    let mut i = init;
    let mut curr_path: Vec<(usize, usize)> = vec![];
    loop {
      array[positions[i][1]][positions[i][0]] = '#';
      if i == init || curr_path.contains(&(positions[i][0], positions[i][1])) {
        if let Some(solution) = solve(&array) {
          curr_path = solution.1;
        } else {
          return format!("{},{}", positions[i][0], positions[i][1]);
        }
      }
      i += 1;
    }
  }
}

fn solve(array: &Vec<Vec<char>>) -> Option<(usize, Vec<(usize, usize)>)> {
  let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];

  let mut not_seen: HashSet<(usize, usize)> = HashSet::new();
  let mut dist: HashMap<(usize, usize), usize> = HashMap::new();
  let mut prev: HashMap<(usize, usize), (usize, usize)> = HashMap::new();

  for y in 0..array.len() {
    for x in 0..array[0].len() {
      if array[y][x] != '#' {
        not_seen.insert((x, y));
      }
    }
  }

  dist.insert((0, 0), 0);
  while !not_seen.is_empty() {
    let (curr_cost, curr) = not_seen
      .iter()
      .map(|pos| (*dist.get(pos).unwrap_or(&usize::MAX), *pos))
      .min()
      .unwrap();
    not_seen.remove(&curr);
    if curr_cost == usize::MAX {
      continue;
    }

    for dir in directions {
      let nx = curr.0 as isize + dir.0;
      let ny = curr.1 as isize + dir.1;

      if !((0..array[0].len() as isize).contains(&nx) && (0..array.len() as isize).contains(&ny)) {
        continue;
      }

      let next = (nx as usize, ny as usize);
      let next_cost = curr_cost + 1;

      if array[curr.1][curr.0] == '#' {
        continue;
      }

      if next_cost < *dist.get(&next).unwrap_or(&usize::MAX) {
        dist.insert(next, next_cost);
        prev.insert(next, curr);
      }
    }
  }

  if let Some(cost) = dist.get(&(array.len() - 1, array[0].len() - 1)) {
    let mut curr = (array.len() - 1, array[0].len() - 1);
    let mut path = vec![curr];
    while curr != (0, 0) {
      if let Some(next) = prev.get(&curr) {
        path.push(*next);
        curr = *next;
      } else {
        return None;
      }
    }
    return Some((*cost, path));
  } else {
    return None;
  }
}
