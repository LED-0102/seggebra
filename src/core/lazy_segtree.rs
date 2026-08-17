use crate::spec::LazySegTreeSpec;

pub struct LazySegTree<S: LazySegTreeSpec> {
    n: usize,
    size: usize,
    data: Vec<S::Value>,
    lazy: Vec<S::Update>,
}

impl<S: LazySegTreeSpec> LazySegTree<S> {
    pub fn new(n: usize) -> Self {
        let size = n.max(1).next_power_of_two();

        Self {
            n,
            size,
            data: vec![S::identity(); 2 * size],
            lazy: vec![S::update_identity(); 2 * size],
        }
    }

    pub fn build(arr: &[S::Value]) -> Self {
        let n = arr.len();
        let size = n.max(1).next_power_of_two();

        let mut seg = Self {
            n,
            size,
            data: vec![S::identity(); 2 * size],
            lazy: vec![S::update_identity(); 2 * size],
        };

        if n > 0 {
            seg.build_rec(1, 0, size, arr);
        }

        seg
    }

    fn build_rec(
        &mut self,
        node: usize,
        l: usize,
        r: usize,
        arr: &[S::Value],
    ) {
        if r - l == 1 {
            if l < arr.len() {
                self.data[node] = arr[l];
            }
            return;
        }

        let m = (l + r) / 2;

        self.build_rec(node * 2, l, m, arr);
        self.build_rec(node * 2 + 1, m, r, arr);

        self.pull(node);
    }

    #[inline]
    fn pull(&mut self, node: usize) {
        self.data[node] = S::combine(
            self.data[node * 2],
            self.data[node * 2 + 1],
        );
    }

    #[inline]
    fn apply_node(
        &mut self,
        node: usize,
        len: usize,
        upd: S::Update,
    ) {
        self.data[node] =
            S::apply(upd, self.data[node], len);

        self.lazy[node] =
            S::compose(upd, self.lazy[node]);
    }

    #[inline]
    fn push(
        &mut self,
        node: usize,
        left_len: usize,
        right_len: usize,
    ) {
        let upd = self.lazy[node];

        self.apply_node(node * 2, left_len, upd);
        self.apply_node(node * 2 + 1, right_len, upd);

        self.lazy[node] = S::update_identity();
    }

    pub fn range_update(
        &mut self,
        l: usize,
        r: usize,
        upd: S::Update,
    ) {
        assert!(l <= r);
        assert!(r <= self.n);

        self.range_update_rec(
            1,
            0,
            self.size,
            l,
            r,
            upd,
        );
    }

    fn range_update_rec(
        &mut self,
        node: usize,
        nl: usize,
        nr: usize,
        ql: usize,
        qr: usize,
        upd: S::Update,
    ) {
        if nr <= ql || qr <= nl {
            return;
        }

        if ql <= nl && nr <= qr {
            self.apply_node(node, nr - nl, upd);
            return;
        }

        let mid = (nl + nr) / 2;

        self.push(
            node,
            mid - nl,
            nr - mid,
        );

        self.range_update_rec(
            node * 2,
            nl,
            mid,
            ql,
            qr,
            upd,
        );

        self.range_update_rec(
            node * 2 + 1,
            mid,
            nr,
            ql,
            qr,
            upd,
        );

        self.pull(node);
    }

    pub fn range_query(
        &mut self,
        l: usize,
        r: usize,
    ) -> S::Value {
        assert!(l <= r);
        assert!(r <= self.n);

        self.range_query_rec(
            1,
            0,
            self.size,
            l,
            r,
        )
    }

    fn range_query_rec(
        &mut self,
        node: usize,
        nl: usize,
        nr: usize,
        ql: usize,
        qr: usize,
    ) -> S::Value {
        if nr <= ql || qr <= nl {
            return S::identity();
        }

        if ql <= nl && nr <= qr {
            return self.data[node];
        }

        let mid = (nl + nr) / 2;

        self.push(
            node,
            mid - nl,
            nr - mid,
        );

        let left = self.range_query_rec(
            node * 2,
            nl,
            mid,
            ql,
            qr,
        );

        let right = self.range_query_rec(
            node * 2 + 1,
            mid,
            nr,
            ql,
            qr,
        );

        S::combine(left, right)
    }

    pub fn point_update(
        &mut self,
        idx: usize,
        value: S::Value,
    ) {
        assert!(idx < self.n);

        self.point_update_rec(
            1,
            0,
            self.size,
            idx,
            value,
        );
    }

    fn point_update_rec(
        &mut self,
        node: usize,
        nl: usize,
        nr: usize,
        idx: usize,
        value: S::Value,
    ) {
        if nr - nl == 1 {
            self.data[node] = value;
            self.lazy[node] = S::update_identity();
            return;
        }

        let mid = (nl + nr) / 2;

        self.push(
            node,
            mid - nl,
            nr - mid,
        );

        if idx < mid {
            self.point_update_rec(
                node * 2,
                nl,
                mid,
                idx,
                value,
            );
        } else {
            self.point_update_rec(
                node * 2 + 1,
                mid,
                nr,
                idx,
                value,
            );
        }

        self.pull(node);
    }

    pub fn get(
        &mut self,
        idx: usize,
    ) -> S::Value {
        self.range_query(idx, idx + 1)
    }
}