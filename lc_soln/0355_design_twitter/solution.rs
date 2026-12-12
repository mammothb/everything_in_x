use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

const FEED_SIZE: usize = 10;

struct Twitter {
    user_to_follows: HashMap<i32, HashSet<i32>>,
    user_to_tweets: HashMap<i32, VecDeque<(i32, i32)>>,
    count: i32,
}

impl Twitter {
    pub fn new() -> Self {
        Self {
            user_to_follows: HashMap::new(),
            user_to_tweets: HashMap::new(),
            count: 0
        }
    }

    pub fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        let tweets = self.user_to_tweets.entry(user_id).or_default();
        tweets.push_front((self.count, tweet_id));
        self.count += 1;
        if tweets.len() > FEED_SIZE {
            tweets.pop_back();
        }
    }

    pub fn get_news_feed(&mut self, user_id: i32) -> Vec<i32> {
        self.user_to_follows
            .entry(user_id)
            .or_default()
            .insert(user_id);

        let follows: Vec<i32> = self.user_to_follows.get(&user_id).map(|s| s.iter().copied().collect()).unwrap_or_default();
        let mut h = BinaryHeap::<(i32, i32, i32, usize)>::new();

        for uid in follows {
            if let Some(tweets) = self.user_to_tweets.get(&uid) && let Some(&(count, tid)) = tweets.front() {
                h.push((count, tid, uid, 1));
            }
        }

        let mut result = Vec::with_capacity(FEED_SIZE);
        while let Some((_, tid, uid, idx)) = h.pop() && result.len() < FEED_SIZE {
            result.push(tid);
            if let Some(tweets) = self.user_to_tweets.get(&uid) && let Some(&(count, new_tid)) = tweets.get(idx) {
                h.push((count, new_tid, uid, idx + 1));
            }
        }
        result
    }

    pub fn follow(&mut self, follower_id: i32, followee_id: i32) {
        self.user_to_follows
            .entry(follower_id)
            .or_default()
            .insert(followee_id);
    }

    pub fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        if let Some(follows) = self.user_to_follows.get_mut(&follower_id) {
            follows.remove(&followee_id);
        }
    }
}

fn main() {
}
