use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;


fn part1(list: &mut HashMap<String, i32>) -> i32 {
    let mut temp_max_value = 0;
    let mut temp_max_key   = String::new();
    for (key , value) in list.iter() {
        if *value > temp_max_value{
            temp_max_value = *value;
            temp_max_key   = key.clone();
        }
    }
    list.remove(&temp_max_key);
    temp_max_key.trim().parse().unwrap()
}

fn part2(list: &mut HashMap<String, i32>) -> i32 {
    let mut temp_least_value = 999;
    let mut temp_least_key   = String::new();
    for (key , value) in list.iter() {
        if *value < temp_least_value{
            temp_least_value = *value;
            temp_least_key   = key.clone();
        }
    }
    list.remove(&temp_least_key);
    temp_least_key.trim().parse().unwrap()
}
fn main() -> io::Result<()> {
    let file     = File::open("input.txt")?;
    let reader   = BufReader::new(file);
    let mut list = HashMap::new();
    let mut res1 = 1;
    let mut res2 = 1;

    for line in reader.lines(){
        let line = line?;

        if list.contains_key(&line) {
            *list.entry(line).or_insert(0) += 1;
        } else {
            list.insert(String::from(line) , 1);
        }
    }
    for _i in 1..=3 {
        res1 *= part1(&mut list);
        res2 *= part2(&mut list);
    }
    println!("{}" , res1);
    println!("{}" , res2);
    Ok(())
}
