use std::{fs::File, io::Read};

fn find_next_pos(count: &[i32; 6], mut i: i32) -> i32 {
    let mut search_iter = 0;
    while count[i as usize] == 0 && search_iter < count.len() {
        i = (((i - 1) % 6) + 6) % 6;
        search_iter += 1;
    }
    i
}

fn main() -> std::io::Result<()> {
    let mut res = File::open("input")?;

    let mut buf = String::new();
    res.read_to_string(&mut buf)?;

    let input: Vec<i32> = buf
        .trim()
        .chars()
        .map(|i| match i {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 67,
        })
        .collect();

    let mut count = [0; 6];
    for &i in input.iter() {
        count[i as usize] += 1;
    }
    // let pattern = "roygbv";
    // 0 1 2 3 4 5
    let mut curr = 0;
    let mut ans = 0;

    loop {
        let next = find_next_pos(&count, curr);
        let next_count = &mut (count[next as usize]);
        if *next_count == 0 {
            break;
        }

        let same_hop = 6 * (*next_count - 1);
        let next_hop = if next == curr {
            6
        } else {
            (((next - curr) % 6) + 6) % 6
        };

        println!("{curr} {next} {} {}", same_hop, next_hop);

        ans += same_hop + next_hop;
        *next_count = 0;
        curr = next as i32;
    }

    println!("{ans}");

    Ok(())
}
