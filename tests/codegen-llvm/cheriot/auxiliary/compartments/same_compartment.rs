//@ only-riscv32cheriot-unknown-cheriotrtos
//@ compile-flags: -Copt-level=0 -Zcheriot-compartment=this_compartment

#![no_std]
#![crate_type = "rlib"]

pub fn compartment_entrypoint() {}
