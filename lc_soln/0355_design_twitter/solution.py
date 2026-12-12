FEED_SIZE = 10


class Twitter:
    def __init__(self):
        self.count = 0
        self.user_to_tweets = defaultdict(deque)
        self.user_to_follows = defaultdict(set)

    def postTweet(self, userId: int, tweetId: int) -> None:
        self.user_to_tweets[userId].appendleft((self.count, tweetId))
        if len(self.user_to_tweets[userId]) > FEED_SIZE:
            self.user_to_tweets[userId].pop()
        self.count += 1

    def getNewsFeed(self, userId: int) -> List[int]:
        self.user_to_follows[userId].add(userId)
        h = []
        for uid in self.user_to_follows[userId]:
            if self.user_to_tweets[uid]:
                count, tweet_id = self.user_to_tweets[uid][0]
                h.append((count, tweet_id, uid, 1))
        heapq.heapify_max(h)
        result = []
        while h and len(result) < FEED_SIZE:
            _, tweet_id, uid, idx = heapq.heappop_max(h)
            result.append(tweet_id)
            if idx < len(self.user_to_tweets[uid]):
                count, next_tweet_id = self.user_to_tweets[uid][idx]
                heapq.heappush_max(h, (count, next_tweet_id, uid, idx + 1))
        return result

    def follow(self, followerId: int, followeeId: int) -> None:
        self.user_to_follows[followerId].add(followeeId)

    def unfollow(self, followerId: int, followeeId: int) -> None:
        self.user_to_follows[followerId].discard(followeeId)


def main(): ...


if __name__ == "__main__":
    main()
