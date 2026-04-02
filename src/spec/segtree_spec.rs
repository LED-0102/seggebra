pub trait SegTreeSpec {
    type Value: Copy;
    type Update: Copy;

    fn identity() -> Self::Value;
    fn combine(a: Self::Value, b: Self::Value) -> Self::Value;

    fn apply(update: Self::Update, value: Self::Value, len: usize) -> Self::Value;

    fn compose(new: Self::Update, old: Self::Update) -> Self::Update;

    fn update_identity() -> Self::Update;
}