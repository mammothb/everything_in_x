struct Solution;

const DIRS: [i32; 5] = [0, 1, 0, -1, 0];
const TREASURE: i32 = 0;

impl Solution {
    pub fn islands_and_treasure(grid: &mut Vec<Vec<i32>>) {
        let nr = grid.len() as i32;
        let nc = grid[0].len() as i32;
        let mut visited: Vec<Vec<bool>> = vec![vec![false; nc as usize]; nr as usize];
        let mut q: VecDeque<(i32, i32, i32)> = VecDeque::new();
        for i in 0..nr {
            for j in 0..nc {
                if grid[i as usize][j as usize] == TREASURE {
                    q.push_back((i, j, 1));
                }
            }
        }

        while let Some((i, j, dist)) = q.pop_front() {
            visited[i as usize][j as usize] = true;
            for k in 0..4 {
                let next_i = i + DIRS[k];
                let next_j = j + DIRS[k + 1];
                if 0 <= next_i
                    && next_i < nr
                    && 0 <= next_j
                    && next_j < nc
                    && !visited[next_i as usize][next_j as usize]
                    && grid[next_i as usize][next_j as usize] > dist
                {
                    grid[next_i as usize][next_j as usize] = dist;
                    q.push_back((next_i, next_j, dist + 1));
                }
            }
        }
    }
}

fn main() {}
