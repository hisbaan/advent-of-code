use crate::Problem;

use itertools::Itertools;

pub struct Day15 {}

impl Problem for Day15 {
  fn part1(&self, input: &[String]) -> String {
    let mut array: Vec<Vec<char>> = Vec::new();
    let mut read_instr = false;
    let mut instrs: Vec<char> = Vec::new();
    for line in input {
      if line == "" {
        read_instr = true;
      }
      if read_instr {
        // instructions
        instrs.append(&mut line.chars().collect::<Vec<char>>());
      } else {
        // map
        array.push(line.chars().collect::<Vec<char>>());
      }
    }

    let mut rob_pos = (0, 0);
    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == '@' {
          rob_pos = (x, y);
        }
      }
    }

    for instr in instrs {
      let dir: (isize, isize) = match instr {
        '<' => (-1, 0),
        '>' => (1, 0),
        '^' => (0, -1),
        'v' => (0, 1),
        _ => panic!("invalid instr"),
      };
      let moved = try_move(rob_pos, dir, &mut array);
      if moved {
        rob_pos.0 = (rob_pos.0 as isize + dir.0) as usize;
        rob_pos.1 = (rob_pos.1 as isize + dir.1) as usize;
      }
    }

    return calc_score(&array).to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut pre_array: Vec<Vec<char>> = Vec::new();
    let mut read_instr = false;
    let mut instrs: Vec<char> = Vec::new();
    for line in input {
      if line == "" {
        read_instr = true;
      }
      if read_instr {
        // instructions
        instrs.append(&mut line.chars().collect::<Vec<char>>());
      } else {
        // map
        pre_array.push(line.chars().collect::<Vec<char>>());
      }
    }

    let mut array: Vec<Vec<char>> = pre_array
      .iter()
      .map(|line| {
        line
          .iter()
          .map(|char| match char {
            '#' => ['#', '#'],
            '.' => ['.', '.'],
            'O' => ['[', ']'],
            '@' => ['@', '.'],
            _ => panic!("bad tile"),
          })
          .flatten()
          .collect()
      })
      .collect();

    let mut rob_pos = (0, 0);
    for y in 0..array.len() {
      for x in 0..array[y].len() {
        if array[y][x] == '@' {
          rob_pos = (x, y);
        }
      }
    }

    for instr in instrs {
      let dir: (isize, isize) = match instr {
        '<' => (-1, 0),
        '>' => (1, 0),
        '^' => (0, -1),
        'v' => (0, 1),
        _ => panic!("invalid instr"),
      };
      let moved = try_move2(rob_pos, dir, &mut array, false);
      if moved.0 {
        rob_pos.0 = (rob_pos.0 as isize + dir.0) as usize;
        rob_pos.1 = (rob_pos.1 as isize + dir.1) as usize;

        for &motion in moved.1.iter().unique_by(|p| *p).rev() {
          array[motion.1 .1][motion.1 .0] = array[motion.0 .1][motion.0 .0];
          array[motion.0 .1][motion.0 .0] = '.';
        }
      }
    }
    print_board(&array);

    return calc_score(&array).to_string();
  }
}

fn try_move(pos: (usize, usize), dir: (isize, isize), array: &mut Vec<Vec<char>>) -> bool {
  if array[pos.1][pos.0] == '#' {
    return false;
  }
  if array[pos.1][pos.0] == '.' {
    return true;
  }

  let nx = (pos.0 as isize + dir.0) as usize;
  let ny = (pos.1 as isize + dir.1) as usize;

  let moved = try_move((nx, ny), dir, array);
  if !moved {
    return false;
  }

  array[ny][nx] = array[pos.1][pos.0];
  array[pos.1][pos.0] = '.';
  return true;
}

fn try_move2(
  pos: (usize, usize),
  dir: (isize, isize),
  array: &mut Vec<Vec<char>>,
  moving_other: bool,
) -> (bool, Vec<((usize, usize), (usize, usize))>) {
  if array[pos.1][pos.0] == '#' {
    return (false, [].to_vec());
  }
  if array[pos.1][pos.0] == '.' {
    return (true, [].to_vec());
  }

  let nx = (pos.0 as isize + dir.0) as usize;
  let ny = (pos.1 as isize + dir.1) as usize;

  let mut moved: bool = false;
  let mut moves: Vec<((usize, usize), (usize, usize))> = Vec::from([(pos, (nx, ny))]);

  if dir.0 == 0 && !moving_other {
    if array[pos.1][pos.0] == '[' {
      // vertical direction and left side of box
      let mut pair = try_move2((pos.0 + 1, pos.1), dir, array, true);
      let mut next = try_move2((nx, ny), dir, array, false);
      moves.append(&mut pair.1);
      moves.append(&mut next.1);
      if pair.0 && next.0 {
        moved = true;
      }
    } else if array[pos.1][pos.0] == ']' {
      // vertical direction and right side of box
      let mut pair = try_move2((pos.0 - 1, pos.1), dir, array, true);
      let mut next = try_move2((nx, ny), dir, array, false);
      moves.append(&mut pair.1);
      moves.append(&mut next.1);
      if pair.0 && next.0 {
        moved = true;
      }
    } else {
      let mut next = try_move2((nx, ny), dir, array, false);
      moves.append(&mut next.1);
      moved = next.0;
    }
  } else {
    let mut next = try_move2((nx, ny), dir, array, false);
    moves.append(&mut next.1);
    moved = next.0;
  }

  if !moved {
    return (false, [].to_vec());
  }

  return (true, moves);
}

fn calc_score(array: &Vec<Vec<char>>) -> usize {
  let mut total = 0;
  for y in 0..array.len() {
    for x in 0..array[y].len() {
      if array[y][x] == 'O' || array[y][x] == '[' {
        total += 100 * y + x;
      }
    }
  }
  return total;
}

fn print_board(array: &Vec<Vec<char>>) {
  for line in array {
    for &char in line {
      print!("{char}");
    }
    println!()
  }
}
