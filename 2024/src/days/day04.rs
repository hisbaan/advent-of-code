use std::collections::VecDeque;

use crate::Problem;

pub struct Day04 {}

impl Problem for Day04 {
  fn part1(&self, input: &[String]) -> String {
    const DIRECTIONS: [(isize, isize); 8] = [
      (-1, -1),
      (-1, 0),
      (-1, 1),
      (0, -1),
      (0, 1),
      (1, -1),
      (1, 0),
      (1, 1),
    ];

    let array: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();

    let mut total = 0;
    for y in 0..array.len() {
      for x in 0..array[y].len() {
        for direction in DIRECTIONS {
          if search(
            &array,
            x,
            y,
            direction.1,
            direction.0,
            VecDeque::from(['X', 'M', 'A', 'S']),
          ) {
            total += 1;
          }
        }
      }
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let array: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();

    let mut total = 0;
    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == 'A' {
          if !(x >= 1 && x + 1 < array[y].len() && y >= 1 && y + 1 < array.len()) {
            continue;
          }

          if array[y + 1][x + 1] == 'M'
            && array[y + 1][x - 1] == 'M'
            && array[y - 1][x + 1] == 'S'
            && array[y - 1][x - 1] == 'S'
          {
            total += 1
          }
          if array[y + 1][x + 1] == 'S'
            && array[y + 1][x - 1] == 'S'
            && array[y - 1][x + 1] == 'M'
            && array[y - 1][x - 1] == 'M'
          {
            total += 1
          }
          if array[y + 1][x + 1] == 'M'
            && array[y + 1][x - 1] == 'S'
            && array[y - 1][x + 1] == 'M'
            && array[y - 1][x - 1] == 'S'
          {
            total += 1
          }
          if array[y + 1][x + 1] == 'S'
            && array[y + 1][x - 1] == 'M'
            && array[y - 1][x + 1] == 'S'
            && array[y - 1][x - 1] == 'M'
          {
            total += 1
          }
        }
      }
    }

    return total.to_string();
  }
}

fn search(
  array: &Vec<Vec<char>>,
  x: usize,
  y: usize,
  x_direction: isize,
  y_direction: isize,
  remaining: VecDeque<char>,
) -> bool {
  if remaining.is_empty() {
    return true;
  }

  if !(x < array[y].len() && y < array.len()) {
    return false;
  }

  let mut new_remaining = remaining.clone();
  let letter = new_remaining.pop_front().unwrap();
  if !(array[y][x] == letter) {
    return false;
  }

  if x as isize + x_direction < 0 || y as isize + y_direction < 0 {
    return false;
  }

  println!("{} {}", x, x_direction);

  return search(
    array,
    x + x_direction as usize, // TODO panic form here should be prevented by the above
    y + y_direction as usize,
    x_direction,
    y_direction,
    new_remaining,
  );
}
