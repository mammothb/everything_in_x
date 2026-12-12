public class Twitter
{
    const int FeedSize = 10;
    readonly Dictionary<int, HashSet<int>> _userToFollows = [];
    readonly Dictionary<int, List<(int, int)>> _userToTweets = [];
    int _count = 0;

    public void PostTweet(int userId, int tweetId)
    {
        if (!_userToTweets.TryGetValue(userId, out List<(int, int)> tweets))
        {
            tweets = [];
            _userToTweets[userId] = tweets;
        }
        tweets.Insert(0, (_count, tweetId));
        _count++;
        if (tweets.Count > FeedSize)
        {
            tweets.RemoveAt(_userToTweets[userId].Count - 1);
        }
    }

    public List<int> GetNewsFeed(int userId)
    {
        HashSet<int> users = [userId];
        if (_userToFollows.TryGetValue(userId, out HashSet<int> follows))
        {
            users.UnionWith(follows);
        }
        var h = new PriorityQueue<(int, int, int), int>();
        foreach (int uid in users)
        {
            if (_userToTweets.TryGetValue(uid, out List<(int, int)> tweets) && tweets.Count > 0)
            {
                (int count, int tid) = tweets[0];
                h.Enqueue((tid, uid, 1), -count);
            }
        }
        List<int> result = [];
        while (h.Count > 0 && result.Count < FeedSize)
        {
            (int tid, int uid, int idx) = h.Dequeue();
            result.Add(tid);
            if (_userToTweets.TryGetValue(uid, out List<(int, int)> tweets) && idx < tweets.Count)
            {
                (int count, int newTid) = tweets[idx];
                h.Enqueue((newTid, uid, idx + 1), -count);
            }
        }
        return result;
    }

    public void Follow(int followerId, int followeeId)
    {
        if (!_userToFollows.TryGetValue(followerId, out var followees))
        {
            followees = [];
            _userToFollows[followerId] = followees;
        }

        followees.Add(followeeId);
    }

    public void Unfollow(int followerId, int followeeId)
    {
        if (_userToFollows.TryGetValue(followerId, out var followees))
        {
            followees.Remove(followeeId);
        }
    }
}
