//! The `log` compartment.

#![no_std]

extern crate cheriot;
use cheriot::*;

#[cfg(not(target_os = "cheriotrtos"))]
compile_error!("This crate can only compile to CHERIoT!");

/// Log a new entry.
pub fn record(key: &str, value: &str) {
    println!("[log] {key} -> {value}");
}
