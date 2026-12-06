use std::collections::{HashMap, HashSet};
mod day4;

fn main() {
    println!("{}", { day4::star2() });
}

fn day_3_parse(input: &str) -> (HashSet<(usize, usize)>, Vec<(usize, usize)>) {
    let input = input
        .lines()
        .enumerate()
        .flat_map(|(idx, f)| f.chars().enumerate().map(move |x| (idx, x.0, x.1)));
    let mut set = HashSet::new();
    let mut vec = Vec::new();

    for (i, j, c) in input {
        match c {
            '#' => {
                set.insert((i, j));
                vec.push((i, j));
            }
            '.' => {}
            _ => unreachable!(),
        }
    }
    (set, vec)
}

fn day_3_star_1(input: &str) -> usize {
    let (set, vec) = day_3_parse(input);

    vec.iter()
        .flat_map(|&(i, j)| {
            vec.iter()
                .filter_map(move |(x, y)| (*x == i && *y > j).then_some((i, j, x, y)))
        })
        .filter(|&(i, j, x, y)| {
            let length = y - j;
            set.contains(&(i + length, j)) && set.contains(&(x + length, *y))
        })
        .count()
}

fn day_2_star_1(input: &str) -> usize {
    let mut current = 0;
    let mut distance = 0;
    fn char_value(c: char) -> usize {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        }
    }
    for cval in input.chars().map(char_value) {
        distance += dbg!({ if current >= cval { cval + 6 } else { cval } } - current);
        current = cval;
    }

    distance
}

fn day_2_star_2(input: &str) -> usize {
    let mut current = 0;
    let mut distance = 0;
    fn char_value(c: char) -> usize {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        }
    }

    for cval in {
        let mut input = input.chars().map(char_value).collect::<Vec<_>>();
        input.sort_by_key(|&x| std::cmp::Reverse(x));
        input.sort_by(|&x, _| {
            if x == 0 {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        });
        dbg!(
            input
                .iter()
                .map(|&x| "roygbv".chars().nth(x).unwrap())
                .collect::<Vec<_>>()
        );
        input
    } {
        distance += dbg!({ if current >= cval { cval + 6 } else { cval } } - current);
        current = cval;
    }

    distance
}

fn day_1_star_1(input: &str) -> (i32, i32, i32) {
    let mut occurences = std::collections::HashMap::<_, i32>::new();
    let inputs = input.split("\n").map(|x| x.parse().unwrap());
    inputs.for_each(|x| *occurences.entry(x).or_default() += 1);
    let mut occurences = occurences.into_iter().collect::<Vec<_>>();
    occurences.sort_by_key(|&(_, v)| std::cmp::Reverse(v));
    (occurences[0].0, occurences[1].0, occurences[2].0)
}
fn day_1_star_2(input: &str) -> (i32, i32, i32) {
    let mut occurences = std::collections::HashMap::<_, i32>::new();
    let inputs = input.split("\n").map(|x| x.parse().unwrap());
    inputs.for_each(|x| *occurences.entry(x).or_default() += 1);
    let mut occurences = occurences.into_iter().collect::<Vec<_>>();
    occurences.sort_by_key(|&(_, v)| v);
    (occurences[0].0, occurences[1].0, occurences[2].0)
}
