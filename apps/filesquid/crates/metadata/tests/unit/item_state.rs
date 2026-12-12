//! Item state of a file or aggregate record (MD-0.11; MD-S-015, ADR 042
//! Decisions 3 and 8): the parent link, the hidden flag, the deleted state
//! and the listing order key, and the order of siblings.

use std::cmp::Ordering;

use filesquid_metadata::item::{
    compare_siblings, is_order_key, order_key_between, ItemError, ItemState, Sibling,
    MAX_ORDER_KEY_BYTES,
};

/// A canonical UUID v4.
const PARENT: &str = "7b0c2f8e-1111-4222-8333-444455556666";

#[test]
fn a_new_item_has_no_parent_is_shown_is_not_deleted_and_has_no_key() {
    let item = ItemState::default();
    assert_eq!(item.parent_id(), None);
    assert!(!item.hidden());
    assert_eq!(item.deleted(), None);
    assert_eq!(item.order_key(), None);
    assert_eq!(item.is_part_of(), None);
    assert_eq!(item.validate(), Ok(()));
}

#[test]
fn a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of() {
    let mut item = ItemState::default();
    item.set_parent_id(Some(PARENT)).unwrap();
    assert_eq!(item.parent_id(), Some(PARENT));
    assert_eq!(item.is_part_of(), Some(format!("urn:uuid:{PARENT}")));
    item.set_parent_id(None).unwrap();
    assert_eq!(item.parent_id(), None);
    for bad in [
        "",
        "not-a-uuid",
        "7b0c2f8e-1111-1222-8333-444455556666",
        "7b0c2f8e-1111-4222-c333-444455556666",
        "urn:uuid:7b0c2f8e-1111-4222-8333-444455556666",
        "7b0c2f8e11114222833344445555666",
        "7B0C2F8E-1111-4222-8333-444455556666",
        "7b0c2f8e-1111-4222-B333-444455556666",
    ] {
        assert_eq!(
            item.set_parent_id(Some(bad)),
            Err(ItemError::InvalidParentId),
            "{bad}"
        );
    }
    assert_eq!(item.parent_id(), None, "a refused parent changes nothing");
}

#[test]
fn the_deleted_state_is_two_rfc_3339_utc_times_or_none() {
    let mut item = ItemState::default();
    item.set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    let deleted = item.deleted().expect("deleted");
    assert_eq!(deleted.deleted_at, "2026-12-11T10:00:00Z");
    assert_eq!(deleted.purge_after, "2027-01-10T10:00:00Z");
    assert_eq!(
        item.set_deleted("2026-12-11 10:00:00", "2027-01-10T10:00:00Z"),
        Err(ItemError::InvalidDeletedAt)
    );
    assert_eq!(
        item.set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00+01:00"),
        Err(ItemError::InvalidPurgeAfter)
    );
    item.clear_deleted();
    assert_eq!(item.deleted(), None);
}

#[test]
fn an_order_key_is_1_to_64_bytes_of_digits_and_ascii_letters() {
    assert!(is_order_key("V"));
    assert!(is_order_key(&"z".repeat(MAX_ORDER_KEY_BYTES)));
    for bad in ["", "a b", "a-b", "é", "a_b"] {
        assert!(!is_order_key(bad), "{bad:?}");
    }
    assert!(!is_order_key(&"z".repeat(MAX_ORDER_KEY_BYTES + 1)));
    let mut item = ItemState::default();
    item.set_order_key(Some("0Az")).unwrap();
    assert_eq!(item.order_key(), Some("0Az"));
    assert_eq!(
        item.set_order_key(Some("a/b")),
        Err(ItemError::InvalidOrderKey)
    );
    assert_eq!(item.order_key(), Some("0Az"));
    item.set_order_key(None).unwrap();
    assert_eq!(item.order_key(), None);
}

#[test]
fn a_key_between_two_neighbours_sorts_bytewise_between_them() {
    let first = order_key_between(None, None).unwrap();
    assert!(is_order_key(&first));
    let before = order_key_between(None, Some(&first)).unwrap();
    let after = order_key_between(Some(&first), None).unwrap();
    assert!(before.as_bytes() < first.as_bytes());
    assert!(first.as_bytes() < after.as_bytes());
    let between = order_key_between(Some(&first), Some(&after)).unwrap();
    assert!(first.as_bytes() < between.as_bytes() && between.as_bytes() < after.as_bytes());
    for (low, high) in [
        ("A", "B"),
        ("Az", "B"),
        ("A", "A1"),
        ("9", "A"),
        ("a", "a00001"),
    ] {
        let key = order_key_between(Some(low), Some(high)).unwrap();
        assert!(is_order_key(&key), "{key}");
        assert!(low.as_bytes() < key.as_bytes(), "{low} < {key}");
        assert!(key.as_bytes() < high.as_bytes(), "{key} < {high}");
    }
}

#[test]
fn placing_many_items_at_one_end_never_rewrites_a_neighbour() {
    let mut first = order_key_between(None, None).unwrap();
    let mut last = first.clone();
    for _ in 0..200 {
        let front = order_key_between(None, Some(&first)).unwrap();
        assert!(front.as_bytes() < first.as_bytes());
        first = front;
        let back = order_key_between(Some(&last), None).unwrap();
        assert!(last.as_bytes() < back.as_bytes());
        last = back;
    }
    assert!(first.len() <= MAX_ORDER_KEY_BYTES && last.len() <= MAX_ORDER_KEY_BYTES);
}

#[test]
fn neighbours_that_leave_no_key_between_them_are_refused() {
    assert_eq!(
        order_key_between(Some("B"), Some("A")),
        Err(ItemError::NeighboursOutOfOrder)
    );
    assert_eq!(
        order_key_between(Some("A"), Some("A")),
        Err(ItemError::NeighboursOutOfOrder)
    );
    assert_eq!(
        order_key_between(Some("A"), Some("A0")),
        Err(ItemError::NoRoomBetween)
    );
    assert_eq!(
        order_key_between(None, Some("0")),
        Err(ItemError::NoRoomBetween)
    );
    assert_eq!(
        order_key_between(Some("a b"), None),
        Err(ItemError::InvalidOrderKey)
    );
    let full = "z".repeat(MAX_ORDER_KEY_BYTES);
    assert_eq!(
        order_key_between(Some(&full), None),
        Err(ItemError::NoRoomBetween)
    );
}

/// A sibling with `key`, `name` and `identifier`.
fn sibling<'a>(key: Option<&'a str>, name: &'a str, identifier: &'a str) -> Sibling<'a> {
    Sibling {
        order_key: key,
        name: name.as_bytes(),
        identifier,
    }
}

#[test]
fn siblings_are_ordered_by_key_then_name_then_identifier() {
    let by_key = compare_siblings(&sibling(Some("A"), "z", "2"), &sibling(Some("B"), "a", "1"));
    assert_eq!(by_key, Ordering::Less, "the key decides before the name");
    let equal_keys = compare_siblings(&sibling(Some("A"), "b", "1"), &sibling(Some("A"), "a", "2"));
    assert_eq!(equal_keys, Ordering::Greater, "equal keys: by name");
    let absent = compare_siblings(&sibling(None, "a", "2"), &sibling(None, "a", "1"));
    assert_eq!(
        absent,
        Ordering::Greater,
        "absent keys, equal names: by identifier"
    );
    let same = compare_siblings(&sibling(None, "a", "1"), &sibling(None, "a", "1"));
    assert_eq!(same, Ordering::Equal);
    let keyed_first = compare_siblings(&sibling(Some("z"), "z", "9"), &sibling(None, "a", "1"));
    assert_eq!(
        keyed_first,
        Ordering::Less,
        "a placed item comes before unplaced ones"
    );
    let mut items = [
        sibling(None, "b", "1"),
        sibling(Some("M"), "x", "5"),
        sibling(None, "a", "9"),
        sibling(Some("C"), "y", "4"),
        sibling(Some("C"), "c", "3"),
    ];
    items.sort_by(compare_siblings);
    let ids: Vec<&str> = items.iter().map(|s| s.identifier).collect();
    assert_eq!(ids, ["3", "4", "5", "9", "1"]);
}

#[test]
fn a_purge_time_earlier_than_the_deletion_time_is_refused() {
    let mut item = ItemState::default();
    assert_eq!(
        item.set_deleted("2026-12-11T10:00:00Z", "2026-12-10T10:00:00Z"),
        Err(ItemError::PurgeBeforeDeletion),
        "an item cannot be purged before it was deleted"
    );
    assert_eq!(item.deleted(), None, "a refused state changes nothing");
    assert_eq!(
        item.set_deleted("2026-12-11T10:00:00.5Z", "2026-12-11T10:00:00Z"),
        Err(ItemError::PurgeBeforeDeletion),
        "half a second earlier"
    );
    assert_eq!(
        item.set_deleted("2026-12-11T10:00:00.25Z", "2026-12-11T10:00:00.125Z"),
        Err(ItemError::PurgeBeforeDeletion),
        "fractions compare as numbers, not by length"
    );
    for (deleted_at, purge_after) in [
        ("2026-12-11T10:00:00Z", "2026-12-11T10:00:00Z"),
        ("2026-12-11T10:00:00.50Z", "2026-12-11T10:00:00.5Z"),
        ("2026-12-11T10:00:00Z", "2026-12-11T10:00:00.001Z"),
        ("2026-12-11T10:00:00.9Z", "2026-12-11T10:00:01Z"),
        ("2026-12-31T23:59:59Z", "2027-01-01T00:00:00Z"),
    ] {
        assert_eq!(
            item.set_deleted(deleted_at, purge_after),
            Ok(()),
            "{deleted_at} then {purge_after}"
        );
    }
}
