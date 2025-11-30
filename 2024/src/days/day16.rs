use std::{
  collections::{HashMap, HashSet},
  iter::once,
};

use crate::Problem;

pub struct Day16 {}

impl Problem for Day16 {
  fn part1(&self, input: &[String]) -> String {
    let array: Vec<Vec<char>> = input.iter().map(|line| line.chars().collect()).collect();

    let mut pos = (0, 0);
    for y in 0..array.len() {
      for x in 0..array[0].len() {
        if array[y][x] == 'S' {
          pos = (x, y)
        }
      }
    }

    let cost = try_move(&array, &mut HashMap::new(), pos, 1, 0);

    return cost.unwrap_or(0).to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let part_1_sol = 83444;
    // let part_1_sol = 11048;
    let array: Vec<Vec<char>> = input.iter().map(|line| line.chars().collect()).collect();

    let mut pos = (0, 0);
    for y in 0..array.len() {
      for x in 0..array[0].len() {
        if array[y][x] == 'S' {
          pos = (x, y)
        }
      }
    }

    if let Some(val) = find_best_paths(&array, &mut HashMap::new(), pos, 1, 0, part_1_sol) {
      // for y in 0..array.len() {
      //     for x in 0..array[0].len() {
      //         if val.contains(&(x, y)) {
      //             // print!("O");
      //         } else {
      //             print!("{}", array[y][x]);
      //         }
      //     }
      //     println!("");
      // }
      return val.len().to_string();
    } else {
      return "None".to_string();
    }
  }
}

// seen set
// if current cost > max cost return none
// if end tile and cost is equal, return current
// if some, return val + current for all possible paths
// if none, return none
fn find_best_paths(
  array: &Vec<Vec<char>>,
  seen: &mut HashMap<(usize, usize, usize), usize>,
  pos: (usize, usize),
  facing: usize,
  so_far: usize,
  max_score: usize,
) -> Option<HashSet<(usize, usize)>> {
  let directions = [
    (0, -1), // north
    (1, 0),  // east
    (0, 1),  //south
    (-1, 0), // west
  ];

  if so_far > max_score {
    // println!("eliminated branch ending at {:?} - {}", pos, facing);
    return None;
  }

  if array[pos.1][pos.0] == 'E' {
    println!("found end");
    return Some(HashSet::from([pos]));
  }

  seen.insert((pos.0, pos.1, facing), so_far);
  let mut costs: HashSet<(usize, usize)> = HashSet::new();

  // try to move in the facing direction
  {
    let nx = (pos.0 as isize + directions[facing].0) as usize;
    let ny = (pos.1 as isize + directions[facing].1) as usize;

    if array[ny][nx] != '#'
      && (seen.get(&(nx, ny, facing)).is_none()
        || *seen.get(&(nx, ny, facing)).unwrap() >= so_far + 1)
    {
      if let Some(val) = find_best_paths(array, seen, (nx, ny), facing, so_far + 1, max_score) {
        // println!("adding costs {:?}", val);
        costs.extend(val.iter().chain(once(&pos)));
      }
    }
  }

  // try to turn left
  {
    let f = (facing + 3) % 4;
    if seen.get(&(pos.0, pos.1, f)).is_none()
      || *seen.get(&(pos.0, pos.1, f)).unwrap() >= so_far + 1000
    {
      if let Some(val) = find_best_paths(array, seen, pos, f, so_far + 1000, max_score) {
        // println!("adding costs {:?}", val);
        costs.extend(val.iter().chain(once(&pos)));
      }
    }
  }

  // try to turn righ
  {
    let f = (facing + 1) % 4;
    if seen.get(&(pos.0, pos.1, f)).is_none()
      || *seen.get(&(pos.0, pos.1, f)).unwrap() >= so_far + 1000
    {
      if let Some(val) = find_best_paths(array, seen, pos, f, so_far + 1000, max_score) {
        // println!("adding costs {:?}", val);
        costs.extend(val.iter().chain(once(&pos)));
      }
    }
  }

  // return min from array or none
  return if costs.len() > 0 {
    // println!("returning costs {:?}", costs);
    Some(costs)
  } else {
    None
  };
}

fn try_move(
  array: &Vec<Vec<char>>,
  seen: &mut HashMap<(usize, usize, usize), usize>,
  pos: (usize, usize),
  facing: usize,
  so_far: usize,
) -> Option<usize> {
  let directions = [
    (0, -1), // north
    (1, 0),  // east
    (0, 1),  //south
    (-1, 0), // west
  ];

  if array[pos.1][pos.0] == 'E' {
    return Some(so_far);
  }

  seen.insert((pos.0, pos.1, facing), so_far);
  let mut costs: Vec<usize> = Vec::new();

  // try to move in the facing direction
  {
    let nx = (pos.0 as isize + directions[facing].0) as usize;
    let ny = (pos.1 as isize + directions[facing].1) as usize;

    if array[ny][nx] != '#'
      && (seen.get(&(nx, ny, facing)).is_none()
        || *seen.get(&(nx, ny, facing)).unwrap() > so_far + 1)
    {
      if let Some(val) = try_move(array, seen, (nx, ny), facing, so_far + 1) {
        costs.push(val);
      }
    }
  }

  // try to turn left
  {
    let f = (facing + 3) % 4;
    if seen.get(&(pos.0, pos.1, f)).is_none()
      || *seen.get(&(pos.0, pos.1, f)).unwrap() > so_far + 1000
    {
      if let Some(val) = try_move(array, seen, pos, f, so_far + 1000) {
        costs.push(val);
      }
    }
  }

  // try to turn righ
  {
    let f = (facing + 1) % 4;
    if seen.get(&(pos.0, pos.1, f)).is_none()
      || *seen.get(&(pos.0, pos.1, f)).unwrap() > so_far + 1000
    {
      if let Some(val) = try_move(array, seen, pos, f, so_far + 1000) {
        costs.push(val);
      }
    }
  }

  // return min from array or none
  return costs.iter().copied().min();
}
