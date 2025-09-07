# expirable

Lightweight trait & helpers to unify expiration / time-to-live (TTL) handling for values, collections, and iterators.

[![Crates.io](https://img.shields.io/crates/v/expirable.svg)](https://crates.io/crates/expirable)
[![Docs](https://docs.rs/expirable/badge.svg)](https://docs.rs/expirable)
[![CI](https://github.com/yourusername/expirable/actions/workflows/ci.yml/badge.svg)](https://github.com/yourusername/expirable/actions/workflows/ci.yml)

## Features

- Implement `Expirable` for your types.
- Works transparently for:
  - References, `Box`, `Arc`
  - Slices, `Vec`
  - Iterators (`slice::Iter`, `hash_map::Values`)
- Helper `ttl(&[Option<D>])` to reduce a list of `Option<DurationLike>` to the minimum.
- Optional `chrono` integration (enabled by default).

## Install

```toml
[dependencies]
expirable = "0.1"
```

Disable `chrono`:

```toml
expirable = { version = "0.1", default-features = false }
```

## Example (Simple)

```rust
use expirable::{Expirable, ttl};

#[derive(Default)]
struct Item { ttl: Option<u64> }

impl Zero for u64 { const ZERO: u64 = 0; }

impl Expirable<u64> for Item {
    type Instant = u64;
    fn ttl(&self, _now: &u64) -> Option<u64> { self.ttl }
}

let now = 0;
let v = vec![Item { ttl: Some(5) }, Item { ttl: Some(2) }];
assert_eq!(v.iter().ttl(&now), Some(2));
```

## Example (Chrono)

See `examples/advanced.rs`:

```bash
cargo run --example advanced
```

## When to use

- Aggregating TTL in caches.
- Scheduling future tasks.
- Determining earliest expiry among heterogeneous sources.

## Design

A minimal `Zero` trait avoids tying the crate to a specific numeric or duration type.
Container implementations forward and compute the minimum TTL if any contained element is expirable.

## API Highlights

- `Expirable::ttl(&self, now) -> Option<D>`
- `Expirable::is_expired(&self, now)`
- `Expirable::is_expirable(&self, now)`
- `ttl(&[Option<D>]) -> Option<D>`

## MSRV

Not formally fixed yet; tested with latest stable. Adjust edition to 2021 if crates.io rejects 2024.

## License

Apache-2.0. See [LICENSE](LICENSE).

## Contribution

PRs welcome. File issues for ideas or problems.
