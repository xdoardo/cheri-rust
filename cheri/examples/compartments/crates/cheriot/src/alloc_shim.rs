#[rustc_std_internal_symbol]
#[linkage = "weak"]
fn __rust_no_alloc_shim_is_unstable_v2() {}

#[rustc_std_internal_symbol]
#[linkage = "weak"]
unsafe fn __rust_alloc_error_handler(size: usize, align: usize) -> ! {
    unsafe { alloc::alloc::__alloc_error_handler::__rdl_alloc_error_handler(size, align) }
}
