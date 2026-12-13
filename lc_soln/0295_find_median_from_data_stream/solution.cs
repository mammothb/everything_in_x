public class MedianFinder
{
    readonly PriorityQueue<int, int> _lower = new();
    readonly PriorityQueue<int, int> _upper = new();

    public void AddNum(int num)
    {
        if (_lower.Count > 0 && num <= _lower.Peek())
        {
            _lower.Enqueue(num, -num);
        }
        else
        {
            _upper.Enqueue(num, num);
        }
        if (_lower.Count > _upper.Count + 1)
        {
            int val = _lower.Dequeue();
            _upper.Enqueue(val, val);
        }
        if (_upper.Count > _lower.Count + 1)
        {
            int val = _upper.Dequeue();
            _lower.Enqueue(val, -val);
        }
    }

    public double FindMedian()
    {
        if (_lower.Count > _upper.Count)
        {
            return _lower.Peek();
        }
        if (_upper.Count > _lower.Count)
        {
            return _upper.Peek();
        }
        return (_lower.Peek() + _upper.Peek()) / 2.0;
    }
}
