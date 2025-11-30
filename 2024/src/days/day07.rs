use crate::Problem;

pub struct Day07 {}

impl Problem for Day07 {
  fn part1(&self, input: &[String]) -> String {
    let mut array: Vec<(usize, Vec<usize>)> = Vec::new();

    for line in input {
      let split = line.split(": ").collect::<Vec<&str>>();
      let result = split[0].parse::<usize>().unwrap();
      let values = split[1]
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap())
        .collect::<Vec<usize>>();
      array.push((result, values));
    }

    let mut total = 0;
    for equation in array {
      let mut so_far: Vec<Vec<usize>> = Vec::new();

      so_far.push(Vec::from([equation.1[0]]));
      for i in 1..equation.1.len() {
        so_far.push(Vec::new());
        for prev in so_far[i - 1].to_vec() {
          so_far[i].push(prev * equation.1[i]);
          so_far[i].push(prev + equation.1[i]);
        }
      }

      if so_far[so_far.len() - 1].iter().any(|n| *n == equation.0) {
        total += equation.0;
      };
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut array: Vec<(usize, Vec<usize>)> = Vec::new();

    for line in input {
      let split = line.split(": ").collect::<Vec<&str>>();
      let result = split[0].parse::<usize>().unwrap();
      let values = split[1]
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap())
        .collect::<Vec<usize>>();
      array.push((result, values));
    }

    let mut total = 0;
    for equation in array {
      let mut so_far: Vec<Vec<usize>> = Vec::new();

      so_far.push(Vec::from([equation.1[0]]));
      for i in 1..equation.1.len() {
        so_far.push(Vec::new());
        for prev in so_far[i - 1].to_vec() {
          so_far[i].push(prev * equation.1[i]);
          so_far[i].push(prev + equation.1[i]);
          so_far[i].push(
            [prev.to_string(), equation.1[i].to_string()]
              .concat()
              .parse::<usize>()
              .unwrap(),
          );
        }
      }

      if so_far[so_far.len() - 1].iter().any(|n| *n == equation.0) {
        total += equation.0;
      };
    }

    return total.to_string();
  }
}
