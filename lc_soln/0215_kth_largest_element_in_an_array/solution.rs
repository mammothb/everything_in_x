use std::collections::BinaryHeap;

impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        let mut h = BinaryHeap::<Reverse<i32>>::with_capacity(k as usize);
        for num in nums {
            if h.len() == k as usize {
                if let Some(top) = h.peek() && num > top.0 {
                    h.pop();
                    h.push(Reverse(num));
                }
            } else {
                h.push(Reverse(num));
            }
        }
        h.peek().unwrap().0
    }
}

