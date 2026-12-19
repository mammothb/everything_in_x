constexpr std::array<int, 5> kDirs = {0, 1, 0, -1, 0};
constexpr int kFresh = 1;
constexpr int kRotten = 2;

class Solution {
   public:
    int orangesRotting(vector<vector<int>>& grid) {
        int nr = grid.size();
        int nc = grid[0].size();
        std::queue<std::pair<int, int>> q;
        int count = 0;
        for (int i = 0; i < nr; i++) {
            for (int j = 0; j < nc; j++) {
                if (grid[i][j] == kFresh) {
                    count++;
                } else if (grid[i][j] == kRotten) {
                    q.emplace(i, j);
                }
            }
        }
        int result = 0;
        while (!q.empty() && count > 0) {
            result++;
            int n = q.size();
            while (n-- > 0) {
                auto [i, j] = q.front();
                q.pop();
                for (int k = 0; k < 4; k++) {
                    int next_i = i + kDirs[k];
                    int next_j = j + kDirs[k + 1];
                    if (0 <= next_i && next_i < nr && 0 <= next_j && next_j < nc &&
                        grid[next_i][next_j] == kFresh) {
                        grid[next_i][next_j] = kRotten;
                        q.emplace(next_i, next_j);
                        count--;
                    }
                }
            }
        }
        return count > 0 ? -1 : result;
    }
};

int main() {
    return 0;
}
