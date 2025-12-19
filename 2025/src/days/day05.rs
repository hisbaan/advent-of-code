use crate::Problem;
use std::cmp::{max};

pub struct Day05 {}

impl Problem for Day05 {
  fn part1(&self, input: &[String]) -> String {
    let mut fresh: Vec<(usize, usize)> = vec![];
    let mut count = 0;

    let mut counting_fresh = true;
    for line in input {
      if line == "" {
        counting_fresh = false;
        continue;
      }

      if counting_fresh {
        let mut split = line.split('-');
        fresh.push((
          split.next().unwrap().parse::<usize>().unwrap(),
          split.next().unwrap().parse::<usize>().unwrap(),
        ));
      } else {
        let num = line.parse::<usize>().unwrap();
        for range in &fresh {
          if num >= range.0 && num <= range.1 {
            count += 1;
            break;
          }
        }
      }
    }

    return count.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut fresh: Vec<(usize, usize)> = vec![];
    let mut count = 0;

    for line in input {
      if line == "" {
        break;
      }

      let mut split = line.split('-');
      fresh.push((
        split.next().unwrap().parse::<usize>().unwrap(),
        split.next().unwrap().parse::<usize>().unwrap(),
      ));
    }

    fresh.sort();
    let mut merged_ranges: Vec<(usize, usize)> = vec![];

    for i in 0..fresh.len() {
      let r1 = fresh[i];
      if let Some(r2) = merged_ranges.last_mut() {
        if r1.1 < r2.0 || r2.1 < r1.0 {
          // disjoint ranges
          merged_ranges.push(r1);
          continue;
        }

        // not disjoint
        // merge the ranges
        r2.1 = max(r1.1, r2.1);
      } else {
        merged_ranges.push(r1);
      }
    }

    for range in &merged_ranges {
      count += range.1 - range.0 + 1;
    }

    return count.to_string();
  }
}

#[test]
fn part_1_example() {
  let input = &[
    "3-5", "10-14", "16-20", "12-18", "", "1", "5", "8", "11", "17", "32",
  ]
  .map(String::from);
  assert_eq!((Day05 {}).part1(input), "3");
}

#[test]
fn part_2_example() {
  let input = &[
    "3-5", "10-14", "16-20", "12-18", "", "1", "5", "8", "11", "17", "32",
  ]
  .map(String::from);
  assert_eq!((Day05 {}).part2(input), "14");
}
