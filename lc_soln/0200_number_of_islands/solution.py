class Solution:
    def numIslands(self, grid: List[List[str]]) -> int:
        nr = len(grid)
        nc = len(grid[0])
        result = 0
        for i in range(nr):
            for j in range(nc):
                if grid[i][j] == "1":
                    self.dfs(grid, nr, nc, i, j)
                    result += 1
        return result

    def dfs(self, grid, nr, nc, i, j):
        if not (0 <= i < nr and 0 <= j < nc):
            return
        if grid[i][j] != "1":
            return
        grid[i][j] = "0"

        dirs = [0, -1, 0, 1, 0]
        for k in range(4):
            next_i = i + dirs[k]
            next_j = j + dirs[k + 1]
            self.dfs(grid, nr, nc, next_i, next_j)


def main(): ...


if __name__ == "__main__":
    main()
