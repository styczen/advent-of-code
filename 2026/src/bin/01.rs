use std::collections::HashMap;

fn main() {
    let data = std::fs::read_to_string("inputs/01").unwrap();
    let mut m: HashMap<usize, usize> = HashMap::new();
    data.lines()
        .map(|x| x.parse::<usize>().unwrap())
        .for_each(|x| *m.entry(x).or_insert(0) += 1);
    let mut max = 0;
    let mut curr_val = 0;
    for (n, c) in m.iter() {
        if *c > max {
            curr_val = *n;
            max = *c;
        }
    }
    println!("{}", 0);
}
