class MedianFinder {
    std::priority_queue<int> mLower;
    std::priority_queue<int, std::vector<int>, std::greater<int>> mUpper;

   public:
    MedianFinder() : mLower{}, mUpper{} {}

    void addNum(int num) {
        if (!mLower.empty() && num <= mLower.top()) {
            mLower.push(num);
        } else {
            mUpper.push(num);
        }
        if (mLower.size() > mUpper.size() + 1) {
            mUpper.push(mLower.top());
            mLower.pop();
        }
        if (mUpper.size() > mLower.size() + 1) {
            mLower.push(mUpper.top());
            mUpper.pop();
        }
    }

    double findMedian() {
        if (mLower.size() > mUpper.size()) {
            return mLower.top();
        }
        if (mUpper.size() > mLower.size()) {
            return mUpper.top();
        }
        return static_cast<double>(mLower.top() + mUpper.top()) / 2.0;
    }
};

int main() {
    return 0;
}
