use std::cmp::min;
use std::io;

#[derive(PartialEq, Debug)]
enum Kind {
    Tree,
    Ground,
}

type Grid = Vec<Vec<Kind>>;

fn get_squares_of_trees(grid: &Grid, row: usize, col: usize) -> usize {
    let mut squares_of_trees = 0;

    for side_length in 1..min(grid.len() - row, grid[0].len() - col) {
        for rotation_offset in 0..side_length {
            let top_left = (row, col + rotation_offset);
            let top_right = (row + rotation_offset, col + side_length);
            let bottom_left = (row + side_length - rotation_offset, col);
            let bottom_right = (row + side_length, col + side_length - rotation_offset);

            if grid[top_left.0][top_left.1] == Kind::Tree
                && grid[top_right.0][top_right.1] == Kind::Tree
                && grid[bottom_left.0][bottom_left.1] == Kind::Tree
                && grid[bottom_right.0][bottom_right.1] == Kind::Tree
            {
                squares_of_trees += 1;
            }
        }
    }

    squares_of_trees
}

fn main() {
    let grid: Grid = io::stdin()
        .lines()
        .map(|line| {
            let line = line.unwrap();
            line.chars()
                .map(|c| match c {
                    '#' => Kind::Tree,
                    '.' => Kind::Ground,
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect();

    let mut squares_of_trees = 0;

    for (ridx, row) in grid.iter().enumerate() {
        for (cidx, _col) in row.iter().enumerate() {
            squares_of_trees += get_squares_of_trees(&grid, ridx, cidx);
        }
    }

    println!("squares of trees: {squares_of_trees}");
}
