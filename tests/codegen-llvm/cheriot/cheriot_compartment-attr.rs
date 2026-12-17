//@ only-riscv32cheriot-unknown-cheriotrtos
//@ compile-flags: -Copt-level=0 -Zcheriot-compartment=this_compartment

// Verify that the `extern "C"` functions with the `cheriot_compartment`
// attribute are correctly generated (i.e. they have the correct CC).

#![no_std]
#![feature(cheriot_attributes)]
#![crate_type = "rlib"]

pub fn public() {
    unsafe {
        // Other compartment; needs cheriot_compartmentcallcc.
        // CHECK: call cheriot_compartmentcallcc addrspace(200) void @extern_other_compartment_entrypoint()
        extern_other_compartment_entrypoint();

        // This one is in the same compartment: should be cheriot_compartmentcalleecc.
        // CHECK: call cheriot_compartmentcalleecc addrspace(200) void @extern_this_compartment_entrypoint()
        extern_this_compartment_entrypoint();
    }
}

unsafe extern "C" {
    // Notice that real applications here most likely would want to use the
    // `#[link_name]` attribute to use the Itanium ABI-mangled name of the
    // export.
    #[cheriot_compartment = "other_compartment"]
    // CHECK: declare dso_local cheriot_compartmentcallcc void @extern_other_compartment_entrypoint() unnamed_addr addrspace(200) #1
    pub fn extern_other_compartment_entrypoint();
}

unsafe extern "C" {
    // CHECK: declare dso_local cheriot_compartmentcalleecc void @extern_this_compartment_entrypoint() unnamed_addr addrspace(200) #0
    #[cheriot_compartment = "this_compartment"]
    pub fn extern_this_compartment_entrypoint();
}

// CHECK: attributes #0 = { nounwind "cheri-compartment"="this_compartment" "interrupt-state"="enabled" "target-cpu"="cheriot" "target-features"="+32bit,+c,+zca,+e,+m,+zmmul,+xcheriot,+relax" }
// CHECK: attributes #1 = { nounwind "cheri-compartment"="other_compartment" "interrupt-state"="enabled" "target-cpu"="cheriot" "target-features"="+32bit,+c,+zca,+e,+m,+zmmul,+xcheriot,+relax" }
