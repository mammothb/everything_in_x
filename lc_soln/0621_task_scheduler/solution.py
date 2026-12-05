class Solution:
    def leastInterval(self, tasks: List[str], n: int) -> int:
        counter = Counter(tasks)
        h = [count for count in counter.values()]
        heapq.heapify_max(h)

        q = deque()

        time = 0
        while h or q:
            time += 1
            if h:
                count = heapq.heappop_max(h) - 1
                if count > 0:
                    q.append((time + n, count))
            else:
                time = q[0][0]
            if q and q[0][0] == time:
                _, count = q.popleft()
                heapq.heappush_max(h, count)
        return time


def main(): ...


if __name__ == "__main__":
    main()
