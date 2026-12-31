# HANDOVER — Origin OS on Motorola XT912 (paste this into a fresh agent)

You are taking over a real hardware project mid-flight. Everything below is verified fact
from this machine unless marked TODO/UNKNOWN. Do not redo completed steps. Do not flash,
erase, unlock, or format anything on the phone — the owner's hard rule is below.

---

## 0. OWNER'S HARD RULES (non-negotiable)

1. **Preserve original Android.** Never overwrite/format the stock OS. Everything is built
   *around* it (dual-boot). Stock Android 2.3.5 must remain bootable at all times.
2. **No destructive device operation** (unlock bootloader, erase/flash partitions, modify
   boot/system) without presenting exact commands to the owner and getting approval first.
   (Root installation via `su` into /system/xbin was discussed/planned; snapshot first.)
3. Motorola's update/account servers are dead — owner cannot update Android or obtain a
   Motorola account. Dual-boot Linux is the only path. Don't suggest OTA/server routes.
4. Device is the owner's own phone (forgotten lock-screen password, factory-reset already
   done by owner via recovery — legitimate on Android 2.3.5, pre-FRP era).

## 1. GOAL

Turn a Motorola DROID RAZR (XT912, 2011) into a **developer phone** running **Origin OS**:
a small custom Linux system dual-booted alongside untouched stock Android, heavily
customized on top of a **Debian armhf rootfs** (owner-selected 2026-12-31 over a minimal
custom rootfs and over chroot-on-stock as the final design).

"Origin OS" = our own init/services/UI/shell/package-manager + the existing **Origin
programming language runtime** as the native scripting/app environment, on a Linux kernel
foundation. It is a real OS project, not a launcher skin or mockup.

## 2. DEVICE — verified facts

- Model: **Motorola XT912 "DROID RAZR"** (Verizon CDMA), codename `cdma_spyder`, board `omap4`
- USB: VID_22B8, serial `0A3BEB721801D00A`. Modes seen: mass-storage (PID 4318/4316),
  ADB (PID 4317, `Motorola ADB Interface`)
- SoC: TI **OMAP4430**, 2× Cortex-A9 @1.2GHz (ARMv7, NEON/VFPv3), PowerVR SGX540 GPU,
  1 GB RAM, 16 GB eMMC, 4.3" 540×960 Super AMOLED
- Stock firmware: **Android 2.3.5 Gingerbread** (API 10), build `6.5.1-73_DHD-11_M1-2`
  (2011-11-30), fingerprint
  `verizon/spyder_vzw/cdma_spyder:2.3.5/6.5.1-73_DHD-11_M1-2/111130:user/release-keys`
- Kernel: **2.6.35.7-ge88eaad** SMP PREEMPT, gcc 4.4.3. No Device Tree (board files era).
- Bootloader: **locked, verifies Motorola signature on boot.img.** No official unlock ever
  existed for CDMA XT912. AP Fastboot will refuse unsigned images. Therefore NO replacing
  the OS/boot partition — dual-boot via 2nd-init + kexec from rooted stock is the design
  (same technique Safestrap used on this phone in 2012).
- Proprietary-blocked hardware (plan around, don't promise): SGX540 GPU (closed Android
  blob only), LTE/CDMA modem (closed baseband IPC), WL1283 Wi-Fi/BT (needs TI firmware
  blobs from stock), camera ISP tuning. Framebuffer (DSS), eMMC, USB, TWL6030 PMIC,
  touchscreen are tractable.
- Partitions (mmcblk1, 15.5 GB): p14 boot 8MB, p15 recovery 9MB, p20 system 640MB,
  p21 cache 1GB, p23 webtop 1.3GB, p24 userdata 3GB (~2GB free), p25 emstorage 8GB
  (= /sdcard, the "MOT" FAT volume), p7 pds 4MB, p16 cdrom 212MB.
  Mounts: /system ext3 ro, /data ext3 rw, /osh ext3.
- Battery: charged to 100% on 2026-12-31 during root work. Re-check before long ops.
- A second 2GB volume (Drive E: on the PC) contains unrelated legacy/Nokia files — not the
  phone's. Do not touch it.

## 3. WHAT HAS BEEN DONE (verified)

### 3.1 Recon + roadmap (committed to git)
Repo: `C:\Users\smile\origin-os-xt912\`, git log:
- `e75f3f2` Phase 1 recon + `ORIGIN_OS_ROADMAP.md` (228 lines: hardware, approach A/B/C
  scoring, architecture, phased plan, safety rules)
- `80e8261` Dual-boot deployment model adopted (§6a of roadmap)
- `5237209` Phase 0 verified fingerprint over ADB (§1 of roadmap)
Read `ORIGIN_OS_ROADMAP.md` first — it is the detailed design doc. This HANDOVER is the
session-state supplement.

### 3.2 Owner actions (phone-side, done by owner with agent guidance)
- Factory reset via recovery (Vol± menu → Recovery → wipe data) — cleared forgotten lock.
  (Setup wizard hangs on "Communicating with server" — old TLS vs modern Google servers.
  Bypassed enough to proceed; not needed again.)
- Enabled USB debugging: Android 2.3.5 path is **Settings → Applications → Development →
  USB debugging** (no "Developer options" menu, no 7-tap build-number trick on 2.3).

### 3.3 Host-side backups (DO NOT redo)
- `device-backup\MOT\` — full copy of phone's MOT/sdcard volume taken over USB mass-storage
  BEFORE the factory reset: **2,362 files, 191,692,998 bytes** (robocopy verified).
- `device-backup\partitions\` — created, currently EMPTY (partition snapshot not yet pulled;
  see §5 step 1).

### 3.4 ROOT — exploit built and successfully run (2026-12-31)
Final exploit run printed:
```
[+] Found a GingerBread ! 0x00000118
[+] Zerglings caused crash (good news): ...
[+] Rush did it ! It's a GG, man !
[+] Killing ADB and restarting as root... enjoy!
```
And a test invocation returned `uid=0(root) gid=0(root)` once. **Caveat:** a follow-up
`ls -l /data/local/tmp/boomsh` showed `-rwx--x--x` (no visible setuid bit) and subsequent
`boomsh -c id` calls returned empty — so root persistence/mechanism state is
**NOT fully confirmed**. The exploit is idempotent: simply re-running it is safe and is
step 1 for the next agent (§5). After the last run, ADB dropped (expected: exploit kills/
restarts adbd) and the phone was not reconnected before handover.

Root artifacts on phone (expected): `/data/local/tmp/zergRush` (binary),
`/data/local/tmp/boomsh` (setuid copy of zergRush, chmod 04711 by do_root when exploit
fully succeeds), `/data/local/tmp/sh` (copy of /system/bin/sh).

## 4. HOW ROOT WAS ACHIEVED — toolchain saga (so you don't repeat dead ends)

Host: Windows, `C:\Users\smile`. adb/fastboot in
`%LOCALAPPDATA%\Android\platform-tools`. git + cargo present.

Dead ends (don't retry):
- **rageagainstthecage** (compiled fine, ARM ELF): does NOT work on Motorola — Moto's adbd
  drops to shell user via init, so the setuid-adbd vector doesn't apply. Ran, children
  spawned, adbd restarted as uid=2000 shell. Exploit failed silently.
- **Zig musl-static builds**: run on phone but CANNOT dlopen Bionic libc (static musl has
  no dynamic loader) → zergRush's `find_symbol("system")` dies with `[-] dlopen`. Dead end
  for this exploit specifically.
- **NDK r26 API21 Bionic build**: compiles/links, segfaults at startup on Gingerbread libc.
- **NDK r26 API16**: no arm API16 sysroot shipped (min API 21 for arm in r26).
- **WSL2 apt**: `sudo` in WSL Debian needs an interactive password — apt-get hung overnight
  waiting. WSL network itself works (deb.debian.org 200). Don't use WSL sudo unattended.
- **Windows Defender quarantines exploit object files** mid-compile (`ld: cannot open
  ... .o: Operation did not complete because file contains a virus`). FIXED by adding
  Defender exclusions via elevated PowerShell (UAC approved by owner):
  `C:\Users\smile\origin-os-xt912\tools`, `%TEMP%\zig`, `%TEMP%\ndk` are excluded.
  If builds suddenly fail with that error, check exclusions first (needs admin to view).

Working recipe (all present on disk, reuse — don't re-download):
- Exploit source: `tools\root-gb\zergRush.c` (original, revolutionary/zergRush on GitHub)
  and `tools\root-gb\zergRush-ours.c` (PATCHED copy — see below). SHA256 of original:
  `C22F326A2025A83621E38CEB86CE29168A780B11429862A4378F86C5458A8166`.
- Patches in zergRush-ours.c: (1) added `#include <stdint.h>`; (2) replaced
  `socket_local_client("vold",...)` with direct unix connect to `/dev/socket/vold`;
  (3) `property_get/set` resolved at runtime via dlopen("/system/lib/libcutils.so")
  with NULL guards; (4) `__system_property_get` wrapper: try dlopen libc.so, fall back
  to parsing `/system/build.prop` (this fallback is what made version detection work).
- Headers: `tools\root-gb\aosp-include\` (private/android_filesystem_config.h and
  cutils/sockets.h from AOSP android-2.3.7_r1 via googlesource base64; sys/system_properties.h
  replaced with a 2-line stub declaring `__system_property_get`).
- Compiler that WORKS: **NDK r10e** `arm-linux-androideabi-gcc` (gcc 4.9) at
  `tools\ndk10\android-ndk-r10e\toolchains\arm-linux-androideabi-4.9\prebuilt\windows-x86_64\bin\arm-linux-androideabi-gcc.exe`
  with `--sysroot=...\platforms\android-9\arch-arm`. (Extraction of NDK10 hit disk-full
  near the end in cxx-stl sources — toolchain itself is complete and works.)
- Working build command (PowerShell):
  ```powershell
  $env:TMP="C:\Users\smile\origin-os-xt912\tools\tmp"; $env:TEMP=$env:TMP
  & $gcc --sysroot="$sys" -I "C:\...\tools\root-gb\aosp-include" -O2 `
    -o "C:\...\tools\root-gb\zergRush-gb" "C:\...\tools\root-gb\zergRush-ours.c" -ldl
  ```
  Output binary `zergRush-gb` (20,528 bytes, ARM ELF machine=40) already built.
- Also on disk: Zig 0.17.1 (`%TEMP%\zig\zig-x86_64-windows-0.17.1\zig.exe`), NDK r26
  (in `%TEMP%\ndk`, may need re-extract), rageagainstthecage-musl binary (useless, see above).
- **Disk warning:** C: free was ~6.1 GB at handover and has hit full twice. Clean up
  `%TEMP%\ndk.zip`/`ndk10.zip` (already deleted) and partial extractions before big downloads.

## 5. IMMEDIATE NEXT STEPS (in order)

1. **Reconnect phone, confirm root.** `adb devices` → if phone off/unplugged, owner powers
   it on (USB debugging already enabled in Settings → Applications → Development).
   - `adb shell "/data/local/tmp/zergRush"` (re-run if needed; safe/idempotent)
   - Look for `Rush did it !`. ADB will drop/restart — wait ~10s, it reconnects.
   - Verify: `adb shell "ls -l /data/local/tmp/boomsh"` should show setuid (`-rws` or
     `---s` bits, owner root after success) AND
     `adb shell "/data/local/tmp/boomsh -c id"` → `uid=0(root)`.
   - Known quirk: `boomsh -c ...` sometimes returns empty when chained in compound
     commands through `adb shell "..."` quoting. Test with single simple invocations.
     If boomsh won't give root, re-run zergRush-gb from §4 and retry immediately.
2. **Snapshot stock partitions BEFORE anything else** (the recovery path; roadmap Phase 0):
   via root shell: `dd if=/dev/block/mmcblk1p14 of=/sdcard/.../boot.img` (boot),
   p15 recovery, p20 system (640MB), p16 cdrom optional. `adb pull` them to
   `device-backup\partitions\`. userdata (p24, 3GB) only if disk space allows — freeing
   space on C: may be needed first. Prefer pulling to D:/E: if C: is tight... note D:/E:
   in this session were the phone's MOT volume and an unrelated card — verify before use.
3. **Install persistent root** (after snapshot): push `su` + `busybox` (armhf static;
   known source: `n00bware/android_apps_BreadBreaker` repo `assets/payload/{su,busybox,
   Superuser.apk}` on GitHub, or build busybox via NDK10) → remount /system rw via root →
   install to `/system/xbin/su` (setuid 04755) + busybox. This is the one planned stock
   modification; reversible by factory reset. Confirm with owner before doing it.
4. **Build the Origin kernel** (host-only, WSL or NDK10 gcc — no sudo): start from
   Motorola's published XT912 ICS kernel source (board files/panel timings) or mainline
   OMAP4 config informed by Droid-4 (XT894) support. Milestone: `zImage` builds clean.
   Requires disk-space cleanup first (kernel tree ~1-2 GB).
5. **Debian armhf dual-boot rootfs**: build/extract minimal Debian armhf rootfs
   (busybox + sshd + dropbear/openssh + basic tools) sized <500MB, stored as files on
   emstorage (8GB volume) or a partition area — never overwriting stock partitions.
6. **2nd-init hijack + kexec** (approval-gated, §0 rule 2): modified init script runs from
   rooted stock, boot menu/flag selects Stock (default) vs Origin; Origin path kexec-loads
   our kernel+initramfs+Debian rootfs. Failed Origin boot → reboot to stock. This is the
   "First Boot" milestone (roadmap Phase 3/4).
7. **Origin userspace on Debian**: own init (PID1), HAL daemons (display/input/storage/
   power), Origin Shell (REPL), then Origin Runtime (the Origin language bytecode VM from
   the existing Origin project — port as Linux userspace binary; NOTE project rule in
   Nikhil's memory: user must write crucial Origin runtime components himself, assistants
   may only read/explain/review there), then Origin UI (framebuffer, 540×960 touch — NO
   OpenGL/SLint: SGX540 has no open driver and SLint assumes desktop GL), Origin PM
   (signed tar packages, minimal v1), Origin Security (per-daemon unix users + IPC tokens).
   Existing desktop Origin OS plan (`origin-dev/OSPR_upgrade.txt`, Ubuntu+SLint) is a
   different, PC-desktop design — concepts only, do not reuse its implementation.

## 6. ENVIRONMENT / REPO STATE

- Working repo: `C:\Users\smile\origin-os-xt912\` (own git repo; commits in §3.1).
  Key paths: `ORIGIN_OS_ROADMAP.md` (design), `HANDOVER.md` (this file),
  `tools\root-gb\` (exploit sources+binaries+headers), `tools\ndk10\`, `tools\tmp\`,
  `tools\zig-cache\`, `device-backup\MOT\`, `device-backup\partitions\`, `src\`+`docs\`
  (empty dirs from an early bare-metal scaffold — superseded by dual-boot plan).
- Host tools: adb/fastboot (platform-tools), git, cargo/rustc, Python. NO Windows gcc/make/
  cmake/clang. WSL2 Debian+Ubuntu exist but sudo needs interactive password (see §4).
  Working ARM compilers: NDK10 gcc (§4), Zig 0.17.1 (musl/arm-linux only—no Android libc).
- Defender exclusions set for tools/zig/ndk dirs (needed for ALL exploit/kernel builds
  touching tools\ — signatures in objects trip it).
- Disk C: chronically near-full (6.1GB free at handover, hit 0 twice). Clean before
  kernel-tree or Debian-rootfs downloads. Kernel build needs ~2GB+.
- Owner's other relevant projects (context only, in
  `C:\Users\smile\OneDrive\Documents\GitHub\`): `origin` (stable Origin language, PyPI
  `origin-or`), `origin-dev` (v1.8 bytecode VM WIP + desktop Origin OS plan), plus CORI
  robotics etc. Origin OS phone port lives in its own new repo above; do not modify the
  origin/origin-dev repos for this work.

## 7. OPEN UNKNOWNS (honest list)

- Root persistence via boomsh setuid: UNCONFIRMED (§3.4 caveat). First task (§5.1).
- Bootloader lock state in fastboot: presumed locked (stock behaviour); never tested,
  don't test with unsigned images without owner approval.
- Exact current battery health over long sessions; charge ≥50% before exploit/long ops.
- Mainline-vs-Motorola-tree kernel starting point: decide at §5.4 by attempting builds.
- Modem telephony: likely permanently out of scope (closed IPC). GPU accel: out of scope.
- Whether zergRush boomsh root survives reboot (it shouldn't need to — `su` install in
  §5.3 makes root persistent).

## 8. SUGGESTED FIRST MESSAGE TO OWNER

"Reconnect the phone (power on, USB debugging is already on). I'll confirm root, snapshot
the stock partitions, then we build the kernel + Debian rootfs for dual-boot. Stock
Android stays untouched and bootable throughout."
