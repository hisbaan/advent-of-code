use crate::Problem;

pub struct Day06 {}

impl Problem for Day06 {
  fn part1(&self, input: &[String]) -> String {
    let mut homework_problems: Vec<Homework> = input
      .last()
      .unwrap()
      .split_whitespace()
      .map(|o| {
        if o == "*" {
          Homework {
            action: Operator::Mult,
            nums: vec![],
          }
        } else {
          Homework {
            action: Operator::Add,
            nums: vec![],
          }
        }
      })
      .collect();

    for i in 0..input.len() - 1 {
      let items: Vec<usize> = input[i]
        .split_whitespace()
        .map(|num| num.parse().unwrap())
        .collect();

      for j in 0..items.len() {
        homework_problems[j].nums.push(items[j]);
      }
    }

    let mut sum = 0;
    for problem in homework_problems {
      let val = match problem.action {
        Operator::Mult => problem
          .nums
          .into_iter()
          .reduce(|acc, num| acc * num)
          .unwrap(),
        Operator::Add => problem
          .nums
          .into_iter()
          .reduce(|acc, num| acc + num)
          .unwrap(),
      };

      sum += val;
    }

    return sum.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut homework_problems: Vec<Homework> = input
      .last()
      .unwrap()
      .split_whitespace()
      .map(|o| {
        if o == "*" {
          Homework {
            action: Operator::Mult,
            nums: vec![],
          }
        } else {
          Homework {
            action: Operator::Add,
            nums: vec![],
          }
        }
      })
      .collect();

    let grid: Vec<Vec<char>> = input.into_iter().map(|s| s.chars().collect()).collect();
    let max_x = grid.iter().map(|g| g.len()).max().unwrap();

    let mut n = 0;
    let mut x = 0;
    while x < max_x {
      let mut chars: Vec<Vec<char>> = vec![];
      // while the next char is not an operator
      while grid[grid.len() - 1].get(x + 1) == Some(&' ') || x == max_x - 1 {
        let mut next: Vec<char> = vec![];
        for y in 0..grid.len() - 1 {
          if let Some(val) = grid[y].get(x)
            && val != &' '
          {
            next.push(grid[y][x]);
          }
        }
        chars.push(next);
        x += 1;
      }

      homework_problems[n].nums.extend(
        chars
          .into_iter()
          .map(|c| c.iter().collect::<String>().parse::<usize>().unwrap()),
      );
      n += 1;
      x += 1;
    }

    let mut sum = 0;
    for problem in homework_problems {
      let val = match problem.action {
        Operator::Mult => problem
          .nums
          .into_iter()
          .reduce(|acc, num| acc * num)
          .unwrap(),
        Operator::Add => problem
          .nums
          .into_iter()
          .reduce(|acc, num| acc + num)
          .unwrap(),
      };

      sum += val;
    }

    return sum.to_string();
  }
}

#[derive(Debug, Clone)]
enum Operator {
  Mult,
  Add,
}

#[derive(Debug, Clone)]
struct Homework {
  action: Operator,
  nums: Vec<usize>,
}

#[test]
fn part_1_example() {
  let input = &[
    "123 328  51 64 ",
    " 45 64  387 23 ",
    "  6 98  215 314",
    "*   +   *   +  ",
  ]
  .map(String::from);
  assert_eq!((Day06 {}).part1(input), "4277556");
}

#[test]
fn part_2_example() {
  let input = &[
    "123 328  51 64 ",
    " 45 64  387 23 ",
    "  6 98  215 314",
    "*   +   *   +  ",
  ]
  .map(String::from);
  assert_eq!((Day06 {}).part2(input), "3263827");
}
