use crate::Problem;

pub struct Day09 {}

impl Problem for Day09 {
  fn part1(&self, input: &[String]) -> String {
    let blocks = input[0]
      .chars()
      .map(|c| c.to_digit(10).unwrap())
      .collect::<Vec<u32>>();
    let mut drive: Vec<isize> = Vec::new();

    let mut id = 0;
    for i in 0..blocks.len() {
      let character = if i % 2 == 0 { id } else { -1 };
      if character != -1 {
        id += 1;
      }
      for _ in 0..blocks[i] {
        drive.push(character);
      }
    }

    for i in 0..drive.len() {
      if drive[i] == -1 {
        let last_index = last_non_dot(&drive);
        if last_index < i {
          break;
        }
        drive.swap(i, last_index);
      }
    }

    return checksum(&drive).to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let blocks = input[0]
      .chars()
      .map(|c| c.to_digit(10).unwrap())
      .collect::<Vec<u32>>();
    let mut drive: Vec<isize> = Vec::new();

    let mut id = 0;
    for i in 0..blocks.len() {
      let character = if i % 2 == 0 { id } else { -1 };
      if character != -1 {
        id += 1;
      }
      for _ in 0..blocks[i] {
        drive.push(character);
      }
    }

    for i in (0..id).rev() {
      let (block_start, block_size) = find_block(i, &drive);
      let (space_start, _space_size) = find_space_of_min_size(block_size, &drive);

      if space_start == -1 {
        continue;
      }

      if block_start < space_start as usize {
        continue;
      }

      for j in 0..block_size {
        drive[space_start as usize + j] = i;
      }
      for j in 0..block_size {
        drive[block_start + j] = -1;
      }
    }

    return checksum(&drive).to_string();
  }
}

// index, size
fn find_block(id: isize, list: &Vec<isize>) -> (usize, usize) {
  let index = list.iter().position(|&n| n == id).unwrap();
  let last_index = list.len() - list.iter().rev().position(|&n| n == id).unwrap() - 1;
  let size = last_index - index + 1;
  return (index, size);
}

// index, size
fn find_space_of_min_size(min_size: usize, list: &Vec<isize>) -> (isize, usize) {
  let mut index = -1;
  for i in 0..list.len() {
    if index == -1 && list[i] == -1 {
      index = i as isize;
    }
    if index != -1 && list[i] != -1 {
      let size = i - index as usize;
      if size >= min_size {
        return (index, size);
      }
      index = -1;
    }
  }
  return (-1, 0);
}

fn last_non_dot(list: &Vec<isize>) -> usize {
  for i in (0..list.len()).rev() {
    if list[i] != -1 {
      return i;
    }
  }
  return 0;
}

fn checksum(list: &Vec<isize>) -> usize {
  let mut total = 0;
  for i in 0..list.len() {
    if list[i] == -1 {
      continue;
    }
    total += i * list[i] as usize;
  }
  return total;
}
