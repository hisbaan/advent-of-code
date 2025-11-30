use regex::Regex;

use crate::Problem;

pub struct Day14 {}

impl Problem for Day14 {
  fn part1(&self, input: &[String]) -> String {
    let mut bots: Vec<Bot> = Vec::new();
    for line in input {
      let re = Regex::new(r"p=(\d+),(\d+) v=(-?\d+),(-?\d+)").unwrap();
      let (_, [px, py, vx, vy]) = re.captures(line).unwrap().extract();
      bots.push(Bot {
        pos: (px.parse::<isize>().unwrap(), py.parse::<isize>().unwrap()),
        vel: (vx.parse::<isize>().unwrap(), vy.parse::<isize>().unwrap()),
      });
    }

    const X: isize = 101;
    const Y: isize = 103;
    // const X: isize = 11;
    // const Y: isize = 7;
    const ROUNDS: isize = 100;
    for _ in 0..(ROUNDS) {
      let mut array: Vec<Vec<usize>> = vec![vec![0; X as usize]; Y as usize];
      for bot in bots.iter_mut() {
        let mut x = (bot.pos.0 + bot.vel.0) % X;
        let mut y = (bot.pos.1 + bot.vel.1) % Y;
        if x < 0 {
          x += X;
        }
        if y < 0 {
          y += Y;
        }
        bot.pos = (x, y);
        array[y as usize][x as usize] += 1;
      }
    }

    let mut first = 0;
    let mut second = 0;
    let mut third = 0;
    let mut fourth = 0;
    for bot in bots {
      if (0..(X / 2)).contains(&bot.pos.0) && (0..(Y / 2)).contains(&bot.pos.1) {
        first += 1;
      }
      if ((X / 2) + 1..X).contains(&bot.pos.0) && (0..(Y / 2)).contains(&bot.pos.1) {
        second += 1;
      }
      if (0..(X / 2)).contains(&bot.pos.0) && ((Y / 2) + 1..Y).contains(&bot.pos.1) {
        third += 1;
      }
      if ((X / 2) + 1..X).contains(&bot.pos.0) && ((Y / 2) + 1..Y).contains(&bot.pos.1) {
        fourth += 1;
      }
    }

    println!("{first}, {second}, {third}, {fourth}");

    return (first * second * third * fourth).to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut bots: Vec<Bot> = Vec::new();
    for line in input {
      let re = Regex::new(r"p=(\d+),(\d+) v=(-?\d+),(-?\d+)").unwrap();
      let (_, [px, py, vx, vy]) = re.captures(line).unwrap().extract();
      bots.push(Bot {
        pos: (px.parse::<isize>().unwrap(), py.parse::<isize>().unwrap()),
        vel: (vx.parse::<isize>().unwrap(), vy.parse::<isize>().unwrap()),
      });
    }

    const X: isize = 101;
    const Y: isize = 103;
    const ROUNDS: isize = 10000000000000;
    for i in 1..(ROUNDS + 1) {
      let mut array: Vec<Vec<usize>> = vec![vec![0; X as usize]; Y as usize];

      for bot in bots.iter_mut() {
        let mut x = (bot.pos.0 + bot.vel.0) % X;
        let mut y = (bot.pos.1 + bot.vel.1) % Y;
        if x < 0 {
          x += X;
        }
        if y < 0 {
          y += Y;
        }
        bot.pos = (x, y);
        array[y as usize][x as usize] += 1;
      }

      for y in 0..array.len() {
        for x in 0..array[y].len() {
          if block_check(&array, (x, y)) {
            return i.to_string();
          }
        }
      }
    }

    return "0".to_string();
  }
}

fn block_check(array: &Vec<Vec<usize>>, pos: (usize, usize)) -> bool {
  if pos.0 < array[0].len() - 5 && pos.1 < array.len() - 5 {
    for y in pos.1..pos.1 + 5 {
      for x in pos.0..pos.0 + 5 {
        if array[y][x] == 0 {
          return false;
        }
      }
    }
    return true;
  }
  return false;
}

struct Bot {
  pos: (isize, isize),
  vel: (isize, isize),
}
