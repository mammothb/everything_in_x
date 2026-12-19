DIRS = [0, 1, 0, -1, 0]
FRESH = 1
ROTTEN = 2


class Solution:
    def orangesRotting(self, grid: List[List[int]]) -> int:
        nr = len(grid)
        nc = len(grid[0])
        q = deque()
        count = 0
        for i in range(nr):
            for j in range(nc):
                if grid[i][j] == FRESH:
                    count += 1
                elif grid[i][j] == ROTTEN:
                    q.append((i, j))

        result = 0
        while q and count > 0:
            result += 1
            n = len(q)
            for _ in range(n):
                i, j = q.popleft()
                for k in range(4):
                    next_i = i + DIRS[k]
                    next_j = j + DIRS[k + 1]
                    if (
                        0 <= next_i < nr
                        and 0 <= next_j < nc
                        and grid[next_i][next_j] == FRESH
                    ):
                        grid[next_i][next_j] = ROTTEN
                        q.append((next_i, next_j))
                        count -= 1

        return -1 if count > 0 else result


def main(): ...


if __name__ == "__main__":
    main()
