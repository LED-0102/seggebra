use crate::spec::SegTreeSpec;

pub struct SegTree<S: SegTreeSpec> {
    size: usize,
    data: Vec<S::Value>,
}

impl<S: SegTreeSpec> SegTree<S> {
    pub fn new(n: usize) -> Self {
        let size = n.next_power_of_two();
        Self {
            size,
            data: vec![S::identity(); 2 * size],
        }
    }

    pub fn build(arr: &[S::Value]) -> Self {
        let n = arr.len();
        let size = n.next_power_of_two();
        let mut data = vec![S::identity(); 2 * size];

        for i in 0..n {
            data[size + i] = arr[i];
        }

        for i in (1..size).rev() {
            data[i] = S::combine(data[2 * i], data[2 * i + 1]);
        }

        Self { size, data }
    }

    pub fn point_update(&mut self, mut idx: usize, value: S::Value) {
        idx += self.size;
        self.data[idx] = value;

        while idx > 1 {
            idx >>= 1;
            self.data[idx] =
                S::combine(self.data[2 * idx], self.data[2 * idx + 1]);
        }
    }

    pub fn point_apply(&mut self, mut idx: usize, update: S::Update) {
        idx += self.size;

        self.data[idx] = S::apply(update, self.data[idx], 1);

        while idx > 1 {
            idx >>= 1;
            self.data[idx] =
                S::combine(self.data[2 * idx], self.data[2 * idx + 1]);
        }
    }

    pub fn range_query(&self, mut l: usize, mut r: usize) -> S::Value {
        l += self.size;
        r += self.size;

        let mut left = S::identity();
        let mut right = S::identity();

        while l < r {
            if l & 1 == 1 {
                left = S::combine(left, self.data[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                right = S::combine(self.data[r], right);
            }
            l >>= 1;
            r >>= 1;
        }

        S::combine(left, right)
    }
}