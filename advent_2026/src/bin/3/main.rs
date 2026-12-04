use std::time::Instant;
use utils::{Grid, Vector2i};

fn main() {
    let input = include_str!("input.txt");
    let start = Instant::now();

    let input = parse_input(input);
    let result = pt1(input.clone());

    println!("Result part 1 {result} found in {:?}", start.elapsed());

    let start = Instant::now();
    let result = pt2(input);
    println!("Result part 2 {result} found in {:?}", start.elapsed());
}

fn pt1(grid: Grid<bool>) -> u64 {
    let mut squares = 0;
    for (x, y, top_left) in grid.iter() {
        if !top_left {
            continue;
        }

        for (top_right_x, _, top_right) in grid.iter_row(y).skip(x + 1) {
            if !*top_right {
                continue;
            }

            for (_, bottom_left_y, bottom_left) in grid.iter_col(x).skip(y + 1) {
                if !*bottom_left {
                    continue;
                }

                if *grid
                    .get((top_right_x as i64, bottom_left_y as i64))
                    .unwrap()
                {
                    let width = top_right_x - x + 1;
                    let height = bottom_left_y - y + 1;
                    if width == height {
                        // println!("Found a size {width} square at {x},{y}.");
                        squares += 1;
                    } else {
                        // println!("Found a {width}x{height} rectangle at {x},{y}.");
                    }
                }
            }
        }
    }

    squares
}

fn pt2(grid: Grid<bool>) -> u64 {
    let mut squares = 0;
    for (i, (x, y, top_left)) in grid.iter().enumerate() {
        if !top_left {
            continue;
        }

        for (top_right_x, top_right_y, top_right) in grid.iter().skip(i + 1) {
            if !*top_right {
                continue;
            }

            let tl = Vector2i::new(x as i64, y as i64);
            let tr = Vector2i::new(top_right_x as i64, top_right_y as i64);
            let top_edge = tr - tl;
            let left_edge = Vector2i::new(-top_edge.y, top_edge.x);
            let bl = tl + left_edge;

            if let Some(bottom_left_i) = grid.get_index((bl.x, bl.y)) {
                if bottom_left_i < i {
                    continue;
                }
                if grid.get((bl.x, bl.y)) != Some(&true) {
                    continue;
                }

                let br = bl + top_edge;
                if let Some(bottom_right_i) = grid.get_index((br.x, br.y)) {
                    if bottom_right_i < i {
                        continue;
                    }
                    if grid.get((br.x, br.y)) != Some(&true) {
                        continue;
                    }
                    squares += 1;
                }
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
    let width = items.get(0).unwrap().iter().len();

    Grid::new(items.into_iter().flatten().collect(), width)
}
