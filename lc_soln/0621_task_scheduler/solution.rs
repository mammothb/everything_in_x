struct Solution;

    impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let mut counter = HashMap::<char, i32>::new();
        for task in tasks {
            *counter.entry(task).or_insert(0) += 1;
        }
        let mut h = BinaryHeap::<i32>::new();
        for &count in counter.values() {
            h.push(count);
        }
        let mut q = VecDeque::<(i32, i32)>::new();
        let mut time = 0;
        while !h.is_empty() || !q.is_empty() {
            time += 1;
            if let Some(count) = h.pop() {
                if count > 1 {
                    q.push_back((time + n, count - 1));
                }
            } else {
                time = q.front().unwrap().0;
            }
            if let Some(&(ready, count)) = q.front() && ready == time {
                h.push(count);
                q.pop_front();
            }
        }
        time
    }
}

fn main() {
}
