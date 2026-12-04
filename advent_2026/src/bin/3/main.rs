use std::time::Instant;
use utils::{Grid, Vector2i};

fn main() {
    let input = include_str!("input.txt");
    let start = Instant::now();

    let input = parse_input(input);
    let result = pt1(&input);
    println!("Result part 1 {result} found in {:?}", start.elapsed());

    let start = Instant::now();
    let result = pt2(&input);
    println!("Result part 2 {result} found in {:?}", start.elapsed());
}

fn pt1(grid: &Grid<bool>) -> u64 {
    let mut squares = 0;
    for (tl, _) in grid.iter().filter(|&(_, &v)| v) {
        for (tr, _) in grid
            .iter_row(tl.y)
            .skip((tl.x + 1) as usize)
            .filter(|&(_, &v)| v)
        {
            for (bl, _) in grid
                .iter_col(tl.x)
                .skip((tl.y + 1) as usize)
                .filter(|&(_, &v)| v)
            {
                let br = Vector2i::new(tr.x, bl.y);
                let size = br - tl;
                if grid.get(br) == Some(&true) && size.x == size.y {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn pt2(grid: &Grid<bool>) -> u64 {
    let mut squares = 0;
    for (i, (tl, _)) in grid.iter().enumerate().filter(|&(_, (_, &v))| v) {
        let is_valid_corner =
            |v: Vector2i| grid.get_index(v).is_some_and(|w| w > i) && grid.get(v) == Some(&true);
        for (tr, _) in grid.iter().skip(i + 1).filter(|&(_, &v)| v) {
            let top_edge = tr - tl;
            let left_edge = Vector2i::new(-top_edge.y, top_edge.x);
            let bl = tl + left_edge;
            if is_valid_corner(bl) && is_valid_corner(bl + top_edge) {
                squares += 1;
            }
        }
    }
    squares
}

fn parse_input(input: &str) -> Grid<bool> {
    let items: Vec<Vec<bool>> = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|char| match char {
                    '#' => true,
                    '.' => false,
                    _ => panic!("Bad input"),
                })
                .collect()
        })
        .collect();
    let width = items[0].len();

    Grid::new(items.into_iter().flatten().collect(), width)
}
