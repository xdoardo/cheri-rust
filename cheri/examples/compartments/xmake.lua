-- Copyright Microsoft and CHERIoT Contributors.
-- SPDX-License-Identifier: MIT

set_project("Rust and compartments")

local rtosdir = path.absolute("./cheriot-rtos")
local sdkdir = rtosdir .. "/sdk"

includes(sdkdir)
set_toolchains("cheriot-clang")

option("board")
    set_default("sail")

compartment("my_app")
    add_rust_crate("./crates/my_app/Cargo.toml", {
        deps_compartments = {
            ["./crates/log/Cargo.toml"] = "log"
        }
    })
    add_files("./rtos_shim.cc")

compartment("log")
    add_rust_crate("./crates/log/Cargo.toml")
    add_files("./rtos_shim.cc")

firmware("rust-and-compartments")
    -- RTOS-provided libraries
    add_deps("freestanding", "debug", "stdio")

    -- Our compartments
    add_deps("log")
    add_deps("my_app")
    on_load(function(target)
        target:values_set("threads", {
            {
                compartment = "my_app",
                priority = 1,
                entry_point = "call_rust",
                stack_size = 0x1F00,
                trusted_stack_frames = 6,
            },
        }, { expand = false })
    end)
