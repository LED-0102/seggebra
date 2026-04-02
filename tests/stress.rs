use seggebra::prelude::*;

type Spec = SumAdd<i64>;

#[test]
fn stress_test_rupq() {
    let n = 200000;

    let mut seg = LazySegTree::<Spec>::build(&vec![0; n]);
    let mut naive = vec![0i64; n];

    for i in 0..200 {
        let l = (i * 7 + 3) % n;
        let r = (i * 11 + 5) % n;

        let (l, r) = if l <= r { (l, r + 1) } else { (r, l + 1) };

        let val = (i as i64 % 10) - 5;

        seg.range_update(l, r, val);

        for j in l..r {
            naive[j] += val;
        }
    }

    for i in 0..n {
        let v1 = seg.point_query(i);
        let v2 = naive[i];

        assert_eq!(v1, v2, "Mismatch at index {}", i);
    }
}