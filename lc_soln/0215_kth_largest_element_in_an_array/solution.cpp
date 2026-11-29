class Solution {
public:
    int findKthLargest(vector<int>& nums, int k) {
        std::priority_queue<int, std::vector<int>, std::greater<int>> h;
        for (int num : nums) {
            if (h.size() == k) {
                if (num > h.top()) {
                    h.pop();
                    h.push(num);
                }
            } else {
                h.push(num);
            }
        }
        return h.top();
    }
};

