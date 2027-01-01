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
- `8deb326` Handover doc: full state, toolchain saga, next steps for fresh agent
Public GitHub remote: **https://github.com/boblio-max/origin-os-xt912** (PUBLIC, branch `master`).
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

- Working repo (original laptop): `C:\Users\smile\origin-os-xt912\` (commits in §3.1).
  **Public clone URL for any fresh laptop:**
  `git clone https://github.com/boblio-max/origin-os-xt912.git`
  Only source, docs, headers and the 20 KB working exploit binary are tracked;
  `.gitignore` excludes `device-backup/`, `tools/ndk10/`, `tools/zig-cache/`, `tools/tmp/`
  and the failed/superseded exploit binaries.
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

---

# APPENDIX A — FRESH LAPTOP SETUP (from zero, Windows)

This is the exact sequence to reproduce the current state on a different PC. Nothing from
the original `C:\Users\smile` machine is required except the public git repo and the phone.

1. **Clone the public repo** (choose a short path without spaces; ≥15 GB free on the drive):
   ```powershell
   git clone https://github.com/boblio-max/origin-os-xt912.git "$env:USERPROFILE\origin-os-xt912"
   cd "$env:USERPROFILE\origin-os-xt912"
   ```
   The working `tools\root-gb\zergRush-gb` (20,528-byte ARM ELF) is **already committed** —
   you can push and run it without rebuilding. Rebuild only if you modify the source.

2. **Install ADB / platform-tools** (small, zero admin needed):
   ```powershell
   Invoke-WebRequest "https://dl.google.com/android/repository/platform-tools-latest-windows.zip" -OutFile "$env:TEMP\pt.zip"
   Expand-Archive "$env:TEMP\pt.zip" "$env:USERPROFILE\platform-tools" -Force
   $env:PATH = "$env:USERPROFILE\platform-tools;$env:PATH"
   adb version
   ```
   Add `$env:USERPROFILE\platform-tools` to your user PATH permanently if desired.

3. **Windows Defender exclusions (UAC prompt — click Yes).** Without these, Defender
   quarantines exploit object files mid-compile with "Operation did not complete successfully
   because the file contains a virus or potentially unwanted software":
   ```powershell
   $repo = "$env:USERPROFILE\origin-os-xt912"
   $cmd = "Add-MpPreference -ExclusionPath '$repo\tools'; Add-MpPreference -ExclusionPath '$env:TEMP\zig'; Add-MpPreference -ExclusionPath '$env:TEMP\ndk'"
   Start-Process powershell -Verb RunAs -ArgumentList "-NoProfile","-Command",$cmd -Wait
   ```
   Verify with elevated `Get-MpPreference | Select-Object -ExpandProperty ExclusionPath`.
   If you use Zig, also set `$env:ZIG_GLOBAL_CACHE_DIR="$repo\tools\zig-cache"` (Zig's
   default cache under `%LOCALAPPDATA%\zig\tmp` is NOT covered by the exclusion).

4. **Reconnect phone and verify ADB:**
   ```powershell
   adb devices -l
   adb shell "getprop ro.build.fingerprint"
   ```
   Expect `verizon/spyder_vzw/cdma_spyder:2.3.5/6.5.1-73_DHD-11_M1-2/111130:user/release-keys`.
   If empty: power on the phone; USB debugging is already enabled on stock (Settings →
   Applications → Development → USB debugging). Use a data-capable USB cable. On first
   connection the phone may pop up "Allow USB debugging" — accept (check "Always allow").
   USB VID_22B8 PID 4317 = ADB composite, PID 4318/4316 = mass storage (MOT).

5. **Only if you need to rebuild zergRush — selective NDK r10e extraction** (avoids the
   2.8 GB full extract that filled C: on the original laptop; ~1.2 GB instead):
   ```powershell
   Invoke-WebRequest "https://dl.google.com/android/repository/android-ndk-r10e-windows-x86_64.zip" -OutFile "$env:TEMP\ndk10.zip"
   python -c "
   import zipfile, os
   z = zipfile.ZipFile(os.environ['TEMP'] + r'\ndk10.zip')
   keep = ('android-ndk-r10e/toolchains/arm-linux-androideabi-4.9/',
           'android-ndk-r10e/platforms/android-9/arch-arm/')
   dest = os.path.join(os.environ['USERPROFILE'], 'origin-os-xt912', 'tools', 'ndk10')
   for m in z.infolist():
       if m.filename.startswith(keep):
           z.extract(m, dest)
   print('selective extract done')
   "
   Remove-Item "$env:TEMP\ndk10.zip" -Force
   ```
   Then build with the exact API-9 sysroot (this is the ONLY combination proven to run on
   Gingerbread's Bionic libc):
   ```powershell
   $repo = "$env:USERPROFILE\origin-os-xt912"
   $env:TMP="$repo\tools\tmp"; $env:TEMP=$env:TMP; New-Item -ItemType Directory -Force $env:TMP | Out-Null
   $gcc="$repo\tools\ndk10\android-ndk-r10e\toolchains\arm-linux-androideabi-4.9\prebuilt\windows-x86_64\bin\arm-linux-androideabi-gcc.exe"
   $sys="$repo\tools\ndk10\android-ndk-r10e\platforms\android-9\arch-arm"
   & $gcc --sysroot="$sys" -I "$repo\tools\root-gb\aosp-include" -O2 `
       -o "$repo\tools\root-gb\zergRush-gb" "$repo\tools\root-gb\zergRush-ours.c" -ldl
   Get-FileHash "$repo\tools\root-gb\zergRush-gb" -Algorithm SHA256
   ```
   Expected output size 20,528 bytes (hash may vary with timestamps/toolchain install path).
   Do NOT retry rageagainstthecage, Zig-musl static zergRush, or NDK r26 Bionic — see §4.

---

# APPENDIX B — GITHUB COLLABORATION / PULL REQUEST WORKFLOW

- **Public repo (owner `boblio-max`):** https://github.com/boblio-max/origin-os-xt912
- **Default branch:** `master` (protected by workflow, not by force-push).
- **Rule:** the fresh agent works on a feature branch and submits a **pull request**; it
  never pushes directly to `master` and never force-pushes. Owner reviews and merges.
- GitHub CLI `gh` is optional but recommended; HTTPS git credentials work too.

**Fresh agent's branch → PR sequence:**
```powershell
cd "$env:USERPROFILE\origin-os-xt912"
git checkout master
git pull --ff-only origin master
git checkout -b agent/<short-task-name>        # e.g. agent/confirm-root-and-snapshot

# ... do work, then:
git status --short
git diff --stat
git add <specific files>
git -c user.name="Origin OS Agent" -c user.email="origin-os@localhost" `
    commit -m "<imperative summary of what changed and how verified>"
git push -u origin agent/<short-task-name>
gh pr create --base master --head agent/<short-task-name> `
    --title "<short title>" --body "<see PR template below>"
```

**PR body template (fill every field):**
```
## What changed
- <files + purpose>

## Verification (commands + actual output)
- <exact commands run and the observed result; "should work" is not evidence>

## Device safety
- [ ] No format / erase / unlock / flash performed
- [ ] Stock partitions (p14 boot, p15 recovery, p20 system) untouched or snapshotted first
- [ ] Any destructive/approval-gated step was presented to the owner and approved verbatim

## Artifacts
- <new binaries with SHA256, or "none">
```

**Owner's review + merge:**
```powershell
gh pr list
gh pr diff <N>
gh pr checks <N>                 # if any CI is added later
gh pr merge <N> --merge          # after reading the PR and verifying on the phone
```
If `gh` is unavailable: open `https://github.com/boblio-max/origin-os-xt912/pulls`,
or `git fetch origin && git checkout <branch> && git diff master...<branch>` locally.

**Account rule:** always use `boblio-max`, never the `storefrontweb` agency account.
Check active account with `gh auth status` before creating repos/PRs.

---

# APPENDIX C — VERBATIM COMMAND PLAYBOOK (next session)

All paths below assume `$repo = "$env:USERPROFILE\origin-os-xt912"` on a fresh laptop (or
`C:\Users\smile\origin-os-xt912` on the original one).

**C.1 Recon / device health**
```powershell
adb devices -l
adb shell "getprop ro.build.fingerprint; getprop ro.kernel.version; cat /sys/class/power_supply/battery/capacity"
adb shell "cat /proc/partitions; mount"
```

**C.2 Push + run root exploit (idempotent)**
```powershell
adb push "$repo\tools\root-gb\zergRush-gb" /data/local/tmp/zergRush
adb shell "chmod 755 /data/local/tmp/zergRush"
adb shell "/data/local/tmp/zergRush"
```
Look for `[+] Rush did it ! It's a GG, man !` and
`[+] Killing ADB and restarting as root... enjoy!`. ADB will drop — wait ~10 s.
Then verify with **separate simple calls** (compound quoted chains have returned empty):
```powershell
adb devices -l
adb shell "ls -l /data/local/tmp/boomsh"
adb shell "/data/local/tmp/boomsh -c id"     # expect uid=0(root) gid=0(root)
```
If `boomsh -c id` returns empty or `boomsh` lacks setuid bits, re-run the exploit and
retry immediately. Root is volatile (in-memory vold crash + setuid helper), so expect to
re-run it after a reboot until persistent `su` is installed (§5.3, approval-gated).

**C.3 Read-only stock partition snapshot (before ANY persistent modification)**
Do this from the root shell; sizes: p14 = 8 MB, p15 = 9 MB, p20 = 640 MB, p16 = 212 MB.
```powershell
adb shell "/data/local/tmp/boomsh -c 'mkdir -p /sdcard/origin-snap'"
adb shell "/data/local/tmp/boomsh -c 'dd if=/dev/block/mmcblk1p14 of=/sdcard/origin-snap/boot.img'"
adb shell "/data/local/tmp/boomsh -c 'dd if=/dev/block/mmcblk1p15 of=/sdcard/origin-snap/recovery.img'"
adb shell "/data/local/tmp/boomsh -c 'dd if=/dev/block/mmcblk1p20 of=/sdcard/origin-snap/system.img'"
adb shell "ls -l /sdcard/origin-snap"
New-Item -ItemType Directory -Force "$repo\device-backup\partitions" | Out-Null
adb pull /sdcard/origin-snap "$repo\device-backup\partitions"
```
Note: `dd`/shell quoting through `boomsh` has been flaky — if a command produces no output,
verify with `adb shell ls -l /sdcard/origin-snap` rather than assuming success. Clean up
`/sdcard/origin-snap` afterwards to free the phone's 8 GB MOT volume. Never write to any
`/dev/block/mmcblk1p*` device — reads only.

---

# APPENDIX D — FILE INVENTORY & VERIFIED HASHES (SHA256)

Tracked in the public repo (`.gitignore` excludes large/local artifacts):
```
HANDOVER.md                                     (this document)
ORIGIN_OS_ROADMAP.md                            (design + hardware recon + phased plan)
.gitignore
tools/root-gb/zergRush.c                        14,820 B  original revolutionary/zergRush
tools/root-gb/zergRush-ours.c                   16,688 B  PATCHED working source
tools/root-gb/zergRush-gb                       20,528 B  WORKING ARM ELF (machine=40)
tools/root-gb/exploid.c                          4,551 B  reference Gingerbreak source
tools/root-gb/rageagainstthecage.c               3,220 B  reference source (dead end on Moto)
tools/root-gb/aosp-include/cutils/sockets.h      2,975 B
tools/root-gb/aosp-include/private/android_filesystem_config.h  9,622 B
tools/root-gb/aosp-include/sys/system_properties.h                 71 B  (2-line stub)
src/  docs/                                      empty scaffold dirs, superseded
```

| File | SHA256 (verified on original laptop) |
|---|---|
| `tools/root-gb/zergRush.c` | `C22F326A2025A83621E38CEB86CE29168A780B11429862A4378F86C5458A8166` |
| `tools/root-gb/zergRush-gb` | `376CAF5BBE6563C5EF915D0428AF95D3CE1DD50E921BAE2DDA0F70C7202A8AA8` |
| `tools/root-gb/zergRush-ours.c` | `62672512480DEA806E5FADEA2D3B2F82EBEC48981D969560517DEB1727AEFFEE` |
| `ORIGIN_OS_ROADMAP.md` | `4C416310D876482112C6BA90BD49DB270851374C48066E41623A59FE5BB2DC95` |
| `HANDOVER.md` | was `2D4C060B07FC2B1E17E81107F579C8D09D8D8BBBA123F355FFBD01D8845A4237` at commit `8deb326` (appendices added after; recompute after clone) |

NOT in the repo (local to original laptop, must be recreated per Appendix A):
`device-backup/MOT/` (2,362 files / 191,692,998 B — pre-reset sdcard backup),
`device-backup/partitions/` (empty), `tools/ndk10/` (2.8 GB NDK r10e), `tools/zig-cache/`.

---

# APPENDIX E — TROUBLESHOOTING TABLE

| Symptom | Cause | Fix |
|---|---|---|
| `adb.exe: no devices/emulators found` right after zergRush | exploit kills/restarts adbd by design | wait ~10 s, `adb devices -l`; power on phone if needed |
| `[-] Not a 2.2/2.3 Android ...` | `__system_property_get` couldn't read Bionic properties | use NDK r10e Bionic build or the `/system/build.prop` fallback in `zergRush-ours.c` |
| `[-] dlopen: No error information` | static musl binary cannot dlopen Android's Bionic libc | use `zergRush-gb` (NDK r10e Bionic), NOT `zergRush-musl` |
| `Segmentation fault` on startup | NDK r26 API21 CRT incompatible with GB libc | NDK r10e `--sysroot=.../platforms/android-9/arch-arm` |
| `Operation did not complete ... virus or potentially unwanted software` | Defender quarantining exploit `.o`/binary | add Defender exclusions (Appendix A step 3), set `ZIG_GLOBAL_CACHE_DIR` if using Zig |
| `ld: ... File too large` / disk full mid-extract | C: near full (happened twice) | selective NDK extract, delete zips, keep ≥10 GB free before kernel/rootfs work |
| `sudo: a password is required` in WSL | WSL sudo needs interactive password | don't rely on unattended WSL apt; use host tools or configure sudo non-interactively with owner approval |
| `boomsh -c ...` returns empty | fragile quoting/volatile setuid state | run single simple `adb shell "/data/local/tmp/boomsh -c id"`; re-run exploit if needed |
| Setup wizard hangs "Communicating with server" | 2011 Google TLS vs modern servers | unrelated to OS build; USB debugging works after bypass |
| Windows shows a 2 GB drive E: | unrelated legacy/Nokia card on original PC | verify volume label/contents before touching any USB drive letter |

---

# APPENDIX F — PASTE-READY KICKOFF PROMPT (fresh agent, fresh laptop)

```
You are taking over "Origin OS on Motorola XT912", a real dual-boot Linux project.
Start by cloning and reading the public repo:
  git clone https://github.com/boblio-max/origin-os-xt912.git
  cd origin-os-xt912
  cat HANDOVER.md          # full state, hard rules, toolchain saga, command playbook
  cat ORIGIN_OS_ROADMAP.md # hardware recon, design decisions, phased roadmap

Hard rules (non-negotiable):
- Preserve stock Android 2.3.5 at all times. Never flash, erase, unlock, format, or
  modify /boot or /system without presenting exact commands and getting explicit owner
  approval first.
- Motorola's account/update servers are down; dual-boot Linux is the only path.
- Work on a branch (agent/<task>) and submit changes as a GitHub pull request to
  boblio-max/origin-os-xt912 (master). Never push directly to master or force-push.
- Use the boblio-max GitHub account, never storefrontweb.
- Verify everything with real command output. Never claim a step succeeded without evidence.

First tasks, in order:
1. Fresh-laptop setup from HANDOVER.md Appendix A (clone, platform-tools, Defender
   exclusions, ADB check). The working ARM exploit binary tools/root-gb/zergRush-gb is
   already in the repo — do NOT rebuild or retry the dead ends in §4.
2. Ask the owner to connect/power on the phone, then confirm root with Appendix C.2.
3. Read-only snapshot of stock partitions p14/p15/p20 to device-backup/partitions via
   Appendix C.3 before ANY persistent modification.
4. Report results and propose the next approval-gated step (persistent su install).
Do not begin kernel or rootfs work until root + snapshot are verified.
```

## 9. VERIFIED LIVE SESSION (2026-12-31, phone reconnected)

- Device: 0A3BEB721801D00A (ADB authorized). Fingerprint confirmed: verizon/spyder_vzw/cdma_spyder:2.3.5/6.5.1-73_DHD-11_M1-2/111130:user/release-keys. Battery 50%.
- Root re-confirmed. Existing /data/local/tmp/boomsh could not be reused (Cannot copy boomsh busy/Permission denied due to leftover files). Re-ran exploit as renamed payload /data/local/tmp/zr2 built from zergRush-ours.c with sh/bsh/crashlog renamed to s2/b2/cl2 to avoid name conflicts. Exploit printed 'Rush did it !' / 'Killing ADB and restarting as root... enjoy!'; after ADB restart: /data/local/tmp/s2 -c id => uid=0(root) gid=0(root), and adb shell id also uid=0(root) (adbd restarted as root by exploit). Root is runtime/volatile until persistent su is installed (approval-gated, section 5.3).
- Read-only stock partition snapshots pulled (no writes to block devices):
  - boot.img (p14, 8,388,608 B) SHA256 AAD876CBFCD151D0B18D4E9FC00471AF9B5CC180F51E5F1AA4ABA4905F2DFEF8
  - recovery.img (p15, 9,437,184 B) SHA256 0CFB9CCB4550EBC302E673F13771CE2737E9679EBECFC37451BD65CB9AF2204A
  - cdrom.img (p16, 222,298,112 B) SHA256 AB8E19834D17D77B01B8DA0E7937CD716823C833ED22C7AB77E171DC11345EFB
  - system.img (p20, 671,088,640 B) SHA256 3A717BDAA6136C5CF0AC07601B710FB4207BA9639CE2849035ED6241702280FC
  Stored locally at device-backup/partitions/ (gitignored). Temp image copies removed from /data/local/tmp.
- Next (approval-gated): install persistent su/busybox/Superuser to /system/xbin after owner confirms; then kernel + Debian armhf dual-boot rootfs.

---

## 10. VERIFIED PERSISTENT ROOT + RUST LOW-LEVEL LAYER (2026-12-31)

### 10.1 Persistent root (owner-approved: "go for it"; only approved /system change)
Stock `/system/xbin` was empty of `su`. Installed Gingerbread-era armhf binaries from
`n00bware/android_apps_BreadBreaker` (`tools/su/`, gitignored):
- `su` 26,264 B, ELF machine=40, SHA256 `5db38527e026464f1e7c529a9507ac9f313e84252c73fbe3a53e24859d188801`
- `busybox` 1,867,568 B, BusyBox v1.17.1, SHA256 `7c88dcbc170c966c8fa763c8996ad3e6f92316794f2e260454c3cec517482922`
- `Superuser.apk` 196,521 B (valid zip)

Exact device sequence executed:
```
adb push tools/su/su /data/local/tmp/su
adb push tools/su/busybox /data/local/tmp/busybox
adb push tools/su/Superuser.apk /data/local/tmp/Superuser.apk
adb shell "/data/local/tmp/s2 -c 'mount -o remount,rw /dev/block/system /system'"
adb shell "/data/local/tmp/s2 -c 'cp /data/local/tmp/su /system/xbin/su; cp /data/local/tmp/busybox /system/xbin/busybox; cp /data/local/tmp/Superuser.apk /system/app/Superuser.apk; chmod 04755 /system/xbin/su; chmod 0755 /system/xbin/busybox; chmod 0644 /system/app/Superuser.apk'"
adb shell "/system/xbin/busybox --install -s /system/xbin"
adb shell "su -c 'mount -o remount,ro /dev/block/system /system; rm /data/local/tmp/su /data/local/tmp/busybox /data/local/tmp/Superuser.apk'"
```
Verified: `adb shell su -c id` → `uid=0(root) gid=0(root)`; `/system` remounted `ro`;
stock p14/p15 SHA256 unchanged (on-device `busybox sha256sum` matched snapshots).
Note: Android toolbox `mount` needs `mount -o remount,rw /dev/block/system /system`.

### 10.2 Language boundary (owner instruction: "install rust on the kernel, not origin")
Rust is the low-level / kernel-adjacent layer; Origin stays a userspace language/runtime
inside the booted OS. Rust toolchain on host: rustc 1.93.0; targets installed
`armv7-linux-androideabi`, `armv7-unknown-linux-musleabihf`,
`armv7-unknown-linux-gnueabihf`. Cross-link via `rust/link-arm.bat` →
`rust/link-arm.py` → Zig `zig cc` (0.17.1, `%TEMP%\zig\...`), with `XT912_RUST_TARGET`
env var to select target and `ZIG_EXE` override if Zig lives elsewhere. The linker path
in `rust/.cargo/config.toml` is relative (`link-arm.bat`), so no fresh-laptop edit needed.
Build command:
```
cd rust
$env:XT912_RUST_TARGET="armv7-linux-androideabi"
cargo build --release --target armv7-linux-androideabi
```

### 10.3 Verified low-level facts on stock 2.6.35.7-ge88eaad
Built and ran two `no_std` ARMv7 Rust binaries on the phone (`rust/` workspace):
- `xt912-probe` (19,940 B androideabi; 8,212 B musleabihf) — raw ARM EABI syscalls,
  no libc. Confirmed: `Hardware: mapphone_CDMA`, VFPv3/NEON, `kexec_load` (ARM
  syscall 347) = **ENOSYS (stock kernel has NO kexec)**; a **hard-float armhf
  (musleabihf) static binary runs natively on the stock kernel**, proving Debian
  armhf userspace viability without a custom kernel.
- `xt912-hijack` (23,384 B androideabi) — ptrace PID 1 2nd-init probe. Confirmed:
  `/proc/1/maps` `/init` base `0x8000`, size `0x16000`; execve stub at `0x81a0`;
  `PTRACE_ATTACH` succeeds, PID 1 enters `t (tracing stop)`, `/proc/1/status`
  polling works (wait4 on PID 1 returns ECHILD on this kernel); ARM ptrace quirk:
  `PTRACE_PEEKDATA` writes the word to the `data` pointer and returns 0.
  Dry-run detaches PID 1 unchanged; `OK: 2nd-init viable`.
- `rootfs /` remount `rw` → `ro` succeeded in RAM with `mount -o remount,rw rootfs /`
  (no disk write). `/dev/loop0`..`loop7` exist. Therefore 2nd-init can replace `/init`
  in RAM only and `switch_root` into a Debian armhf loop image on `emstorage` (p25);
  reboot restores stock Android completely. Roadmap §6a updated accordingly.

