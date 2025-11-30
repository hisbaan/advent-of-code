use std::collections::{HashMap, HashSet};

use crate::Problem;

pub struct Day20 {}

impl Problem for Day20 {
  fn part1(&self, input: &[String]) -> String {
    let array: Vec<Vec<char>> = input.iter().map(|s| s.chars().collect()).collect();

    let mut start = (0, 0);
    let mut end = (0, 0);
    for y in 0..array.len() {
      for x in 0..array[0].len() {
        match array[y][x] {
          'S' => start = (x, y),
          'E' => end = (x, y),
          _ => {}
        }
      }
    }

    let path = solve(&array, &mut HashSet::new(), start, end);

    // for each step in the path, check for another step that is 2 away in x or y direction.
    // See how many steps that skips, that is the number of picoseconds saved
    let threshold = 100;
    let mut num_gt_threshold = 0;
    for (step_index, step) in path.iter().enumerate() {
      for (other_step_index, other_step) in path.iter().enumerate() {
        // only look at tiles that could be larger
        if other_step_index > step_index + 2 && (other_step_index - step_index) - 2 >= threshold {
          // check if tiles are 2 away from one-another
          if (step.1.abs_diff(other_step.1) == 2 && step.0 == other_step.0)
            || (step.0.abs_diff(other_step.0) == 2 && step.1 == other_step.1)
          {
            num_gt_threshold += 1;
          }
        }
      }
    }

    return num_gt_threshold.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let array: Vec<Vec<char>> = input.iter().map(|s| s.chars().collect()).collect();

    let mut start = (0, 0);
    let mut end = (0, 0);
    for y in 0..array.len() {
      for x in 0..array[0].len() {
        match array[y][x] {
          'S' => start = (x, y),
          'E' => end = (x, y),
          _ => {}
        }
      }
    }

    let path = solve(&array, &mut HashSet::new(), start, end);

    let mut cheats: HashMap<usize, usize> = HashMap::new();

    // for each step in the path, check for another step that is 2 away in x or y direction.
    // See how many steps that skips, that is the number of picoseconds saved
    let threshold = 50;
    let mut num_gt_threshold = 0;
    for (step_index, step) in path.iter().enumerate() {
      for (other_step_index, other_step) in path.iter().enumerate() {
        // only look at tiles that could be larger
        if other_step_index > step_index + 2 && (other_step_index - step_index) - 2 >= threshold {
          // println!("{:?}, {:?} | {}", step_index, other_step, (other_step_index - step_index) - 2);
          // check if tiles are <= 20 away from one-another
          if step.1.abs_diff(other_step.1) + step.0.abs_diff(other_step.0) <= 20 {
            *cheats
              .entry((other_step_index - step_index) - 2)
              .or_insert(0) += 1;
            num_gt_threshold += 1;
          }
        }
      }
    }

    println!("{:#?}", cheats);

    return num_gt_threshold.to_string();
  }
}

fn solve(
  array: &Vec<Vec<char>>,
  visited: &mut HashSet<(usize, usize)>,
  // path: &mut Vec<(usize, usize)>,
  pos: (usize, usize),
  end: (usize, usize),
) -> Vec<(usize, usize)> {
  let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];
  visited.insert(pos);
  for dir in directions {
    let nx = pos.0 as isize + dir.0;
    let ny = pos.1 as isize + dir.1;

    let next = (nx as usize, ny as usize);
    if array[next.1][next.0] == '#' {
      continue;
    }
    if visited.get(&next).is_some() {
      continue;
    }
    if next == end {
      return vec![pos, next];
    }
    let mut sol = solve(array, visited, next, end);
    sol.insert(0, pos);
    return sol;
  }
  return vec![];

  // let mut curr = strt;
  // loop {
  //     for dir in directions {
  //         let nx = curr.0 as isize + dir.0;
  //         let ny = curr.1 as isize + dir.1;
  //
  //         let check = (nx as usize, ny as usize);
  //         println!("checking: {:?} - {}", check, array[check.1][check.0]);
  //         if array[check.1][check.0] == '#' {
  //             continue;
  //         }
  //         if visited.get(&check).is_some() {
  //             continue;
  //         }
  //         visited.insert(check);
  //         path.push(check);
  //         if check == end {
  //             return path;
  //         }
  //         curr = check;
  //         break;
  //     }
  // }
}
