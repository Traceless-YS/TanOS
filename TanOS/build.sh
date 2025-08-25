#!/bin/bash

# 构建Tanos操作系统
echo "Building TanOS..."
cargo build

if [ $? -eq 0 ]; then
    echo "Build successful!"
    echo "To run with QEMU:"
    echo "qemu-system-x86_64 -drive format=raw,file=target/x86_64-tanos/debug/tanos"
else
    echo "Build failed!"
    exit 1
fi