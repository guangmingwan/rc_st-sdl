#!/bin/sh
# Build st for WQX D2 (800x480, JZ4750) using the retrofw SDK
export PATH="/opt/retrofw/bin:$PATH"
make clean
exec make TARGET=d2 CC=mipsel-linux-gcc "$@"
