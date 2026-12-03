use std::collections::HashMap;

pub enum Extremum {
    Min,
    Max,
}

fn solution(numbers: Vec<i32>, extremum: Extremum) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();

    for number in numbers {
        if let Some(quantity) = map.get(&number) {
            map.insert(number, quantity + 1);
        } else {
            map.insert(number, 1);
        };
    }

    let mut acc = vec![];

    for _ in 0..3 {
        let Some(k) = match extremum {
            Extremum::Min => map.clone().into_iter().min_by_key(|&(_, v)| v),
            Extremum::Max => map.clone().into_iter().max_by_key(|&(_, v)| v),
        }
        .map(|(k, _)| k) else {
            continue;
        };

        acc.push(k);
        map.remove(&k);
    }

    acc.iter().fold(1, |a, b| a * b)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = std::fs::read_to_string("input.txt")?;
    let numbers = file
        .trim()
        .lines()
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()?;

    println!("Part 1: {}", solution(numbers.clone(), Extremum::Max));
    println!("Part 2: {}", solution(numbers, Extremum::Min));

    Ok(())
}
