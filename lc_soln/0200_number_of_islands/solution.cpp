class Solution {
    std::array<int, 5> mDirs = {0, 1, 0, -1, 0};

   public:
    int numIslands(vector<vector<char>>& grid) {
        int nr = grid.size();
        int nc = grid[0].size();
        int result = 0;
        for (int i = 0; i < nr; i++) {
            for (int j = 0; j < nc; j++) {
                if (grid[i][j] == '1') {
                    dfs(grid, nr, nc, i, j);
                    result++;
                }
            }
        }
        return result;
    }

    void dfs(std::vector<std::vector<char>>& grid, int nr, int nc, int i, int j) {
        if (!(0 <= i && i < nr && 0 <= j && j < nc)) {
            return;
        }
        if (grid[i][j] != '1') {
            return;
        }
        grid[i][j] = '0';
        for (int k = 0; k < 4; k++) {
            int next_i = i + mDirs[k];
            int next_j = j + mDirs[k + 1];
            dfs(grid, nr, nc, next_i, next_j);
        }
    }
};

int main() {
    return 0;
}
