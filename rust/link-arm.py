#!/usr/bin/env python3
"""Rust -> ARMv7 static no_std linker driver for Origin OS (XT912).

Invoked by rustc as `python link-arm.py <rustc linker args...>`. Filters GCC driver
flags rustc emits for the `gcc` linker flavor and calls Zig's cc as the linker.
Set ZIG_EXE to override the zig.exe location.
"""
import os
import subprocess
import sys

args = sys.argv[1:]
zig = os.environ.get("ZIG_EXE") or os.path.join(
    os.environ.get("TEMP", r"C:\Temp"), "zig", "zig-x86_64-windows-0.17.1", "zig.exe"
)
if not os.path.isfile(zig):
    sys.stderr.write(f"link-arm.py: zig.exe not found at {zig} (set ZIG_EXE)\n")
    sys.exit(1)

# Detect requested Rust target from the sysroot path rustc passes in -L.
target = os.environ.get("XT912_RUST_TARGET", "armv7-unknown-linux-musleabihf")
zig_target = "arm-linux-musleabi" if "androideabi" in target else "arm-linux-musleabihf"

DROP_EXACT = {"-pie", "-nodefaultlibs", "-march=armv7-a", "-Wl,-Bdynamic",
              "-Wl,--as-needed", "-Wl,--eh-frame-hdr", "-Wl,-z,noexecstack",
              "-Wl,--gc-sections", "-Wl,-z,relro,-z,now", "-Wl,--strip-all"}
def keep(a: str) -> bool:
    if a in DROP_EXACT or a.startswith("-Wl,-Bstatic"):
        return False
    # no_std bare-metal style entry point: drop CRT startup objects.
    base = a.replace("\\", "/").rsplit("/", 1)[-1]
    if base in {"crt1.o", "Scrt1.o", "crti.o", "crtn.o"}:
        return False
    return True

filtered = [a for a in args if keep(a)]

cmd = [zig, "cc", "-target", zig_target, "-static", "-nostdlib",
       "-Wl,-e,_start"] + filtered
rc = subprocess.call(cmd)
sys.exit(rc)
