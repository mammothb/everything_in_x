class Solution {
public:
    int leastInterval(vector<char>& tasks, int n) {
        std::array<int, 26> counter;
        for (char task : tasks) {
            counter[task - 'A']++;
        }
        std::priority_queue<int> pq;
        for (int i = 0; i < 26; i++) {
            if (counter[i] > 0) {
                pq.push(counter[i]);
            }
        }
        std::queue<std::pair<int, int>> q;
        int time = 0;
        while (!pq.empty() || !q.empty()) {
            time++;
            if (pq.empty()) {
                time = q.front().first;
            } else {
                int count = pq.top() - 1;
                pq.pop();
                if (count > 0) {
                    q.push({time + n, count});
                }
            }
            if (!q.empty() && q.front().first == time) {
                pq.push(q.front().second);
                q.pop();
            }
        }
        return time;
    }
};

int main() {
    return 0;
}
