use crate::Problem;

pub struct Day02 {}

impl Problem for Day02 {
  fn part1(&self, input: &[String]) -> String {
    let mut num_safe = 0;

    for line in input {
      let levels: Vec<usize> = line
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap())
        .collect();
      if check_line(&levels) {
        num_safe += 1;
      }
    }

    return num_safe.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut num_safe = 0;

    for line in input {
      if part_2_helper(line) {
        num_safe += 1;
      }
    }

    return num_safe.to_string();
  }
}

fn check_line(levels: &[usize]) -> bool {
  let ascending = levels[0] < levels[1];
  for i in 1..levels.len() {
    if (levels[i - 1] < levels[i]) != ascending {
      return false;
    }
    let diff = levels[i - 1].abs_diff(levels[i]);
    if diff < 1 || diff > 3 {
      return false;
    }
  }

  return true;
}

fn part_2_helper(line: &String) -> bool {
  let levels: Vec<usize> = line
    .split_whitespace()
    .map(|s| s.parse::<usize>().unwrap())
    .collect();

  if check_line(&levels) {
    return true;
  }
  for j in 0..levels.len() {
    let new_levels: Vec<usize> = levels
      .clone()
      .into_iter()
      .enumerate()
      .filter(|&(index, _)| index != j)
      .map(|(_, e)| e)
      .collect();
    if check_line(&new_levels) {
      return true;
    }
  }
  return false;
}
