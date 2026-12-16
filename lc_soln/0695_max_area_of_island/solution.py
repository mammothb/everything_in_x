class Solution:
    def maxAreaOfIsland(self, grid: List[List[int]]) -> int:
        nr = len(grid)
        nc = len(grid[0])
        result = 0
        for i in range(nr):
            for j in range(nc):
                if grid[i][j] == 1:
                    result = max(result, self.dfs(grid, i, j, 0))
        return result

    def dfs(self, grid, i, j, curr):
        curr += 1
        grid[i][j] = 0
        nr = len(grid)
        nc = len(grid[0])
        dirs = [0, 1, 0, -1, 0]
        for k in range(4):
            next_i = i + dirs[k]
            next_j = j + dirs[k + 1]
            if 0 <= next_i < nr and 0 <= next_j < nc and grid[next_i][next_j] == 1:
                curr = self.dfs(grid, next_i, next_j, curr)
        return curr


def main(): ...


if __name__ == "__main__":
    main()
