# rust-maglev [![travis build](https://api.travis-ci.org/flier/rust-maglev.svg)](https://travis-ci.org/flier/rust-maglev) [![crate](https://img.shields.io/crates/v/maglev.svg)](https://crates.io/crates/maglev) [![docs](https://docs.rs/maglev/badge.svg)](https://docs.rs/maglev/)
Google's consistent hashing algorithm

## Usage

To use `maglev`, first add this to your `Cargo.toml`:

```toml
[dependencies]
maglev = "0.2"
```

And then, use `Maglev` with `ConsistentHasher` trait

```rust
use maglev::{ConsistentHasher, Maglev};

fn main() {
    let m = Maglev::new(vec!["Monday",
                            "Tuesday",
                            "Wednesday",
                            "Thursday",
                            "Friday",
                            "Saturday",
                            "Sunday"]);

    assert_eq!(m["alice"], "Friday");
    assert_eq!(m["bob"], "Wednesday");

    // When the node list changed, ensure to use same `capacity` to rebuild

    let m = Maglev::with_capacity(vec!["Monday",
                                  // "Tuesday",
                                    "Wednesday",
                                  // "Thursday",
                                    "Friday",
                                    "Saturday",
                                    "Sunday"],
                                m.capacity());

    assert_eq!(m["alice"], "Friday");
    assert_eq!(m["bob"], "Wednesday");
}
```

Maglev use `std::collections::hash_map::DefaultHasher` by default, we could use the given hash builder to hash keys.

```rust
use fasthash::spooky::Hash128;
use maglev::Maglev;

fn main() {
    let m = Maglev::with_hasher(vec!["Monday",
                                     "Tuesday",
                                     "Wednesday",
                                     "Thursday",
                                     "Friday",
                                     "Saturday",
                                     "Sunday"],
                                Hash128 {});

    assert_eq!(m["alice"], "Monday");
    assert_eq!(m["bob"], "Wednesday");
}
```

## Complexity

Time and space complexity of `Maglev::with_capacity()` (and `Maglev::new()`), where **N** is the number of nodes and **M** is the effective capacity (next prime >= requested capacity; defaults to `N * 100` when capacity is 0).

| Phase | Time | Space |
|---|---|---|
| Prime sieve (`primal::Sieve`) | O(M log log M) | O(M) |
| Permutation table construction | O(N * M) | O(N * M) |
| Lookup table population | O(N * M) worst case, O(M) expected | O(N + M) |
| **Total** | **O(N * M)** | **O(N * M)** |

- **Prime sieve**: uses the Sieve of Eratosthenes to find the next prime >= capacity.
- **Permutation table**: for each of the N nodes, a full permutation vector of length M is generated and stored in memory.
- **Lookup table population**: fills M slots in round-robin across N nodes, skipping already-occupied entries. With good hash distribution the expected cost is O(M); in the worst case each node may scan up to M entries, giving O(N * M).

The dominant cost is the permutation table, which is unconditionally O(N * M) in both time and space. The sieve term O(M log log M) is subsumed by O(N * M) for any N >= 1.

Lookup via `get()` is **O(1)** — a single hash computation plus one table index.