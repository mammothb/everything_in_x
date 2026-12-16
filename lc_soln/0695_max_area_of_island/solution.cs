public class Solution
{
    readonly int[] _dirs = [0, 1, 0, -1, 0];

    public int MaxAreaOfIsland(int[][] grid)
    {
        int nr = grid.Length;
        int nc = grid[0].Length;
        int result = 0;
        for (int i = 0; i < nr; i++)
        {
            for (int j = 0; j < nc; j++)
            {
                if (grid[i][j] == 1)
                {
                    result = Math.Max(result, Dfs(grid, i, j));
                }
            }
        }
        return result;
    }

    int Dfs(int[][] grid, int i, int j)
    {
        grid[i][j] = 0;
        int curr = 1;
        int nr = grid.Length;
        int nc = grid[0].Length;
        for (int k = 0; k < 4; k++)
        {
            int nextI = i + _dirs[k];
            int nextJ = j + _dirs[k + 1];
            if (0 <= nextI && nextI < nr && 0 <= nextJ && nextJ < nc && grid[nextI][nextJ] == 1)
            {
                curr += Dfs(grid, nextI, nextJ);
            }
        }
        return curr;
    }
}
