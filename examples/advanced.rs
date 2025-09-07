// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2025 Lucas Dietrich <lucas.dietrich.git@proton.me>
#[cfg(feature = "chrono")]
use chrono::{Duration, NaiveDateTime, Utc};
use expirable::Expirable;

#[cfg(feature = "chrono")]
#[derive(Debug)]
struct Session {
    expiration: Option<NaiveDateTime>,
}

#[cfg(feature = "chrono")]
impl Expirable<Duration> for Session {
    type Instant = NaiveDateTime;
    fn ttl(&self, now: &NaiveDateTime) -> Option<Duration> {
        self.expiration.map(|exp| {
            if exp > *now {
                exp - *now
            } else {
                Duration::zero()
            }
        })
    }
}

#[cfg(feature = "chrono")]
fn main() {
    let now = Utc::now().naive_utc();
    let sessions = vec![
        Session {
            expiration: Some(now + Duration::seconds(30)),
        },
        Session {
            expiration: Some(now + Duration::seconds(5)),
        },
        Session { expiration: None },
    ];
    let ttl = sessions.iter().ttl(&now);
    println!("Earliest session TTL: {:?}", ttl);
    println!("Any session expired? {}", sessions.iter().is_expired(&now));
}

#[cfg(not(feature = "chrono"))]
fn main() {
    eprintln!("Run with --features chrono to see advanced example.");
}
