public class Solution
{
    public int FindKthLargest(int[] nums, int k)
    {
        var h = new PriorityQueue<int, int>(k);
        foreach (int num in nums)
        {
            if (h.Count == k)
            {
                if (num > h.Peek())
                {
                    h.DequeueEnqueue(num, num);
                }
            }
            else
            {
                h.Enqueue(num, num);
            }
        }
        return h.Peek();
    }
}
