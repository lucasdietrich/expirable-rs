pub mod expirable;

pub use expirable::{ExpirableTrait, ttl};

#[cfg(test)]
pub mod expirable_test;
