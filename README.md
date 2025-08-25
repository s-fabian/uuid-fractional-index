# uuid-fractional-index

Usage:

```rust
use uuid_fractional_index::uuid_index;

fn main() {
    let index1 = uuid_index(None, None).expect("a uuid");
    let index2 = uuid_index(Some(index1), None).expect("a uuid");
    let index3 = uuid_index(Some(index1), Some(index2)).expect("a uuid");

    assert!(
        index2 < index1
        && index3 > index2
        && index3 < index1
    );
}
```
