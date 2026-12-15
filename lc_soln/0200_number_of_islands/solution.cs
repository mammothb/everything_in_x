public class Solution
{
    private readonly int[] _dirs = [0, 1, 0, -1, 0];

    public int NumIslands(char[][] grid)
    {
        int nr = grid.Length;
        int nc = grid[0].Length;
        int result = 0;
        for (int i = 0; i < nr; i++)
        {
            for (int j = 0; j < nc; j++)
            {
                if (grid[i][j] == '1')
                {
                    Dfs(grid, i, j);
                    result++;
                }
            }
        }
        return result;
    }

    void Dfs(char[][] grid, int i, int j)
    {
        int nr = grid.Length;
        int nc = grid[0].Length;
        grid[i][j] = '0';
        for (int k = 0; k < 4; k++)
        {
            int nextI = i + _dirs[k];
            int nextJ = j + _dirs[k + 1];
            if (0 <= nextI && nextI < nr && 0 <= nextJ && nextJ < nc && grid[nextI][nextJ] == '1')
            {
                Dfs(grid, nextI, nextJ);
            }
        }
    }
}
