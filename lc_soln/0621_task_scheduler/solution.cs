public class Solution
{
    public int LeastInterval(char[] tasks, int n)
    {
        int[] counts = new int[26];
        foreach (char task in tasks)
        {
            counts[task - 'A']++;
        }
        PriorityQueue<int, int> pq = new();
        for (int i = 0; i < 26; i++)
        {
            if (counts[i] > 0)
            {
                pq.Enqueue(counts[i], -counts[i]);
            }
        }
        Queue<(int, int)> q = [];
        int time = 0;
        while (pq.Count > 0 || q.Count > 0)
        {
            time++;
            if (pq.TryDequeue(out int count, out _))
            {
                if (count > 1)
                {
                    q.Enqueue((time + n, count - 1));
                }
            }
            else
            {
                time = q.Peek().Item1;
            }
            if (q.Count > 0 && q.Peek().Item1 == time)
            {
                (_, int nextCount) = q.Dequeue();
                pq.Enqueue(nextCount, -nextCount);
            }
        }
        return time;
    }
}
