use std::collections::HashMap;

use crate::Problem;

pub struct Day11 {}

impl Problem for Day11 {
  fn part1(&self, input: &[String]) -> String {
    let mut stones: Vec<usize> = input[0]
      .split_whitespace()
      .map(|s| s.parse::<usize>().unwrap())
      .collect();

    for _ in 0..25 {
      let mut new_stones: Vec<usize> = Vec::new();
      for stone in stones {
        if stone == 0 {
          new_stones.push(1);
          continue;
        }
        let digits = num_digits(stone);
        if digits % 2 == 0 {
          let temp = stone.to_string();
          let (left, right) = temp.split_at(digits / 2);
          new_stones.push(left.parse::<usize>().unwrap());
          new_stones.push(right.parse::<usize>().unwrap());
          continue;
        }
        new_stones.push(stone * 2024);
      }
      stones = new_stones;
    }

    return stones.len().to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let stones: Vec<usize> = input[0]
      .split_whitespace()
      .map(|s| s.parse::<usize>().unwrap())
      .collect();

    let mut cache: HashMap<(usize, usize), usize> = HashMap::new();
    let mut total = 0;
    for stone in stones {
      println!("{stone}");
      total += solve(stone, 75, &mut cache);
    }
    return total.to_string();
  }
}

fn solve(num: usize, steps: usize, cache: &mut HashMap<(usize, usize), usize>) -> usize {
  if steps == 0 {
    return 1;
  }
  if let Some(val) = cache.get(&(num, steps)) {
    return *val;
  };

  let val: usize;
  let digits = num_digits(num);

  if num == 0 {
    val = solve(1, steps - 1, cache);
  } else if digits % 2 == 0 {
    let temp = num.to_string();
    let (left, right) = temp.split_at(digits / 2);
    val = solve(left.parse::<usize>().unwrap(), steps - 1, cache)
      + solve(right.parse::<usize>().unwrap(), steps - 1, cache);
  } else {
    val = solve(num * 2024, steps - 1, cache);
  }

  cache.insert((num, steps), val);
  return val;
}

fn num_digits(num: usize) -> usize {
  let mut n = num;
  let mut digits = 0;
  while n > 0 {
    n = n / 10;
    digits += 1
  }
  return digits;
}
