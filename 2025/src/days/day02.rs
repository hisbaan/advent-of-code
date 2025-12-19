use crate::Problem;

pub struct Day02 {}

impl Problem for Day02 {
  fn part1(&self, input: &[String]) -> String {
    let ranges = input[0].split(",");
    let mut sum = 0;

    for range in ranges {
      let mut split = range.split("-");
      let start: usize = split.next().unwrap().parse().unwrap();
      let end: usize = split.next().unwrap().parse().unwrap();

      for num in start..=end {
        let num_chars: Vec<char> = num.to_string().chars().collect();
        let length = num_chars.len();

        if length % 2 == 1 {
          continue;
        }

        let length_div_2 = length / 2;
        let mut is_invalid = true;
        for i in 0..length_div_2 {
          if num_chars[i] != num_chars[i + length_div_2] {
            is_invalid = false;
            break;
          }
        }
        if is_invalid {
          sum += num;
        }
      }
    }

    return sum.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let ranges = input[0].split(",");
    let mut sum = 0;

    for range in ranges {
      let mut split = range.split("-");
      let start: usize = split.next().unwrap().parse().unwrap();
      let end: usize = split.next().unwrap().parse().unwrap();

      for num in start..=end {
        if is_repeated_substring(num.to_string()) {
          sum += num;
        }
      }
    }

    return sum.to_string();
  }
}

fn is_repeated_substring(input: String) -> bool {
  let length = input.len();

  for i in 1..=length / 2 {
    if length % i != 0 {
      continue;
    }
    if input[0..i].repeat(length / i) == input {
      return true;
    }
  }

  return false;
}

#[test]
fn part_1_example() {
  let input = &["11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124"].map(String::from);
  assert_eq!((Day02 {}).part1(input), "1227775554");
}

#[test]
fn part_2_example() {
  let input = &["11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124"].map(String::from);
  assert_eq!((Day02 {}).part2(input), "4174379265");
}
