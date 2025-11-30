use std::collections::HashSet;

use crate::Problem;

pub struct Day06 {}

impl Problem for Day06 {
  fn part1(&self, input: &[String]) -> String {
    let mut array: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();

    let mut pos_x: isize = 0;
    let mut pos_y: isize = 0;

    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == '^' {
          pos_x = x as isize;
          pos_y = y as isize;
        }
      }
    }

    let directions: Vec<(isize, isize)> = Vec::from([(-1, 0), (0, 1), (1, 0), (0, -1)]);
    let mut current_direction = 0;
    loop {
      array[pos_y as usize][pos_x as usize] = 'X';

      let next_y = pos_y + directions[current_direction].0;
      let next_x = pos_x + directions[current_direction].1;

      // check if escaped
      if !(next_y < array.len() as isize
        && next_x < array.len() as isize
        && next_y >= 0
        && next_x >= 0)
      {
        break;
      }

      // check if next is # and turn
      if array[next_y as usize][next_x as usize] == '#' {
        current_direction = (current_direction + 1) % directions.len();
        continue;
      }

      // move
      pos_x = next_x;
      pos_y = next_y;
    }

    let mut total = 0;
    for line in array {
      for char in line {
        if char == 'X' {
          total += 1;
        }
      }
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut array: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();

    let mut pos_x: isize = 0;
    let mut pos_y: isize = 0;

    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == '^' {
          pos_x = x as isize;
          pos_y = y as isize;
        }
      }
    }

    let starting_y = pos_y as usize;
    let starting_x = pos_x as usize;

    let directions: Vec<(isize, isize)> = Vec::from([(-1, 0), (0, 1), (1, 0), (0, -1)]);
    let mut current_direction = 0;
    loop {
      array[pos_y as usize][pos_x as usize] = 'X';

      let next_y = pos_y + directions[current_direction].0;
      let next_x = pos_x + directions[current_direction].1;

      // check if escaped
      if !(next_y < array.len() as isize
        && next_x < array.len() as isize
        && next_y >= 0
        && next_x >= 0)
      {
        break;
      }

      // check if next is # and turn
      if array[next_y as usize][next_x as usize] == '#' {
        current_direction = (current_direction + 1) % directions.len();
        continue;
      }

      // move
      pos_x = next_x;
      pos_y = next_y;
    }

    let mut possible_spots: HashSet<(usize, usize)> = HashSet::new();
    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == 'X' && !(y == starting_y && x == starting_x) {
          possible_spots.insert((y, x));
        }
      }
    }

    let mut total = 0;
    for (possible_y, possible_x) in possible_spots {
      let mut arr: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();
      pos_y = starting_y as isize;
      pos_x = starting_x as isize;
      arr[possible_y][possible_x] = '#';
      current_direction = 0;
      loop {
        let new_char = match arr[pos_y as usize][pos_x as usize] {
          '^' => 'a',
          '.' => 'a',
          'a' => 'b',
          'b' => 'c',
          'c' => 'd',
          _ => '.',
        };

        arr[pos_y as usize][pos_x as usize] = new_char;

        let next_y = pos_y + directions[current_direction].0;
        let next_x = pos_x + directions[current_direction].1;

        // check if escaped
        if !(next_y < arr.len() as isize
          && next_x < arr[0].len() as isize
          && next_y >= 0
          && next_x >= 0)
        {
          break;
        }

        if arr[next_y as usize][next_x as usize] == 'd' {
          total += 1;
          break;
        }

        if arr[next_y as usize][next_x as usize] == '#' {
          current_direction = (current_direction + 1) % directions.len();
          continue;
        }

        // move
        pos_x = next_x;
        pos_y = next_y;
      }
    }

    return total.to_string();
  }
}
