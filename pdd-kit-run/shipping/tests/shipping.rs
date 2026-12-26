use shipping::shipping_fee;

#[test]
fn just_below_the_threshold_pays() {
    assert_eq!(shipping_fee(4999), 500);
}

#[test]
fn just_above_the_threshold_is_free() {
    assert_eq!(shipping_fee(5001), 0);
}
