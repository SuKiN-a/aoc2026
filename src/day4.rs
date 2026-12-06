#[derive(Debug)]
struct Input {
    sequence: Vec<Color>,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

use std::{cell::RefCell, rc::Rc};

use Color::*;
fn parse(input: &str) -> Vec<Input> {
    input
        .lines()
        .map(|l| Input {
            sequence: l
                .chars()
                .map(|c| match c {
                    'r' => Red,
                    'o' => Orange,
                    'y' => Yellow,
                    'g' => Green,
                    'b' => Blue,
                    'v' => Violet,
                    '?' => Unknown,
                    _ => unreachable!(),
                })
                .collect(),
        })
        .collect()
}

pub fn star1() -> usize {
    solve(parse(include_str!("../inputs/4")))
}

pub fn star2() -> usize {
    solve(parse(&include_str!("../inputs/4").replace("\n", "")))
}

fn solve(input: Vec<Input>) -> usize {
    fn checks_out(plan: &[Color], line: &[Color]) -> bool {
        let mut plan = plan.to_vec();
        let cycle: Rc<RefCell<Box<dyn Iterator<Item = _>>>> = Rc::new(RefCell::new(Box::new(
            plan.clone().into_iter().enumerate().cycle(),
        )));

        let clone = cycle.clone();
        for &f in line.iter() {
            let (idx, p) = clone.borrow_mut().next().unwrap();
            if p == Unknown && f != Unknown {
                plan[idx] = f;
                println!("updated plan: {plan:?} [{idx}] in response to {f:?}");
                *cycle.borrow_mut() =
                    Box::new(plan.clone().into_iter().enumerate().cycle().skip(idx + 1));
            } else if p != f && f != Unknown {
                println!("rejected plan {plan:?} for {line:?}");
                return false;
            } else {
                println!("input ({f:?}) compatible with plan[{}] ({p:?})", idx);
            }
        }
        println!("resolved plan {plan:?} for {line:?}");
        true
    }

    let mut sum = 0;

    for line in input {
        let mut plan = Vec::new();
        for color in &line.sequence {
            plan.push(*color);
            if checks_out(plan.as_slice(), &line.sequence) {
                break;
            }
        }
        println!("{line:?}: {} {plan:?}", plan.len());
        sum += plan.len();
    }

    sum
}
