struct Solution;

const DIRS: [i32; 5] = [0, 1, 0, -1, 0];
const FRESH: i32 = 1;
const ROTTEN: i32 = 2;

impl Solution {
    pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
        let nr = grid.len();
        let nc = grid[0].len();
        let mut q: VecDeque<(i32, i32)> = VecDeque::new();
        let mut count = 0;
        for i in 0..nr {
            for j in 0..nc {
                if grid[i][j] == FRESH {
                    count += 1;
                } else if grid[i][j] == ROTTEN {
                    q.push_back((i as i32, j as i32));
                }
            }
        }

        let mut result = 0;
        while !q.is_empty() && count > 0 {
            result += 1;
            let n = q.len();
            for _ in 0..n {
                if let Some((i, j)) = q.pop_front() {
                    for k in 0..4 {
                        let next_i = i + DIRS[k];
                        let next_j = j + DIRS[k + 1];
                        if 0 <= next_i
                            && next_i < nr as i32
                            && 0 <= next_j
                            && next_j < nc as i32
                            && grid[next_i as usize][next_j as usize] == FRESH
                        {
                            grid[next_i as usize][next_j as usize] = ROTTEN;
                            q.push_back((next_i, next_j));
                            count -= 1;
                        }
                    }
                }
            }
        }

        if count > 0 {
            -1
        } else {
            result
        }
    }
}

fn main() {}
