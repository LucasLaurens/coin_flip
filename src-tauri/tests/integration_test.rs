use coin_flip_lib::flip::{flip, FlipEnum};

#[test]
fn test_flip() {
    let result = flip();
    let flip = FlipEnum::from(result);
    assert!(matches!(flip, FlipEnum::Pile | FlipEnum::Face));
}