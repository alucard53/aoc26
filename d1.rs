use std::collections::HashMap;
use std::{fs::File, io::Read};

fn main() -> std::io::Result<()> {
    let mut res = File::open("input")?;

    let mut buf = String::new();
    res.read_to_string(&mut buf)?;

    let mut map = HashMap::new();
    buf.lines()
        .map(|line| line.parse::<i32>().unwrap())
        .for_each(|i| {
            map.entry(i).and_modify(|i| *i += 1).or_insert(1);
        });

    let mut entries = map.into_iter().collect::<Vec<(i32, i32)>>();

    entries.sort_unstable_by_key(|&(_, count)| count);

    println!("{}", entries.iter().rev().take(3).fold(1, |acc, &(i, _)| acc * i));
    println!("{}", entries.iter().take(3).fold(1, |acc, &(i, _)| acc * i));

    Ok(())
}

