use std::{fs::File, io::Read};

fn main() -> std::io::Result<()> {
    let mut res = File::open("input")?;

    let mut buf = String::new();
    res.read_to_string(&mut buf)?;

    let mut input: Vec<i32> = buf.trim().chars().map(|i| match i {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 67,
    }).collect();

    // let pattern = "roygbv";
    // 0 1 2 3 4 5
    let mut curr = 0;
    let mut ans = 0;

    for i in input.into_iter() {
        ans += if i == curr { 5 } else { (((i - curr) % 6) + 6) % 6 };
        curr = i;
    }

    println!("{ans}");

    Ok(())
}
