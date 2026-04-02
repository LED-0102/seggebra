use crate::spec::SegTreeSpec;

pub struct LazySegTree<S: SegTreeSpec> {
    size: usize,
    lazy: Vec<S::Update>,
    data: Vec<S::Value>,
}

impl<S: SegTreeSpec> LazySegTree<S> {
    pub fn new(n: usize) -> Self {
        let size = n.next_power_of_two();
        Self {
            size,
            lazy: vec![S::update_identity(); 2 * size],
            data: vec![S::identity(); size],
        }
    }

    pub fn build(arr: &[S::Value]) -> Self {
        let n = arr.len();
        let size = n.next_power_of_two();

        let mut data = vec![S::identity(); size];
        for i in 0..n {
            data[i] = arr[i];
        }

        Self {
            size,
            lazy: vec![S::update_identity(); 2 * size],
            data,
        }
    }

    pub fn range_update(&mut self, mut l: usize, mut r: usize, upd: S::Update) {
        l += self.size;
        r += self.size;

        while l < r {
            if l & 1 == 1 {
                self.lazy[l] = S::compose(upd, self.lazy[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                self.lazy[r] = S::compose(upd, self.lazy[r]);
            }
            l >>= 1;
            r >>= 1;
        }
    }

    pub fn point_query(&self, mut idx: usize) -> S::Value {
        let mut res = self.data[idx];
        idx += self.size;

        while idx > 0 {
            res = S::apply(self.lazy[idx], res, 1);
            idx >>= 1;
        }

        res
    }

    pub fn set(&mut self, idx: usize, val: S::Value) {
        self.data[idx] = val;
    }
}