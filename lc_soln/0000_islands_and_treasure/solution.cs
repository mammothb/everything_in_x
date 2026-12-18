public class Solution
{
    const int Treasure = 0;
    readonly int[] Dirs = [0, 1, 0, -1, 0];

    public void islandsAndTreasure(int[][] grid)
    {
        int nr = grid.Length;
        int nc = grid[0].Length;
        Queue<(int, int, int)> q = [];
        for (int i = 0; i < nr; i++)
        {
            for (int j = 0; j < nc; j++)
            {
                if (grid[i][j] == Treasure)
                {
                    q.Enqueue((i, j, 1));
                }
            }
        }
        while (q.Count > 0)
        {
            (int i, int j, int dist) = q.Dequeue();
            for (int k = 0; k < 4; k++)
            {
                int nextI = i + Dirs[k];
                int nextJ = j + Dirs[k + 1];
                if (
                    0 <= nextI
                    && nextI < nr
                    && 0 <= nextJ
                    && nextJ < nc
                    && grid[nextI][nextJ] > dist
                )
                {
                    grid[nextI][nextJ] = dist;
                    q.Enqueue((nextI, nextJ, dist + 1));
                }
            }
        }
    }
}
