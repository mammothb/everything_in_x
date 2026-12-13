struct MedianFinder {
    lower: BinaryHeap<i32>,
    upper: BinaryHeap<Reverse<i32>>,
}

impl MedianFinder {
    pub fn new() -> Self {
        Self {
            lower: BinaryHeap::new(),
            upper: BinaryHeap::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        if let Some(&val) = self.lower.peek() && num <= val {
            self.lower.push(num);
        } else {
            self.upper.push(Reverse(num));
        }
        if self.lower.len() > self.upper.len() + 1
                && let Some(val) = self.lower.pop() {
            self.upper.push(Reverse(val));
        }
        if self.upper.len() > self.lower.len() + 1
                && let Some(val) = self.upper.pop() {
            self.lower.push(val.0);
        }

    }

    pub fn find_median(&self) -> f64 {
        if self.lower.len() > self.upper.len() {
            return *self.lower.peek().unwrap() as f64;
        }
        if self.upper.len() > self.lower.len() {
            return self.upper.peek().unwrap().0 as f64;
        }
        (self.lower.peek().unwrap() + self.upper.peek().unwrap().0) as f64 / 2.0
    }
}

fn main() {
}
