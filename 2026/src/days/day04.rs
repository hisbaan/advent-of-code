use std::{cmp::max, collections::HashSet};

use crate::Problem;

pub struct Day04 {}

impl Problem for Day04 {
  fn part1(&self, input: &[String]) -> String {
    let mut count = 0;

    for line in input {
      let bytes = line.bytes().collect::<Vec<u8>>();
      let min = max(
        1,
        bytes
          .clone()
          .into_iter()
          .filter(|&b| b != b'?')
          .collect::<HashSet<u8>>()
          .len(),
      );

      let mut local_count = 0;

      for k in min..line.len() {
        let mut pattern = vec![b'?'; k];
        let mut fail = false;

        for i in 0..bytes.len() {
          if bytes[i] == b'?' {
            continue;
          }
          if pattern[i % k] == b'?' {
            pattern[i % k] = bytes[i];
            continue;
          }
          if pattern[i % k] != bytes[i] {
            fail = true;
            break;
          }
        }

        if fail {
          continue;
        }
        local_count = k;
        break;
      }

      count = count
        + if local_count == 0 {
          line.len()
        } else {
          local_count
        };
    }

    return count.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut count = 0;

    let line = input.join("");

    let bytes = line.bytes().collect::<Vec<u8>>();
    let min = max(
      1,
      bytes
        .clone()
        .into_iter()
        .filter(|&b| b != b'?')
        .collect::<HashSet<u8>>()
        .len(),
    );

    for k in min..line.len() {
      let mut pattern = vec![b'?'; k];
      let mut fail = false;

      for i in 0..bytes.len() {
        if bytes[i] == b'?' {
          continue;
        }
        if pattern[i % k] == b'?' {
          pattern[i % k] = bytes[i];
          continue;
        }
        if pattern[i % k] != bytes[i] {
          fail = true;
          break;
        }
      }

      if fail {
        continue;
      }
      count = k;
      break;
    }

    if count == 0 {
      count = line.len();
    }

    return count.to_string();
  }
}

#[test]
fn part_1_example() {
  let input = &[
    "rgbrgbrgbr",
    "?rv",
    "o??v???y",
    "??bg?v??",
    "??b?????",
    "???",
  ]
  .map(String::from);
  assert_eq!((Day04 {}).part1(input), "16");
}

#[test]
fn part_1_rxxog() {
  let input = &["r??og"].map(String::from);
  assert_eq!((Day04 {}).part1(input), "5");
}

#[test]
fn part_2_example() {
  let input = &[
    "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??", "?y??v?or",
    "????r?o", "??", "?????", "?r??v?r",
  ]
  .map(String::from);
  assert_eq!((Day04 {}).part2(input), "16");
}
