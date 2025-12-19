use crate::Problem;

pub struct Day01 {}

impl Problem for Day01 {
  fn part1(&self, input: &[String]) -> String {
    let mut curr: isize = 50;
    let mut count: isize = 0;
    for line in input {
      if line.is_empty() {
        continue;
      }

      let dir = line.chars().next().unwrap();
      let num: isize = line[1..].parse().unwrap();
      match dir {
        'L' => curr -= num,
        'R' => curr += num,
        _ => {
          panic!("invalid dir")
        }
      }

      if curr % 100 == 0 {
        count += 1;
      }
    }

    return count.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut curr: isize = 50;
    let mut count: isize = 0;

    for line in input {
      if line.is_empty() {
        continue;
      }

      let dir = line.chars().next().unwrap();
      let num: isize = line[1..].trim().parse().unwrap();

      let prev = curr;

      curr = match dir {
        'L' => curr - num,
        'R' => curr + num,
        _ => panic!("invalid dir"),
      };

      if curr > prev {
        count += curr.div_euclid(100) - prev.div_euclid(100);
      } else if curr < prev {
        count += (prev - 1).div_euclid(100) - (curr - 1).div_euclid(100);
      }
    }

    count.to_string()
  }
}

#[test]
fn part_2_right_50_left_50() {
  let input: &[String] = &["R50", "L50"].map(String::from);
  assert_eq!((Day01 {}).part2(input), "1");
}

#[test]
fn part_2_right_50_right_50() {
  let input: &[String] = &["R50", "R50"].map(String::from);
  assert_eq!((Day01 {}).part2(input), "1");
}

#[test]
fn part_2_left_150_left_50() {
  let input: &[String] = &["L150", "L50"].map(String::from);
  assert_eq!((Day01 {}).part2(input), "2");
}

#[test]
fn part_2_left_150_right_50() {
  let input: &[String] = &["L150", "R50"].map(String::from);
  assert_eq!((Day01 {}).part2(input), "2");
}

#[test]
fn part_2_right_150_left_50() {
  let input: &[String] = &["R150", "L50"].map(String::from);
  assert_eq!((Day01 {}).part2(input), "2");
}

#[test]
fn part_2_right_150_right_50() {
  let input: &[String] = &["R150", "R50"].map(String::from);
  assert_eq!((Day01 {}).part2(input), "2");
}

#[test]
fn part_2_left_50_left_1() {
  let input: &[String] = &["L50", "L1"].map(String::from);
  assert_eq!((Day01 {}).part2(input), "1");
}
