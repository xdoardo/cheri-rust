//! The `my_app` compartment.

#![no_std]
#![allow(cheriot_compartment_call_may_leak)]

extern crate cheriot;

#[cfg(not(target_os = "cheriotrtos"))]
compile_error!("This crate can only compile to CHERIoT!");

/// Our entry-point.
#[unsafe(export_name = "_Z9call_rustv")]
pub fn call_rust() -> core::ffi::c_int {
    log::record("hello", "from rust");
    core::ffi::c_int::from(0)
}
