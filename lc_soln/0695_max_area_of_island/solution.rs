struct Solution;

const DIRS: [i32; 5] = [0, 1, 0, -1, 0];

impl Solution {
    pub fn max_area_of_island(mut grid: Vec<Vec<i32>>) -> i32 {
        let nr = grid.len();
        let nc = grid[0].len();
        let mut result = 0;
        for i in 0..nr {
            for j in 0..nc {
                if grid[i][j] == 1 {
                    result = result.max(Self::dfs(&mut grid, i, j));
                }
            }
        }
        result
    }

    fn dfs(grid: &mut Vec<Vec<i32>>, prev_i: usize, prev_j: usize) -> i32 {
        grid[prev_i][prev_j] = 0;
        let nr = grid.len() as i32;
        let nc = grid[0].len() as i32;
        let mut curr = 1;
        for k in 0..4 {
            let i = prev_i as i32 + DIRS[k];
            let j = prev_j as i32 + DIRS[k + 1];
            if 0 <= i && i < nr && 0 <= j && j < nc && grid[i as usize][j as usize] == 1 {
                curr += Self::dfs(grid, i as usize, j as usize);
            }
        }
        curr
    }
}

fn main() {}
