constexpr int kFeedSize = 10;

class Twitter {
    std::unordered_map<int, std::unordered_set<int>> mUserToFollows;
    std::unordered_map<int, std::deque<std::pair<int, int>>> mUserToTweets;
    int mCount;

   public:
    Twitter() : mUserToFollows{}, mUserToTweets{}, mCount{0} {}

    void postTweet(int userId, int tweetId) {
        mUserToTweets[userId].emplace_front(mCount, tweetId);
        mCount++;
        if (mUserToTweets[userId].size() > kFeedSize) {
            mUserToTweets[userId].pop_back();
        }
    }

    vector<int> getNewsFeed(int userId) {
        mUserToFollows[userId].insert(userId);
        std::priority_queue<std::tuple<int, int, int, int>> h;
        for (const auto uid : mUserToFollows[userId]) {
            if (mUserToTweets.contains(uid) && !mUserToTweets.at(uid).empty()) {
                h.emplace(mUserToTweets.at(uid)[0].first, mUserToTweets.at(uid)[0].second, uid, 1);
            }
        }
        std::vector<int> result;
        while (!h.empty() && result.size() < kFeedSize) {
            auto [count, tweetId, uid, idx] = h.top();
            h.pop();
            result.push_back(tweetId);
            if (idx < mUserToTweets.at(uid).size()) {
                h.emplace(mUserToTweets.at(uid)[idx].first, mUserToTweets.at(uid)[idx].second, uid,
                          idx + 1);
            }
        }
        return result;
    }

    void follow(int followerId, int followeeId) { mUserToFollows[followerId].insert(followeeId); }

    void unfollow(int followerId, int followeeId) { mUserToFollows[followerId].erase(followeeId); }
};

int main() {
    return 0;
}
