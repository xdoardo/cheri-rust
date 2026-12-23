#!/bin/bash

CHERIOT_LLVM_PROJECT_PATH=${CHERIOT_SYSROOT_DIR:-"../../../build/host/llvm/"}
CHERIOT_RUSTC_PATH="../../../build/host/stage1/bin/rustc"

# Assumptions: you already have compiled the compiler. You also have cargo, git, xmake, a CHERIoT simulator and CHERIoT LLVM with clang.
set +x

# 1. Clone the RTOS. [TEMPORARY: Patched version.]
git clone https://github.com/xdoardo/cheriot-rtos.git --recursive --depth=1 --branch=rust-cheriot-compartments 2>/dev/null

# 2. Configure and run xmake.
xmake config -P . --sdk="$CHERIOT_LLVM_PROJECT_PATH" --rc="$CHERIOT_RUSTC_PATH" 2>&1 > /dev/null
output=$(xmake run 2>/dev/null)
if [[ $output =~ "[log] hello -> from rust" ]]; then
    echo "Example ran correctly"
    exit 0
else
    echo "Something went wrong, can't find the expected output!"
    exit 1
fi
