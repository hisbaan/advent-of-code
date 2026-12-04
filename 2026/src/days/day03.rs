use crate::Problem;

pub struct Day03 {}

impl Problem for Day03 {
  fn part1(&self, input: &[String]) -> String {
    let matrix = input
      .iter()
      .map(|s| s.chars().collect::<Vec<char>>())
      .collect::<Vec<Vec<char>>>();
    let mut count = 0;

    for y in 0..matrix.len() {
      for x in 0..matrix[0].len() {
        match matrix[y][x] {
          '#' => {
            for i in x + 1..matrix[0].len() {
              if matrix[y][i] == '#' && check_square((y, x), i - x, &matrix) {
                count += 1;
              }
            }
          }
          _ => {}
        }
      }
    }

    return count.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let matrix = input
      .iter()
      .map(|s| s.chars().collect::<Vec<char>>())
      .collect::<Vec<Vec<char>>>();
    let mut count = 0;

    for y in 0..matrix.len() {
      for x in 0..matrix[0].len() {
        match matrix[y][x] {
          '#' => {
            for j in y..matrix.len() {
              for i in x + 1..matrix[0].len() {
                if matrix[j][i] == '#'
                  && check_rotated_square(
                    (y as isize, x as isize),
                    (j as isize, i as isize),
                    &matrix,
                  )
                {
                  count += 1;
                }
              }
            }
          }
          _ => {}
        }
      }
    }

    return count.to_string();
  }
}

fn check_square(start: (usize, usize), size: usize, matrix: &Vec<Vec<char>>) -> bool {
  if start.0 + size >= matrix.len() {
    return false;
  };
  if start.1 + size >= matrix[0].len() {
    return false;
  };

  let bottom_left = matrix[start.0 + size][start.1];
  let bottom_right = matrix[start.0 + size][start.1 + size];

  return bottom_left == '#' && bottom_right == '#';
}

fn check_rotated_square(
  top_left: (isize, isize),
  top_right: (isize, isize),
  matrix: &Vec<Vec<char>>,
) -> bool {
  let Ok(bottom_left_x) = usize::try_from(top_left.1 + top_left.0 - top_right.0) else {
    return false;
  };
  let Ok(bottom_left_y) = usize::try_from(top_left.0 + top_right.1 - top_left.1) else {
    return false;
  };
  let Ok(bottom_right_x) = usize::try_from(top_right.1 + top_left.0 - top_right.0) else {
    return false;
  };
  let Ok(bottom_right_y) = usize::try_from(top_right.0 + top_right.1 - top_left.1) else {
    return false;
  };

  if bottom_left_x >= matrix[0].len() || bottom_right_x >= matrix[0].len() {
    return false;
  }
  if bottom_left_y >= matrix.len() || bottom_right_y >= matrix.len() {
    return false;
  }

  let bottom_left = matrix[bottom_left_y][bottom_left_x];
  let bottom_right = matrix[bottom_right_y][bottom_right_x];

  return bottom_left == '#' && bottom_right == '#';
}

#[test]
fn part_1_2_squares() {
  let input = &["#..#", ".##.", ".##.", "#..#"].map(String::from);
  assert_eq!((Day03 {}).part1(input), "2");
}

#[test]
fn part_1_2_squares_2() {
  let input = &[".##..", ".##.#", ".....", "#.##.", "..##."].map(String::from);
  assert_eq!((Day03 {}).part1(input), "2");
}

#[test]
fn part_1_5_squares() {
  let input = &["#.#.#", ".....", "#.#.#", ".....", "#.#.#"].map(String::from);
  assert_eq!((Day03 {}).part1(input), "5");
}

#[test]
fn part_1_30_squares() {
  let input = &["#####", "#####", "#####", "#####", "#####"].map(String::from);
  assert_eq!((Day03 {}).part1(input), "30");
}

#[test]
fn part_2_1_square_rotated() {
  let input = &[".#...", "....#", ".....", "#....", "...#."].map(String::from);
  assert_eq!((Day03 {}).part2(input), "1");
}
