// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2025 Lucas Dietrich <lucas.dietrich.git@proton.me>
use expirable::{Expirable, ttl};
use std::time::Duration;

#[derive(Default)]
struct Simple {
    ttl: Option<Duration>,
}

impl Expirable<Duration> for Simple {
    type Instant = Duration; // simplistic instant representation
    fn ttl(&self, _now: &Duration) -> Option<Duration> {
        self.ttl
    }
}

fn main() {
    let now = Duration::from_secs(0);
    let items = vec![
        Simple {
            ttl: Some(Duration::from_secs(10)),
        },
        Simple {
            ttl: Some(Duration::from_secs(3)),
        },
        Simple { ttl: None },
    ];
    println!("Min TTL = {:?}", items.iter().ttl(&now)); // Some(3)
    println!("Expired? {}", items.iter().is_expired(&now));
    println!("Expirable? {}", items.iter().is_expirable(&now));

    let raw = [
        Some(Duration::from_secs(10)),
        Some(Duration::from_secs(3)),
        None,
    ];
    println!("Reduced TTL = {:?}", ttl(&raw)); // Some(3)
}
