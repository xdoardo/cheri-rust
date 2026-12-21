//@ only-riscv32cheriot-unknown-cheriotrtos
//@ aux-build:compartments/other_compartment.rs
//@ aux-build:compartments/same_compartment.rs
//@ compile-flags: -Copt-level=0 -Zcheriot-compartment=this_compartment

#![no_std]
#![crate_type = "rlib"]

extern crate other_compartment;
extern crate same_compartment;

// CHECK: define dso_local cheriot_compartmentcalleecc void @_RNvCseMnuiGSjwDW_19compartment_imports6public() unnamed_addr addrspace(200) #2
pub fn public() {
    // CHECK: call cheriot_compartmentcalleecc addrspace(200) void @_RNvCsg8BFh7ew535_16same_compartment22compartment_entrypoint() #4
    same_compartment::compartment_entrypoint();

    // CHECK: call cheriot_compartmentcallcc addrspace(200) void @_RNvCsbDq5Z07u0pn_17other_compartment22compartment_entrypoint() #4
    other_compartment::compartment_entrypoint();

    #[allow(cheriot_compartment_call_may_leak)]
    {
        // CHECK: call addrspace(200) void @_RINvCsbDq5Z07u0pn_17other_compartment22generic_non_entrypointhECseMnuiGSjwDW_19compartment_imports() #4
        other_compartment::generic_non_entrypoint::<u8>();
    }

    #[allow(cheriot_compartment_call_may_leak)]
    {
        // CHECK: call addrspace(200) void @_RNvCsbDq5Z07u0pn_17other_compartment21inline_non_entrypointCseMnuiGSjwDW_19compartment_imports() #4
        other_compartment::inline_non_entrypoint();
    }
}
