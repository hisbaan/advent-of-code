use crate::Problem;

pub struct Day17 {}

impl Problem for Day17 {
  fn part1(&self, input: &[String]) -> String {
    let (a, b, c, program) = parse_input(input);
    let output = run_machine(a, b, c, program);
    return output
      .iter()
      .map(|&n| n.to_string())
      .collect::<Vec<String>>()
      .join(",");
  }

  fn part2(&self, input: &[String]) -> String {
    let (_, _, _, program) = parse_input(input);
    // since a is divided by 8 each iteration and we need an output of 16 digits, we
    // need a number between (8^15) and (8^16 - 1).
    // it's convenient to represent this in octal
    // let a = 0o1000000000000000; // 8^15
    //
    // in the last iteration, a must be in [0o0, 0o7]. This will output the last
    // character of the output will be determined by this
    //
    // then in the next iteration, we need to find a number such that the program will
    // result in the same last initial a value.
    //
    // we can see that 16//8 and 17//8 are the same number because of the floor caused
    // by integer division.
    //
    // so if the first iteration gave us x, we can say that the second iteration will be in [x * 8, (x + 1) * 8].
    //
    // we can do the same for the third iteration and so on...
    //
    // sometimes we hit a dead end and we have to backgrack
    let a = find_next(0, 1, &program);
    return format!("a: {}", a.unwrap());
  }
}

fn find_next(curr: usize, iter: usize, program: &Vec<usize>) -> Option<usize> {
  if iter > program.len() {
    return Some(curr);
  }
  for i in (curr * 8)..((curr + 1) * 8) {
    let out = run_simplified_machine(i);
    if out.eq(&program[(program.len() - iter)..]) {
      let next = find_next(i, iter + 1, program);
      if next.is_some() {
        return next;
      }
    }
  }
  return None;
}

fn run_simplified_machine(a_init: usize) -> Vec<usize> {
  let mut a = a_init;
  let mut b: usize;
  let mut c: usize;

  let mut output = Vec::new();

  loop {
    b = a % 8;
    b = b ^ 1;
    c = a / 2_usize.pow(b as u32);
    a = a >> 3;
    b = b ^ c;
    b = b ^ 6;
    output.push(b % 8);
    if a == 0 {
      break;
    }
  }

  return output;
}

fn parse_input(input: &[String]) -> (usize, usize, usize, Vec<usize>) {
  let a = input[0]
    .split_whitespace()
    .last()
    .unwrap()
    .parse::<usize>()
    .unwrap();
  let b = input[1]
    .split_whitespace()
    .last()
    .unwrap()
    .parse::<usize>()
    .unwrap();
  let c = input[2]
    .split_whitespace()
    .last()
    .unwrap()
    .parse::<usize>()
    .unwrap();
  let program = input[4]
    .split_whitespace()
    .last()
    .unwrap()
    .split(",")
    .map(|n| n.parse::<usize>().unwrap())
    .collect::<Vec<usize>>();

  return (a, b, c, program);
}

fn run_machine(a_init: usize, b_init: usize, c_init: usize, program: Vec<usize>) -> Vec<usize> {
  let mut a = a_init;
  let mut b = b_init;
  let mut c = c_init;

  let mut pointer = 0;
  let mut output: Vec<usize> = Vec::new();

  loop {
    let inst = program[pointer];
    let literal = program[pointer + 1];
    let combo = match literal {
      0 => 0,
      1 => 1,
      2 => 2,
      3 => 3,
      4 => a,
      5 => b,
      6 => c,
      7 => usize::MAX,
      _ => {
        println!("literal: {}", literal);
        panic!("invalid literal operand")
      }
    };

    if combo == usize::MAX && [0, 2, 5, 6, 7].contains(&inst) {
      println!("combo: {}", combo);
      panic!("invalid combo operand");
    }

    match inst {
      0 => adv(combo, &mut a),
      1 => bxl(literal, &mut b),
      2 => bst(combo, &mut b),
      3 => {}
      4 => bxc(&mut b, &mut c),
      5 => out(combo, &mut output),
      6 => bdv(combo, &mut a, &mut b),
      7 => cdv(combo, &mut a, &mut c),
      _ => panic!("invalid function"),
    }

    // if it was a jump instruction check return
    if inst != 3 {
      pointer += 2;
    } else {
      jnz(literal, &mut a, &mut pointer);
    }

    if pointer > program.len() - 1 {
      break;
    }
  }

  return output;
}

fn adv(input: usize, a: &mut usize) {
  *a = *a / (2_usize.pow(input as u32));
}

fn bxl(input: usize, b: &mut usize) {
  *b = input ^ *b;
}

fn bst(input: usize, b: &mut usize) {
  *b = input % 8;
}

fn jnz(input: usize, a: &mut usize, pointer: &mut usize) {
  if *a == 0 {
    *pointer += 2;
    return;
  }
  *pointer = input;
}

fn bxc(b: &mut usize, c: &mut usize) {
  *b = *b ^ *c;
}

fn out(input: usize, output: &mut Vec<usize>) {
  output.push(input % 8);
}

fn bdv(input: usize, a: &mut usize, b: &mut usize) {
  *b = *a / (2_usize.pow(input as u32));
}

fn cdv(input: usize, a: &mut usize, c: &mut usize) {
  *c = *a / (2_usize.pow(input as u32));
}
