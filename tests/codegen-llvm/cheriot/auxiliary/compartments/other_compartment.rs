//@ only-riscv32cheriot-unknown-cheriotrtos
//@ compile-flags: -Copt-level=0 -Zcheriot-compartment=other_compartment

#![no_std]
#![crate_type = "rlib"]

pub extern "C" fn compartment_entrypoint() {}

pub fn generic_non_entrypoint<T>() {}

#[inline]
pub fn inline_non_entrypoint() {}
