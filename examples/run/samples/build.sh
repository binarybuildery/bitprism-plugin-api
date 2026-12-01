#!/usr/bin/env bash
# Builds the sample programs as static Linux x86-64 executables into assets/bin, with clang and lld.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="$here/../../../assets/bin"
flags=(--target=x86_64-linux-gnu -nostdlib -static -fuse-ld=lld -Wl,--build-id=none)
clang "${flags[@]}" -o "$out/hello_x86_64.elf" "$here/hello.s"
clang "${flags[@]}" -O2 -ffreestanding -fno-builtin -fno-stack-protector -fno-pic -mno-sse \
  -o "$out/squares_x86_64.elf" "$here/squares.c"
