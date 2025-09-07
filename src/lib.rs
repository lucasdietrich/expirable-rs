// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2025 Lucas Dietrich <lucas.dietrich.git@proton.me>
#![forbid(unsafe_code)]
#![deny(missing_docs, rust_2018_idioms)]
#![cfg_attr(docsrs, feature(doc_cfg))]
//! Unified trait and utilities for handling expiration (time-to-live / TTL) of values,
//! collections, and iterators.
//!
//! # Overview
//! The crate defines:
//! - [`Zero`]: Minimal trait to abstract a "zero" duration/quantity.
//! - [`Expirable`]: Core trait representing something that can expire.
//! - [`ttl`]: Helper to compute the minimum TTL over a slice of `Option<D>` results.
//!
//! It works with:
//! - Plain objects implementing [`Expirable`]
//! - References, `Box`, `Arc`
//! - Slices, `Vec`
//! - Iterators (`slice::Iter`, `hash_map::Values`)
//! - (Optionally) Chrono durations/instants via the `chrono` feature.
//!
//! # Quick Start
//! ```rust
//! use expirable::{Expirable, ttl};
//! use std::time::Duration;
//!
//! #[derive(Default)]
//! struct Item { ttl: Option<Duration> }
//!
//! impl Expirable<Duration> for Item {
//!     type Instant = Duration;
//!     fn ttl(&self, _now: &Duration) -> Option<Duration> { self.ttl }
//! }
//!
//! let now = Duration::from_secs(0);
//! let items = vec![
//!     Item { ttl: Some(Duration::from_secs(5)) },
//!     Item { ttl: Some(Duration::from_secs(2)) },
//!     Item { ttl: None }
//! ];
//! assert_eq!(items.iter().ttl(&now), Some(Duration::from_secs(2)));
//! assert!(items.iter().is_expirable(&now));
//! assert!(!items.iter().is_expired(&now));
//! ```
//!
//! # Feature Flags
//! - `chrono` *(default)*: Enables implementations for `chrono::Duration`.
//!
//! # License
//! Apache-2.0. See [`LICENSE`](https://github.com/yourusername/expirable/blob/main/LICENSE).
//!
//! # MSRV
//! Not fixed yet; tested with current stable.

#[cfg(test)]
/// Internal test module.
pub mod expirable_test;

use std::collections::hash_map;
use std::ops::Add;
use std::slice::Iter;
use std::sync::Arc;

/// A minimal trait representing an additive identity (zero) for a duration-like type.
///
/// Any duration `d` must satisfy: `d + Self::ZERO == d`.
///
/// This abstraction allows the crate to remain generic over different
/// numeric or time duration representations (e.g. `u64`, `std::time::Duration`, `chrono::Duration`).
pub trait Zero: Sized + Add<Self, Output = Self> {
    /// The additive identity value.
    const ZERO: Self;
}

impl Zero for std::time::Duration {
    const ZERO: std::time::Duration = std::time::Duration::ZERO;
}

#[cfg(feature = "chrono")]
impl Zero for chrono::Duration {
    const ZERO: chrono::Duration = chrono::Duration::zero();
}

/// Trait for objects that can expire (i.e., have a time-to-live / TTL).
pub trait Expirable<D>
where
    D: Eq + Ord + Zero,
{
    /// Instant/timestamp type for which the duration can be added to obtain a new instant.
    type Instant: Add<D, Output = Self::Instant>;

    /// Returns whether the object is expirable (has a finite TTL).
    fn is_expirable(&self, now: &Self::Instant) -> bool {
        self.ttl(now).is_some()
    }

    /// Returns whether the object has already expired (`ttl == 0`).
    fn is_expired(&self, now: &Self::Instant) -> bool {
        self.ttl(now).is_some_and(|exp| exp == D::ZERO)
    }

    /// Returns the time until the object expires (time to live / TTL).
    /// If the object is a container / iterator, it should return the minimum time to expire.
    ///
    /// # Arguments
    ///
    /// * `now` - The current instant.
    ///
    /// # Returns
    ///
    /// `Some(duration)` if the object expires, `Some(Zero)` if already expired,
    /// otherwise `None` for non-expirable objects.
    fn ttl(&self, now: &Self::Instant) -> Option<D>;
}

impl<D, E> Expirable<D> for &E
where
    E: Expirable<D>,
    D: Eq + Ord + Zero,
{
    type Instant = E::Instant;

    fn ttl(&self, now: &Self::Instant) -> Option<D> {
        (*self).ttl(now)
    }
}

impl<D, E> Expirable<D> for Box<E>
where
    E: Expirable<D>,
    D: Eq + Ord + Zero,
{
    type Instant = E::Instant;

    fn ttl(&self, now: &Self::Instant) -> Option<D> {
        self.as_ref().ttl(now)
    }
}

impl<D, E> Expirable<D> for Iter<'_, E>
where
    E: Expirable<D>,
    D: Eq + Ord + Zero,
{
    type Instant = E::Instant;

    /// Returns the minimum TTL of an iterator of expirable objects.
    fn ttl(&self, now: &Self::Instant) -> Option<D> {
        self.clone().filter_map(|e| e.ttl(now)).min()
    }
}

impl<D, E, K> Expirable<D> for hash_map::Values<'_, K, E>
where
    E: Expirable<D>,
    D: Eq + Ord + Zero,
{
    type Instant = E::Instant;

    fn ttl(&self, now: &Self::Instant) -> Option<D> {
        self.clone().filter_map(|e| e.ttl(now)).min()
    }
}

impl<D, E> Expirable<D> for &[E]
where
    E: Expirable<D>,
    D: Eq + Ord + Zero,
{
    type Instant = E::Instant;

    fn ttl(&self, now: &Self::Instant) -> Option<D> {
        self.iter().ttl(now)
    }
}

impl<D, E> Expirable<D> for Vec<E>
where
    E: Expirable<D>,
    D: Eq + Ord + Zero,
{
    type Instant = E::Instant;

    fn ttl(&self, now: &Self::Instant) -> Option<D> {
        self.iter().ttl(now)
    }
}

impl<D, E> Expirable<D> for Arc<E>
where
    E: Expirable<D>,
    D: Eq + Ord + Zero,
{
    type Instant = E::Instant;

    fn ttl(&self, now: &Self::Instant) -> Option<D> {
        self.as_ref().ttl(now)
    }
}

/// Returns the minimum time to live among a slice of optional duration results.
///
/// # Arguments
///
/// * `results` - Slice of individual TTL results (e.g. after calling `ttl()` on multiple objects).
///
/// # Returns
///
/// The minimum non-`None` TTL or `None` if all are `None`.
pub fn ttl<D>(results: &[Option<D>]) -> Option<D>
where
    D: Eq + Ord + Default + Copy,
{
    results.iter().filter_map(|t| *t).min()
}
