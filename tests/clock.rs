use time::{Duration, OffsetDateTime, UtcOffset};
use user_service::{infra::clock::UtcClock, interface::clock::Clock};

#[test]
fn defaults_to_current_utc_time() {
    let clock = UtcClock::default();
    let before = OffsetDateTime::now_utc();

    let now = clock.now();

    assert_eq!(now.offset(), UtcOffset::UTC);
    assert!((before..=OffsetDateTime::now_utc()).contains(&now));
}

#[test]
fn fixed_time_is_local_to_each_clock_and_can_be_replaced() {
    let clock = UtcClock::default();
    let other = UtcClock::default();
    let start = OffsetDateTime::UNIX_EPOCH;
    clock.set_time(start.to_offset(UtcOffset::from_hms(3, 0, 0).unwrap()));
    other.set_time(start + Duration::DAY);

    assert_eq!(clock.now().offset(), UtcOffset::UTC);
    assert_eq!(clock.now(), start);
    clock.set_time(start + Duration::SECOND);
    assert_eq!(clock.now(), start + Duration::SECOND);
    assert_eq!(clock.now(), start + Duration::SECOND);
    assert_eq!(other.now(), start + Duration::DAY);
}
