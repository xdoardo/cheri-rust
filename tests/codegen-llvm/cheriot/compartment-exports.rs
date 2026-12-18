//@ only-riscv32cheriot-unknown-cheriotrtos
//@ compile-flags: -Copt-level=0 -Zcheriot-compartment=this_compartment

// Verify that exported functions of a crate built with `-Zcheriot-compartment` are compartment
// entry-points (i.e. they have the correct CC and attributes), and that other functions are not.

#![no_std]
#![crate_type = "rlib"]

// CHECK: define dso_local cheriot_compartmentcalleecc void @_RNvCs9z5n6OgxDa1_19compartment_exports6public() unnamed_addr addrspace(200) #0
pub fn public() {
    // CHECK: call cheriot_compartmentcalleecc addrspace(200) void @_RNvCs9z5n6OgxDa1_19compartment_exports27this_compartment_entrypoint() #3
    this_compartment_entrypoint();

    // CHECK: call addrspace(200) void @_RNvCs9z5n6OgxDa1_19compartment_exports22private_non_entrypoint() #3
    private_non_entrypoint();

    // CHECK: call addrspace(200) void @_RINvCs9z5n6OgxDa1_19compartment_exports22generic_non_entrypointhEB2_() #3
    generic_non_entrypoint::<u8>();

    // CHECK: call addrspace(200) void @_RNvCs9z5n6OgxDa1_19compartment_exports21inline_non_entrypointB1_() #3
    inline_non_entrypoint();

    let t = MyType;

    // CHECK: call cheriot_compartmentcalleecc addrspace(200) void @_RNvMCs9z5n6OgxDa1_19compartment_exportsNtB2_6MyType22public_type_entrypoint(ptr addrspace(200) %_5) #3
    t.public_type_entrypoint();

    // CHECK:  call addrspace(200) void @_RNvMCs9z5n6OgxDa1_19compartment_exportsNtB2_6MyType23private_type_entrypoint(ptr addrspace(200) %_5) #3
    t.private_type_entrypoint();
}

// CHECK: define dso_local cheriot_compartmentcalleecc void @_RNvCs9z5n6OgxDa1_19compartment_exports27this_compartment_entrypoint() unnamed_addr addrspace(200) #0
pub fn this_compartment_entrypoint() {}

// CHECK: define internal void @_RNvCs9z5n6OgxDa1_19compartment_exports22private_non_entrypoint() unnamed_addr addrspace(200) #1
fn private_non_entrypoint() {}

// CHECK: define dso_local void @_RINvCs9z5n6OgxDa1_19compartment_exports22generic_non_entrypointhEB2_() unnamed_addr addrspace(200) #1
pub fn generic_non_entrypoint<T>() {}

// CHECK: define internal void @_RNvCs9z5n6OgxDa1_19compartment_exports21inline_non_entrypointB1_() unnamed_addr addrspace(200) #2
#[inline]
pub fn inline_non_entrypoint() {}

pub struct MyType;

impl MyType {
    // CHECK:  define dso_local cheriot_compartmentcalleecc void @_RNvMCs9z5n6OgxDa1_19compartment_exportsNtB2_6MyType22public_type_entrypoint(ptr addrspace(200) %self) unnamed_addr addrspace(200) #0
    pub fn public_type_entrypoint(&self) {}

    // CHECK:  define internal void @_RNvMCs9z5n6OgxDa1_19compartment_exportsNtB2_6MyType23private_type_entrypoint(ptr addrspace(200) %self) unnamed_addr addrspace(200) #1
    fn private_type_entrypoint(&self) {}
}

// CHECK: attributes #0 = { nounwind "cheri-compartment"="this_compartment"
// CHECK: attributes #1 = { nounwind "target-cpu"="cheriot"
// CHECK: attributes #2 = { inlinehint nounwind "target-cpu"="cheriot"
