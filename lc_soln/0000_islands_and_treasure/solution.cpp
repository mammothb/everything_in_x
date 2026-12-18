constexpr std::array<int, 5> kDirs = {0, 1, 0, -1, 0};
constexpr int kTreasure = 0;

class Solution {
   public:
    void islandsAndTreasure(vector<vector<int>>& grid) {
        int nr = grid.size();
        int nc = grid[0].size();
        std::vector<std::vector<bool>> visited(nr, std::vector<bool>(nc, false));
        std::queue<std::tuple<int, int, int>> q;
        for (int i = 0; i < nr; i++) {
            for (int j = 0; j < nc; j++) {
                if (grid[i][j] == kTreasure) {
                    q.emplace(i, j, 1);
                }
            }
        }
        while (!q.empty()) {
            auto [i, j, dist] = q.front();
            q.pop();
            visited[i][j] = true;

            for (int k = 0; k < 4; k++) {
                int next_i = i + kDirs[k];
                int next_j = j + kDirs[k + 1];
                if (0 <= next_i && next_i < nr && 0 <= next_j && next_j < nc &&
                    !visited[next_i][next_j] && grid[next_i][next_j] > dist) {
                    grid[next_i][next_j] = dist;
                    q.emplace(next_i, next_j, dist + 1);
                }
            }
        }
    }
};

int main() {
    return 0;
}
