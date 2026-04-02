use seggebra::prelude::*;

type Spec = SumAdd<i64>;

#[test]
fn test_purq_basic() {
    let arr = vec![1, 2, 3, 4, 5];
    let seg = SegTree::<Spec>::build(&arr);

    assert_eq!(seg.range_query(0, 5), 15);
    assert_eq!(seg.range_query(1, 4), 9);
}

#[test]
fn test_purq_point_update() {
    let mut seg = SegTree::<Spec>::build(&vec![1, 2, 3, 4]);

    seg.point_update(2, 10);
    assert_eq!(seg.range_query(0, 4), 17);
}

#[test]
fn test_purq_point_apply() {
    let mut seg = SegTree::<Spec>::build(&vec![1, 2, 3]);

    seg.point_apply(1, 5);
    assert_eq!(seg.range_query(0, 3), 11);
}

#[test]
fn test_purq_single_element() {
    let seg = SegTree::<Spec>::build(&vec![42]);

    assert_eq!(seg.range_query(0, 1), 42);
}

#[test]
fn test_purq_negative_values() {
    let seg = SegTree::<Spec>::build(&vec![-1, -2, -3]);

    assert_eq!(seg.range_query(0, 3), -6);
}