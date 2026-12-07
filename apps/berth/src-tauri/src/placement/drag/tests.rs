use super::*;

const F: Rect = Rect {
    x: 100,
    y: 100,
    w: 800,
    h: 600,
};
const F_MOVED: Rect = Rect {
    x: 500,
    y: 300,
    w: 800,
    h: 600,
};

#[test]
fn drop_places_only_an_active_unresized_uncancelled_drag() {
    assert_eq!(
        on_drop(Some(PlaceKey::LeftHalf), false, F, F_MOVED),
        Some(PlaceKey::LeftHalf)
    );
    assert_eq!(on_drop(Some(PlaceKey::LeftHalf), true, F, F_MOVED), None);
    assert_eq!(on_drop(Some(PlaceKey::LeftHalf), false, F, F), None);
    assert_eq!(on_drop(None, false, F, F_MOVED), None);
}

#[test]
fn a_drop_zone_released_where_the_drag_began_places_nothing() {
    assert_eq!(on_drop(Some(PlaceKey::TopHalf), false, F, F), None);
    assert_eq!(
        on_drop(Some(PlaceKey::TopHalf), false, F, F_MOVED),
        Some(PlaceKey::TopHalf)
    );
}
