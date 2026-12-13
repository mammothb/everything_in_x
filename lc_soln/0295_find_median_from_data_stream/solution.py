class MedianFinder:
    def __init__(self):
        self.lower = []
        self.upper = []

    def addNum(self, num: int) -> None:
        if (len(self.lower) + len(self.upper)) % 2 == 0:
            if not self.lower or num <= self.lower[0]:
                heapq.heappush_max(self.lower, num)
            else:
                heapq.heappush_max(self.lower, heapq.heappushpop(self.upper, num))
        else:
            if num <= self.lower[0]:
                heapq.heappush(self.upper, heapq.heappushpop_max(self.lower, num))
            else:
                heapq.heappush(self.upper, num)

    def findMedian(self) -> float:
        if (len(self.lower) + len(self.upper)) % 2 == 1:
            return self.lower[0]

        return (self.lower[0] + self.upper[0]) / 2.0


def main(): ...


if __name__ == "__main__":
    main()
