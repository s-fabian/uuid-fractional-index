//! uuid-fractional-index
//!
//! Usage:
//!
//! ```
//! # use uuid_fractional_index::uuid_index;
//!
//! # fn main() {
//!  let index1 = uuid_index(None, None).expect("a uuid");
//!  let index2 = uuid_index(Some(index1), None).expect("a uuid");
//!  let index3 = uuid_index(Some(index1), Some(index2)).expect("a uuid");
//!
//!  assert!(
//!     index2 < index1
//!         && index3 > index2
//!         && index3 < index1
//!  );
//! # }
//! ```

use uuid::Uuid;

const MIN: Uuid = Uuid::new_v8([u8::MIN; 16]);

const MAX: Uuid = Uuid::new_v8([u8::MAX; 16]);

fn remove_padding(from: u128) -> u128 {
    let part1 = from >> 80 << 74; // len = 48
    let part2 = from >> 64 << 64 << 52 >> 54; // len = 12
    let part3 = from << 66 >> 66; // len = 62
    part1 | part2 | part3
}

fn add_padding(from: u128) -> u128 {
    let part1 = from >> 74 << 80;
    let part2 = from >> 62 << 64 << 52 >> 52;
    let part3 = from << 66 >> 66;
    part1 | part2 | part3
}

/// Get a new `Uuid` between two other `Uuid`s
pub fn uuid_index(before: Option<Uuid>, after: Option<Uuid>) -> Option<Uuid> {
    let min = remove_padding(after.unwrap_or(MIN).as_u128());
    let max = remove_padding(before.unwrap_or(MAX).as_u128());

    if min >= max {
        return None;
    }

    let new = min / 2 + max / 2;
    if new <= min || new >= max {
        return None;
    }
    Some(Uuid::new_v8(add_padding(new).to_be_bytes()))
}

#[cfg(test)]
#[test]
fn test_padding() {
    let n = u128::MAX;
    let shifted = add_padding(remove_padding(n)) & 0xFFFFFFFFFFFF4FFFBFFFFFFFFFFFFFFF
        | 0x40008000000000000000;

    let n = n & 0xFFFFFFFFFFFF4FFFBFFFFFFFFFFFFFFF | 0x40008000000000000000;

    assert_eq!(n, shifted);
}

#[cfg(test)]
#[test]
fn test() {
    let uuid1 = uuid_index(None, None).unwrap();

    let uuid2 = uuid_index(None, Some(uuid1)).unwrap();
    assert!(uuid2 > uuid1);

    let uuid3 = uuid_index(Some(uuid2), Some(uuid1)).unwrap();
    assert!(uuid3 < uuid2);
    assert!(uuid3 > uuid1);
}
