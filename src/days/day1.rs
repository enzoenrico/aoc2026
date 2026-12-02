use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let a: Vec<&str> = input.lines().collect();
    let mut found: HashMap<&str, i32> = HashMap::new();

    for i in &a {
        let f = found.entry(i).or_insert(1);
        *f += 1;
    }

    //println!("{:#?}", found);
    let mut s: Vec<_> = found.iter().collect();
    s.sort_by(|a, b| b.1.cmp(&a.1));
    s.truncate(3);
    //println!("{:#?}", s);
    let r: i32 = s
        .iter()
        .map(|a| {
            println!("{:?}", a.0);
            return a.0.parse().unwrap_or(0);
        })
        .product();
    //println!("{:#?}", r);
    return r.to_string();
}

pub fn part2(input: &str) -> String {
    let a: Vec<&str> = input.lines().collect();
    let mut found: HashMap<&str, i32> = HashMap::new();

    for i in &a {
        let f = found.entry(i).or_insert(1);
        *f += 1;
    }

    //println!("{:#?}", found);
    let mut s: Vec<_> = found.iter().collect();
    s.sort_by_key(|&(_, val)| val);
    s.truncate(3);
    //println!("{:#?}", s);
    let r: i32 = s
        .iter()
        .map(|a| {
            println!("{:?}", a.0);
            return a.0.parse().unwrap_or(0);
        })
        .product();
    //println!("{:#?}", r);
    return r.to_string();
}
