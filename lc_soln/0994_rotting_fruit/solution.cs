public class Solution
{
    readonly int[] Dirs = [0, 1, 0, -1, 0];
    const int Fresh = 1;
    const int Rotten = 2;

    public int OrangesRotting(int[][] grid)
    {
        int nr = grid.Length;
        int nc = grid[0].Length;
        Queue<(int, int)> q = [];
        int count = 0;
        for (int i = 0; i < nr; i++)
        {
            for (int j = 0; j < nc; j++)
            {
                if (grid[i][j] == Fresh)
                {
                    count++;
                }
                else if (grid[i][j] == Rotten)
                {
                    q.Enqueue((i, j));
                }
            }
        }
        int result = 0;
        while (q.Count > 0 && count > 0)
        {
            result++;
            int n = q.Count;
            while (n-- > 0)
            {
                (int i, int j) = q.Dequeue();
                for (int k = 0; k < 4; k++)
                {
                    int nextI = i + Dirs[k];
                    int nextJ = j + Dirs[k + 1];
                    if (
                        0 <= nextI
                        && nextI < nr
                        && 0 <= nextJ
                        && nextJ < nc
                        && grid[nextI][nextJ] == Fresh
                    )
                    {
                        grid[nextI][nextJ] = Rotten;
                        q.Enqueue((nextI, nextJ));
                        count--;
                    }
                }
            }
        }
        return count > 0 ? -1 : result;
    }
}
