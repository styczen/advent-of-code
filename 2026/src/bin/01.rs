use std::collections::HashMap;

fn main() {
    let data = std::fs::read_to_string("inputs/01").unwrap();
    let mut m: HashMap<usize, usize> = HashMap::new();
    data.lines()
        .map(|x| x.parse::<usize>().unwrap())
        .for_each(|x| *m.entry(x).or_insert(0) += 1);
    let mut mv: Vec<(&usize, &usize)> = m.iter().collect();
    mv.sort_by_key(|&(_, b)| std::cmp::Reverse(b));
    let part_1: usize = mv.iter().take(3).map(|&(a, _)| a).product();
    println!("{}", part_1);
}
