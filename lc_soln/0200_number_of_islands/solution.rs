struct Solution;

impl Solution {
    pub fn num_islands(mut grid: Vec<Vec<char>>) -> i32 {
        let nr = grid.len() as i64;
        let nc = grid[0].len() as i64;
        let mut result = 0;
        for i in 0..nr {
            for j in 0..nc {
                if grid[i as usize][j as usize] == '1' {
                    Self::dfs(&mut grid, nr, nc, i, j);
                    result += 1;
                }
            }
        }
        return result;
    }

    fn dfs(grid: &mut Vec<Vec<char>>, nr: i64, nc: i64, i: i64, j: i64) {
        if !(0 <= i && i < nr && 0 <= j && j < nc) {
            return;
        }
        if grid[i as usize][j as usize] != '1' {
            return;
        }
        grid[i as usize][j as usize] = '0';
        let dirs = vec![0, 1, 0, -1, 0];
        for k in 0..4 {
            let next_i = i + dirs[k];
            let next_j = j + dirs[k + 1];
            Self::dfs(grid, nr, nc, next_i, next_j);
        }
    }
}

fn main() {}
