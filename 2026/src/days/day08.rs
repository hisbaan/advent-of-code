use crate::Problem;

pub struct Day08 {}

impl Problem for Day08 {
  fn part1(&self, input: &[String]) -> String {
    let mut seed = input[0].split(' ').last().unwrap().to_string();
    let password_start: usize = input[1].split(' ').last().unwrap().parse().unwrap();
    let password_length: usize = input[2].split(' ').last().unwrap().parse().unwrap();

    let mut n = 0;
    while seed.len() <= password_start + password_length {
      let append: String = seed[n..n + n + 1].chars().rev().collect();
      seed.push_str(&append);
      n += 1;
    }

    return seed[password_start - 1..password_start - 1 + password_length].to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let seed = input[0].split(' ').last().unwrap().to_string();
    let password_start: usize = input[1].split(' ').last().unwrap().parse::<usize>().unwrap() + 100000000000000;
    let password_length: usize = input[2].split(' ').last().unwrap().parse().unwrap();

    let find_n = |pos: usize| {
      let mut len = seed.len();
      let mut max_n = 0;
      while len <= pos {
        len += max_n + 1;
        max_n += 1;
      }
      return (max_n, len);
    };

    let mut password: Vec<char> = Vec::new();

    for index in password_start - 1..password_start - 1 + password_length {
      let mut pos = index;
      while pos >= seed.len() {
        let (n, len) = find_n(pos);
        pos = (len - 1 - pos) + (n - 1);
      }
      password.push(seed.chars().nth(pos).unwrap());
    }

    return password.iter().collect();
  }
}

#[test]
fn part_1_example() {
  let input = &["Seed: abcde", "Password start: 60", "Password length: 8"].map(String::from);
  assert_eq!((Day08 {}).part1(input), "dceacbed");
}

#[test]
fn part_2_example() {
  let input = &["Seed: abcde", "Password start: 60", "Password length: 8"].map(String::from);
  assert_eq!((Day08 {}).part2(input), "edebcaac");
}
