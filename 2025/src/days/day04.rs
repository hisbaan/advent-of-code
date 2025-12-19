use crate::Problem;

pub struct Day04 {}

impl Problem for Day04 {
  fn part1(&self, input: &[String]) -> String {
    let array: Vec<Vec<char>> = input.into_iter().map(|i| i.chars().collect()).collect();

    let mut count = 0;

    let neighbors: &[(isize, isize)] = &[
      (1, 0),
      (1, 1),
      (1, -1),
      (-1, 0),
      (-1, 1),
      (-1, -1),
      (0, 1),
      (0, -1),
    ];

    for y in 0..array.len() {
      let row_len = array[y].len();
      for x in 0..row_len {
        if array[y][x] != '@' {
          continue;
        }

        let mut local_count = 0;
        for &(dy, dx) in neighbors {
          let ny = y as isize + dy;
          let nx = x as isize + dx;

          if ny >= 0
            && (ny as usize) < array.len()
            && nx >= 0
            && (nx as usize) < array[ny as usize].len()
            && array[ny as usize][nx as usize] == '@'
          {
            local_count += 1;
          }
        }

        if local_count < 4 {
          count += 1;
        }
      }
    }

    count.to_string()
  }

  fn part2(&self, input: &[String]) -> String {
    let mut array: Vec<Vec<char>> = input.into_iter().map(|i| i.chars().collect()).collect();

    let mut count = 0;

    let neighbors: &[(isize, isize)] = &[
      (1, 0),
      (1, 1),
      (1, -1),
      (-1, 0),
      (-1, 1),
      (-1, -1),
      (0, 1),
      (0, -1),
    ];

    let mut coords_for_removal: Vec<(usize, usize)> = vec![];

    let mut new_count = 1;
    while new_count != 0 {
      new_count = 0;
      for y in 0..array.len() {
        let row_len = array[y].len();
        for x in 0..row_len {
          if array[y][x] != '@' {
            continue;
          }

          let mut local_count = 0;
          for &(dy, dx) in neighbors {
            let ny = y as isize + dy;
            let nx = x as isize + dx;

            if ny >= 0
              && (ny as usize) < array.len()
              && nx >= 0
              && (nx as usize) < array[ny as usize].len()
              && array[ny as usize][nx as usize] == '@'
            {
              local_count += 1;
            }
          }

          if local_count < 4 {
            coords_for_removal.push((x, y));
            new_count += 1;
          }
        }
      }

      count += new_count;

      for coord in &coords_for_removal {
        array[coord.1][coord.0] = '.';
      }
      coords_for_removal.clear()
    }

    count.to_string()
  }
}

#[test]
fn part_1_example() {
  let input = &[
    "..@@.@@@@.",
    "@@@.@.@.@@",
    "@@@@@.@.@@",
    "@.@@@@..@.",
    "@@.@@@@.@@",
    ".@@@@@@@.@",
    ".@.@.@.@@@",
    "@.@@@.@@@@",
    ".@@@@@@@@.",
    "@.@.@@@.@.",
  ]
  .map(String::from);
  assert_eq!((Day04 {}).part1(input), "13");
}

#[test]
fn part_2_example() {
  let input = &[
    "..@@.@@@@.",
    "@@@.@.@.@@",
    "@@@@@.@.@@",
    "@.@@@@..@.",
    "@@.@@@@.@@",
    ".@@@@@@@.@",
    ".@.@.@.@@@",
    "@.@@@.@@@@",
    ".@@@@@@@@.",
    "@.@.@@@.@.",
  ]
  .map(String::from);
  assert_eq!((Day04 {}).part2(input), "43");
}
