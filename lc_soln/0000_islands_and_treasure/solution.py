from collections import deque
from typing import List

DIRS = [0, 1, 0, -1, 0]
TREASURE = 0
WATER = -1


class Solution:
    def islandsAndTreasure(self, grid: List[List[int]]) -> None:
        nr = len(grid)
        nc = len(grid[0])
        q = deque()
        for i in range(nr):
            for j in range(nc):
                if grid[i][j] == TREASURE:
                    q.append((i, j, 1))

        visited = [[False] * nc for _ in range(nr)]
        while q:
            i, j, dist = q.popleft()
            visited[i][j] = True
            for k in range(4):
                next_i = i + DIRS[k]
                next_j = j + DIRS[k + 1]
                if (
                    0 <= next_i < nr
                    and 0 <= next_j < nc
                    and not visited[next_i][next_j]
                    and grid[next_i][next_j] > dist
                ):
                    grid[next_i][next_j] = dist
                    q.append((next_i, next_j, dist + 1))


def main():
    grid = [
        [2147483647, -1, 0, 2147483647],
        [2147483647, 2147483647, 2147483647, -1],
        [2147483647, -1, 2147483647, -1],
        [0, -1, 2147483647, 2147483647],
    ]
    Solution().islandsAndTreasure(grid)
    print(grid)


if __name__ == "__main__":
    main()
