use std::collections::{HashMap, HashSet};

use crate::Problem;

pub struct Day08 {}

impl Problem for Day08 {
  fn part1(&self, input: &[String]) -> String {
    let mut array: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();
    let mut positions: HashMap<char, HashSet<(usize, usize)>> = HashMap::new();
    let mut antinodes: HashSet<(usize, usize)> = HashSet::new();

    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] != '.' {
          if positions.get(&array[y][x]).is_none() {
            positions.insert(array[y][x], HashSet::new());
          }
          positions.get_mut(&array[y][x]).unwrap().insert((x, y));
        }
      }
    }

    for pos in positions.values() {
      for &a in pos {
        for &b in pos {
          if a >= b {
            continue;
          };
          let dy = a.1.abs_diff(b.1);
          let dx = a.0.abs_diff(b.0);

          if a.1 > b.1 {
            if a.1 + dy < array.len() && a.0 as isize - dx as isize >= 0 {
              antinodes.insert((a.0 - dx, a.1 + dy));
            }
            if b.0 + dx < array[b.1].len() && b.1 as isize - dy as isize >= 0 {
              antinodes.insert((b.0 + dx, b.1 - dy));
            }
          } else {
            if a.1 as isize - dy as isize >= 0 && a.0 as isize - dx as isize >= 0 {
              antinodes.insert((a.0 - dx, a.1 - dy));
            }
            if b.1 + dy < array.len() && b.0 + dx < array[b.1].len() {
              antinodes.insert((b.0 + dx, b.1 + dy));
            }
          }
        }
      }
    }

    for (x, y) in &antinodes {
      array[*y][*x] = '#';
    }

    let total: usize = antinodes.len();

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut array: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();
    let mut positions: HashMap<char, HashSet<(usize, usize)>> = HashMap::new();
    let mut antinodes: HashSet<(usize, usize)> = HashSet::new();

    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] != '.' {
          if positions.get(&array[y][x]).is_none() {
            positions.insert(array[y][x], HashSet::new());
          }
          positions.get_mut(&array[y][x]).unwrap().insert((x, y));
        }
      }
    }

    for pos in positions.values() {
      for &a in pos {
        for &b in pos {
          if a >= b {
            continue;
          };
          let dy = b.1 as isize - a.1 as isize;
          let dx = b.0 as isize - a.0 as isize;

          antinodes.insert(a);

          for i in 1..array.len() as isize {
            let new_y_pos = a.1 as isize + i * dy;
            let new_y_neg = a.1 as isize - i * dy;
            let new_x_pos = a.0 as isize + i * dx;
            let new_x_neg = a.0 as isize - i * dx;

            if (0..array[0].len() as isize).contains(&new_x_pos)
              && (0..array.len() as isize).contains(&new_y_pos)
            {
              antinodes.insert((new_x_pos as usize, new_y_pos as usize));
            }
            if (0..array[0].len() as isize).contains(&new_x_neg)
              && (0..array.len() as isize).contains(&new_y_neg)
            {
              antinodes.insert((new_x_neg as usize, new_y_neg as usize));
            }
          }
        }
      }
    }

    for (x, y) in &antinodes {
      array[*y][*x] = '#';
    }

    let total: usize = antinodes.len();

    return total.to_string();
  }
}
