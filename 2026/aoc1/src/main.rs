use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let filepath = "src/input.txt";
    let file = fs::read_to_string(filepath)?;

    let lines = file.lines();

    let mut ids: Vec<(i32, i32)> = Vec::new(); // id -> count

    for l in lines {
        let id = l.parse::<i32>().unwrap();
        match ids.iter_mut().find(|x| x.0 == id) {
            Some(entry) => entry.1 += 1,
            None => ids.push((id, 1)),
        }
    }

    ids.sort_by_key(|x| x.1);

    // let end = ids.len();

    let ans = ids[0].0 * ids[1].0 * ids[2].0;

    // for i in ids {}

    println!("{:?}", ans);

    Ok(())
}
