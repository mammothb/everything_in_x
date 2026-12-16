constexpr std::array<int, 5> mkDirs = {0, 1, 0, -1, 0};

class Solution {
   public:
    int maxAreaOfIsland(vector<vector<int>>& grid) {
        int nr = grid.size();
        int nc = grid[0].size();
        int result = 0;
        for (int i = 0; i < nr; i++) {
            for (int j = 0; j < nc; j++) {
                if (grid[i][j] == 1) {
                    int size = 0;
                    dfs(grid, i, j, &size);
                    result = std::max(result, size);
                }
            }
        }
        return result;
    }

    void dfs(std::vector<std::vector<int>>& grid, int i, int j, int* pCurr) {
        (*pCurr)++;
        grid[i][j] = 0;
        int nr = grid.size();
        int nc = grid[0].size();
        for (int k = 0; k < 4; k++) {
            int next_i = i + mkDirs[k];
            int next_j = j + mkDirs[k + 1];
            if (0 <= next_i && next_i < nr && 0 <= next_j && next_j < nc &&
                grid[next_i][next_j] == 1) {
                dfs(grid, next_i, next_j, pCurr);
            }
        }
    }
};

int main() {
    return 0;
}
