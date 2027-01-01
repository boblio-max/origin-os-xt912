# Origin OS — Motorola XT912 Hardware Port: Reconnaissance & Roadmap

Status: **Phase 1 complete (reconnaissance). No device-modifying operations performed.**
Date: 2026-12-29

---

## 1. Device Identification (verified from the host)

| Item | Value | Source |
|---|---|---|
| USB identity | `VID_22B8&PID_4318`, serial `0A3BEB721801D00A` | Windows PnP |
| Device name | Motorola XT912 ("Droid RAZR", Verizon/CDMA) | PnP: `Motorola XT912 USB Device` |
| USB mode | **USB Mass Storage** (not ADB, not MTP) | PnP class DiskDrive; `adb devices` = empty |
| Internal storage visible | 8 GB FAT32 FAT volume labelled `MOT` (Drive D:) | `Get-Volume` |
| Second volume | 2 GB FAT (Drive E:) — contents are unrelated legacy card files (Nokia-era), treat as **do not touch** until its origin is confirmed | `Get-ChildItem E:\` |
| Host-visible MOT contents | 2011–2012 era folders (`Android/`, `DCIM/`, `VCast/`, `bug2go/`) | read-only listing only |

**Verified 2026-12-30 over ADB** (after owner factory-reset via recovery — lock screen cleared,
no password needed on Android 2.3.5, pre-FRP era; MOT volume backed up host-side first:
`device-backup/MOT`, 2,362 files / 192 MB):

| Item | Verified value |
|---|---|
| Android | **2.3.5 Gingerbread** (API 10) |
| Build | `6.5.1-73_DHD-11_M1-2` (dated 2011-11-30) |
| Fingerprint | `verizon/spyder_vzw/cdma_spyder:2.3.5/6.5.1-73_DHD-11_M1-2/111130:user/release-keys` |
| Device codename | `cdma_spyder`, board platform `omap4` |
| Kernel | **2.6.35.7-ge88eaad** SMP PREEMPT (gcc 4.4.3) |
| CPU | ARMv7 rev 3 (Cortex-A9), NEON/VFPv3 — matches OMAP4430 |
| ADB shell | uid=2000(shell), not root; `/dev/block/mmcblk1p14` (boot) read = permission denied → full partition dump requires root |
| Partitions (mmcblk1, 15.5 GB) | p14 **boot 8 MB**, p15 recovery 9 MB, p20 system 640 MB, p21 cache 1 GB, p23 webtop 1.3 GB, p24 **userdata 3 GB (~2 GB free)**, p25 **emstorage 8 GB** (the `/sdcard` `MOT` volume), p7 pds 4 MB, p16 cdrom 212 MB |
| Mounts | `/system` ext3 ro, `/data` ext3 rw, `/osh` (webtop) ext3 |

Consequences: (1) 2.3.5 is the most rootable XT912 build — Gingerbread-era exploits
(zergRush/Motofail class) target exactly this; (2) no FRP, no verified boot — the
2nd-init/kexec dual-boot route (§6a) is fully applicable; (3) Origin slot files can be
adb-pushed to `emstorage` (8 GB) without root; only the kexec/hijack step needs root.
Still unknown: bootloader lock state in fastboot terms (presumed locked, stock behaviour),
battery health.

### Hardware specification (published XT912 specifications)

| Component | Specification |
|---|---|
| SoC | Texas Instruments **OMAP4430** |
| CPU | 2× ARM Cortex-A9 @ 1.2 GHz (ARMv7-A, NEON/VFPv3, TrustZone) |
| GPU | Imagination **PowerVR SGX540** @ ~304 MHz |
| RAM | 1 GB LPDDR2 |
| Storage | 16 GB eMMC (internal, partitioned; ~8 GB user FAT visible as `MOT`) |
| Display | 4.3" Super AMOLED, 540×960 (qHD), PenTile |
| Radios | CDMA2000/EV-DO Rev A + LTE (Verizon), Wi-Fi 802.11 b/g/n, Bluetooth 3.0+HS |
| Wi-Fi/BT chip | TI WL1283 (SDIO) |
| Camera | 8 MP rear (1080p), VGA front; TI OMAP ISP |
| Sensors/power | TI TWL6030 PMIC (power, charging, audio codec, RTC) |
| Connectors | micro-USB (data/charge, HDMI via MHL-capable port on RAZR), 3.5 mm jack |
| Shipped OS | Android 2.3 Gingerbread; official path to Android 4.0 ICS |

### Boot architecture (the decisive constraint)

- Boot chain: TI public ROM → MLO (x-loader) → U-Boot (Motorola-customised) → signed `boot.img`.
- **Bootloader is locked and verifies Motorola signatures on the kernel/ramdisk inside `boot.img`.**
  Motorola never released a bootloader unlock for the CDMA XT912 (the GSM XT910 received a limited
  official unlock; this US retail unit did not). AP Fastboot exists, but it will refuse an
  unsigned custom `boot.img`.
- Historical bypasses (2011–2013): **Safestrap / Boot Menu (2nd-init)** — a modified init running
  as root from the stock, signed kernel, which `kexec`-loads a second, unsigned kernel in RAM.
  This is how custom ROMs (CyanogenMod 10/11 era) eventually ran on XT912. The technique depends
  on a **root exploit for the stock firmware** (e.g. the Motofail-class exploits of that era),
  which only works against the specific stock build it was written for.
- Kernel era: stock XT912 kernels are **2.6.35** (Gingerbread) and **3.0.8** (ICS). Neither uses
  Device Tree; board support is compiled-in board files (`omap4droid` board code in Motorola's
  published source releases). Mainline/upstream later added partial OMAP4 support
  (DSS display, MMC, some I2C devices); the closest mainline cousin is the Droid 4 (XT894),
  not the XT912 itself.

### Components that will require proprietary firmware or blobs

| Subsystem | Blocker |
|---|---|
| GPU (SGX540) | PowerVR driver is closed and Android-specific (libIMGegl/libsrv_um). No mainline open driver exists for SGX540. Framebuffer (DSS/OMAPFB-style) rendering is possible; accelerated 3D is effectively blob-bound. |
| LTE/CDMA modem | Closed baseband processor; host talks to it via proprietary IPC (MBM/RIL-style). Telephony on a custom OS = re-implementing the AT/IPC protocol, if signals mode is even reachable without stock init. |
| Wi-Fi/BT (WL1283) | Requires TI closed firmware blobs (`wl127x`/`wl128x` NVS + firmware). Upstream `wl12xx` driver exists; blobs must be extracted from stock firmware. |
| Camera/ISP | OMAP3/4 ISP drivers exist upstream partially; sensor (Omnivision) programming and 3D/ISP tuning parameters were blob/config-driven on stock. |
| Audio codec gas gauge etc. | TWL6030 is largely open via mainline `twl6030` drivers, but routing/mixer setup historically in vendor audio HAL. |
| Touchscreen, display panel | Panel (NT35510-class) timings and touchscreen firmware are board-specific; recoverable from Motorola kernel source. |

### Development environment audit (this host)

| Item | State |
|---|---|
| `adb` / `fastboot` | Present (`%LOCALAPPDATA%\Android\platform-tools`, adb 1.0.41) — but the phone currently exposes neither interface |
| `git`, `cargo`/`rustc` | Present |
| Windows-native gcc/clang/make/cmake/arm-gcc | **Missing** |
| WSL2 | **Available** — Debian (default, stopped) and Ubuntu (stopped), both WSL2. Cross-compilers must be installed there (`gcc-arm-linux-gnueabihf`). |
| Docker | Missing |
| Free disk on C: | **11.9 GB** — enough for a kernel-tree build (a few GB), far too little for a full AOSP checkout/build (100 GB+). This alone kills Approach A on this machine until storage is freed/added. |

### Existing Origin OS material (preserved, not overwritten)

`origin-dev/OSPR_upgrade.txt` contains an earlier **desktop** Origin OS plan (Ubuntu 24.04 +
SLint/Rust UI, keyboard-only, ~113-item checklist). That plan targets a PC desktop and does not
transfer to the XT912 (no keyboard, PowerVR GPU, 1 GB RAM, ARMv7). Per project rules it is kept
as-is; the phone port is a separate design that can reuse its *ideas* (Origin shell, service
model) but not its *implementation* (SLint assumes OpenGL + a desktop Linux).

---

## 2. Approach Evaluation

Scored 1 (worst) – 5 (best) for **this device, this host, this year**.

| Criterion | A. AOSP-based ROM | B. Linux + Origin userspace | C. From-scratch kernel |
|---|---|---|---|
| Hardware compatibility | **5** — CM11-era trees ran on XT912 with working display/touch/radio blobs | 3 — mainline OMAP4 coverage is partial; display/console achievable, GPU/modem not | 1 — every driver, incl. PMIC/USB/MMC, written from bare datasheet |
| Bootloader compatibility | 2 — still needs Safestrap/2nd-init on this locked unit; AOSP image does not remove the signature problem | 2 — same signed-boot wall; Linux kernel must be kexec'd or chain-loaded too | 1 — no path at all past the signed bootloader without a 2nd-stage exploit |
| Driver availability | 5 — Motorola published full kernel source for XT912; blobs extractable | 3 — TI WL12xx upstream; DSS/MMC fine; SGX540 and modem are dead ends | 1 — datasheets only; OMAP4430 TRM is ~5,700 pages plus per-peripheral docs |
| Development complexity | 3 — conceptually standard Android bring-up, but 2013-era build system on a 2026 host will fight back (old Python, old gcc assumptions) | 4 — modern cross-gcc, familiar Linux debugging; no Android build system | 1 — months-to-years to a blinking cursor; no scheduler/IPC/FS to stand on |
| Builds on this host | **1 — 11.9 GB free vs 100 GB+ needed** | 5 — kernel + small userspace fits in a few GB (WSL2) | 5 — tiny binaries |
| Freedom for Origin architecture | 2 — Android's init/HAL/app model is the OS; Origin becomes a skin + apps on top | **5 — Linux supplies only kernel+drivers; init, services, UI, shell, runtime are all ours** | 5 — total freedom, total cost |
| Long-term maintainability | 3 — frozen 2014 platform; security model obsolete but codebase dead | 4 — mainline kernel continues; our userspace is small and Rust-friendly | 2 — we own every bug forever |
| Performance | 3 — Android 4.4 on this SoC is adequate but heavy (ART low in CM11 still Dalvik-era) | **4 — minimal userspace instead of a full framework; Origin runtime is light** | 5 in theory, unreachable in practice |

**Total: A ≈ 23, B ≈ 26, C ≈ 16** — but totals hide the real gates:

- A is disqualified *on this host today* by disk space, and its platform is a museum piece.
  It remains the fallback if the goal ever becomes "daily-driver phone" rather than Origin OS.
- C is disqualified by the locked signed bootloader: there is no point writing a kernel the
  device will refuse to execute. The user-selected "bare-metal from scratch" preference is
  honoured in spirit by B's architecture (our own init/services/UI/runtime directly on Linux),
  but a hand-written kernel cannot be the first-boot vehicle on this hardware. This is a
  hardware fact, not a preference judgement.
- B is the only approach that (i) can actually load a custom kernel image on XT912
  (via the stock-kernel 2nd-init/kexec route, the same route Safestrap used), (ii) builds
  within this host's resources, and (iii) leaves the OS design — init, HAL boundaries,
  Origin language runtime, shell, package manager — entirely ours.

### Recommendation: **Approach B — Linux kernel foundation, Origin OS userspace**

Concretely: a current-ish mainline (or longterm) ARM kernel built with an
OMAP4430 configuration informed by Motorola's published XT912 sources and the upstream
Droid-4/OMAP4 support, carrying only the drivers the hardware can actually support
(DSS framebuffer, MMC/eMMC, USB gadget+host, I2C, TWL6030 PMIC, WL1283 Wi-Fi blobs,
input/touchscreen, serial console for debugging). Everything above the kernel —
init, the Origin HAL service model, the Origin-language runtime (bytecode VM from the
existing Origin project, ported as a normal Linux userspace binary), the shell, and the
UI — is Origin OS code, written primarily in Rust with C only where kernel/Driver
interfaces demand it.

---

## 3. Proposed Origin OS Architecture (on the Linux foundation)

Refined from the proposed subsystem list; boundaries follow "what must be in the kernel"
vs "what is a userspace service communicating over well-defined IPC".

```
┌──────────────────────────────────────────────────────────────┐
│ Origin UI        Origin Shell      Origin PM (packages)      │
├──────────────────────────────────────────────────────────────┤
│ Origin Runtime (Origin-language bytecode VM + stdlib)        │
├──────────────────────────────────────────────────────────────┤
│ Origin Services: names, power, network, audio, telephony*    │
│ Origin Security: capability checks, sandboxing, signing      │
├──────────────────────────────────────────────────────────────┤
│ Origin HAL (daemons): display, input, storage, wifi, audio   │
├──────────────────────────────────────────────────────────────┤
│  init (PID 1, ours)  │  logging  │  device manager (mdev)    │
├──────────────────────────────────────────────────────────────┤
│ Linux kernel (OMAP4430 config) + board support + drivers     │
└──────────────────────────────────────────────────────────────┘
* telephony service is stubbed until modem IPC is understood; see roadmap.
```

| Subsystem | Verdict | Notes |
|---|---|---|
| Origin Kernel | **Replaced by Linux kernel, own board config** | Writing our own kernel is Approach C — rejected on this hardware (see §2). We own the *configuration* and board files, not the scheduler. |
| Origin HAL | **Keep, as userspace daemons** | Each daemon owns one device class, exposes a small IPC API (Unix sockets + a simple typed protocol), runs unprivileged where possible. This mirrors AOSP HAL *boundaries* without adopting AOSP. |
| Origin Runtime | **Keep — this is the Origin language VM** | The existing Origin bytecode VM (`bc/svm.py` lineage, v1.8 direction) compiles to a small static binary for ARMv7. This is the native scripting/app environment and the reason the OS is "Origin" at all levels. Rule from the Origin projects: crucial runtime components are user-written — the port is mechanical/shipping work, not new runtime design by the assistant. |
| Origin UI | **Keep, redrawn for this hardware** | Framebuffer-rendered (no OpenGL — SGX540 has no usable open driver), 540×960 touch-first. SLint does not fit (desktop/OpenGL assumptions); a small retained-mode framebuffer toolkit or a Wayland-lite compositor are the candidate paths — decision deferred to Phase 4 prototyping on host. |
| Origin Services | **Keep** | Plain daemons: power/battery (TWL6030 fuel gauge), network (DHCP, Wi-Fi supplicant control), audio (tiny ALSA mixer service), time, logging. |
| Origin Security | **Keep, simplified honestly** | No SELinux-scale machinery initially: per-service Unix users, filesystem permissions, capability-style IPC tokens for HAL calls, and signed packages (ed25519) in the package manager. Documented as v1 scope, not oversold. |
| Origin Shell | **Keep** | The Origin-language REPL/shell — a day-one deliverable because the runtime is the first userspace binary we boot. Doubles as the hardware-bring-up debugging tool. |
| Origin Package Manager | **Keep, minimal v1** | Tar-based packages with a manifest (name, version, files, signature), installed to `/pkg/<name>` with activate/deactivate symlinks. No dependency solver in v1 — dependencies are explicit and checked, not solved. |

**Integration of the existing Origin language:** the VM is ported as-is (per the
"force user to write crucial components" rule, new VM work stays with the user;
this port consumes the VM as a library/binary). Dialects (`origin.toml` semantics)
carry over unchanged — a dialect line in the shell behaves identically on the phone
and on the desktop. The desktop Origin OS plan (SLint UI) is *not* reused; only its
service/shell concepts, re-implemented for framebuffer + touch.

---

## 4. Phased Roadmap

### Phase 0 — Recon & preservation (this phase)
- [x] Identify device, SoC, boot architecture, host toolchain, disk limits.
- [ ] Get the phone into a state where we can read, not modify: boot stock Android,
      enable USB debugging, capture `getprop`, `/proc/version`, partition table via ADB.
      **Requires the phone to boot stock** — battery/condition check first.
- [ ] **Snapshot original firmware before anything touches it:** full `mmcblk` dump
      (boot, recovery, system, radio) over ADB or a custom recovery-free method.
      This is the recovery path; no later phase starts without it.
- [ ] Record exact stock build fingerprint; root-exploit applicability (Safestrap route)
      depends on it.

### Phase 1 — Reproducible build environment (host-only, no device risk)
- Install in WSL2: `gcc-arm-linux-gnueabihf`, `make`, `bc`, `bison/flex`, `u-boot-tools`
  (`mkimage`), `cpio`/`xz`. Pin versions; script `setup.sh` so the build is reproducible.
- Vendor the kernel source (see Phase 2 decision) under `origin-os-xt912/kernel/`
  as a git submodule or vendored tree with its own branch.
- Free or add disk space on C: (target ≥ 30 GB free) before any large checkout.

### Phase 2 — Low-level Rust layer + Debian armhf rootfs (host builds; device tests approval-gated)
- Rust `no_std` ARMv7 syscall + 2nd-init tooling in `rust/` (kernel-adjacent, not Origin).
- Stage a minimal Debian armhf rootfs image on `emstorage` (p25) with kernel 2.6.35.7
  compatible modules/firmware from the stock snapshots; no custom kernel required for v1.
- Optional later: a host-built Origin kernel (`zImage`) from Motorola's 3.0.8 ICS tree
  or mainline `omap4-droidrazr`, used only if stock-kernel driver gaps demand it.

### Phase 3 — First boot on device (⚠ approval-gated, destructive-capable)
- Preferred route: **Safestrap-style 2nd-init + kexec from rooted stock kernel** —
  nothing on the boot partitions is overwritten; powering off returns to stock.
- Alternative (only if the stock build is rootable): AP Fastboot `boot` of a test image.
  Expected to fail signature checks on this locked unit — test is informative, not a plan.
- ⚠ **No unlock, erase, or flash operation will be run without presenting the exact
  command set and receiving explicit approval (per project safety rules).**
- Milestone: Origin OS kernel reaches the Origin Shell prompt on the phone's screen
  and/or USB serial, with stock firmware untouched and bootable.

### Phase 4 — Origin userspace v1
- init + device node management, /proc & /sys mounts, logging to eMMC.
- Origin Runtime binary (ARMv7) → Origin Shell as PID-1-adjacent first process.
- HAL daemons: display (framebuffer), input, storage, power.
- Origin PM v1 (signed tar packages) + one packaged demo app in Origin language.

### Phase 5 — Hardware completion (each item separately verified, none claimed early)
- Wi-Fi networking (DHCP, ping, SSH server) → audio in/out → **display UI toolkit**
  (framebuffer compositor, touch window management) → power management/suspend →
  camera (still capture via ISP, if sensor programming is recoverable) →
  telephony (modem IPC research spike; may remain a hard "no" on this hardware) →
  GPU acceleration (closed — expected permanently out of scope).

---

## 5. First Achievable Engineering Milestone

**M1 (host-only, zero device risk, ~1 session):** WSL2 build environment scripted and
verified — cross-compiler installs, a stock mainline ARM kernel `defconfig` builds to a
`zImage` inside WSL, and `mkimage`-wrapped boot images are produced by a single
`make origin-bootimg` target. Success is checkable entirely on the host:
`file zImage` reports an ARM Linux kernel and the build log is clean.

**M2 (needs phone booted to stock + approval):** firmware snapshot captured and stock
build fingerprint recorded — the gate for every later device step.

M1 requires no phone interaction at all and de-risks everything downstream. Phase 3
(first on-device boot) is deliberately *not* the first milestone: on a locked-bootloader
XT912 it is gated on the stock firmware being rootable, which we will not know until M2.

---

## 6. Open Questions / Unknowns (not fabricated)

1. **Current firmware build** — RESOLVED 2026-12-30: Android 2.3.5, build
   `6.5.1-73_DHD-11_M1-2`. Rootability via Gingerbread-era exploits is expected but
   not yet demonstrated; that test is itself the next approval-gated decision.
2. **Device condition** — PARTIALLY RESOLVED: boots stock Android 2.3.5 and serves
   ADB after factory reset. Long-run battery/storage health still unproven.
3. **Mainline vs Motorola-tree kernel starting point** — to be decided in Phase 2 by
   attempting both builds; Motorola's tree has the board code, mainline has the future.
4. **Modem IPC feasibility** — genuinely unknown; treated as a research spike, not a
   committed feature.
5. **Origin VM porting effort to ARMv7 Linux** — the VM is Python today; whether it
   ships as a Python interpreter on-device (simpler, slower) or a compiled binary
   (matching the v1.8 bytecode direction) is a user decision affecting Phase 4 scope.

---

## 6a. Dual-Boot Deployment Model (adopted 2026-12-30)

The phone is **not** formatted and stock firmware is **not** overwritten. Origin OS
runs as the second system, exactly the model Safestrap proved on this hardware in 2012:

```
Power on → stock signed boot.img / stock 2.6.35.7 kernel (untouched, verified by bootloader)
  → stock /init from initramfs (untouched on disk)
  → [when Origin boot is selected] Rust 2nd-init hijack from a root shell on stock:
       remount rootfs rw IN RAM ONLY, write our /init payload, ptrace PID 1 → execve("/init")
       → Origin /init (PID 1) mounts Debian armhf rootfs via loop from emstorage
         and switch_root → Origin init / HAL / Shell / UI
  → reboot restores stock Android completely (stock /init reloads from signed boot.img)
```

- **Why this is the only shape that works here:** the bootloader verifies Motorola's
  signature on `boot.img`; a replaced/formatted boot partition will simply refuse to
  boot. Verified live on 2026-12-31: stock kernel returns **ENOSYS for `kexec_load`
  (ARM syscall 347)**, so a kexec-based second kernel is NOT available. Instead,
  `rootfs /` can be remounted `rw` in RAM, `/init` is replaceable in RAM only, and
  ptrace attach + execve hijack of PID 1 works (`execve` stub confirmed at `0x81a0`).
  No protected partition is written, and a failed Origin boot recovers by rebooting
  into stock. A custom Origin kernel remains optional future work; v1 runs Debian
  armhf userspace on the stock kernel (hard-float armhf Rust binary verified running).
- **Language boundary:** Rust owns the kernel-adjacent / low-level layer (`rust/`
  workspace: no_std ARMv7 syscalls, ptrace 2nd-init, future init/HAL/framebuffer).
  Origin is a userspace scripting/runtime layer inside the booted system — NOT at
  kernel level.
- **Boot selection:** a flag file is checked by the root-triggered hijack; default =
  stock with a short timeout window to choose Origin. (Safestrap used an on-screen
  boot menu; ours starts with a flag file set from the Origin Shell or via ADB.)
- **Storage:** Origin rootfs is a disk image file on `emstorage` (p25, 8 GB) attached
  through `/dev/loop*` (confirmed present). Stock `/system` and `/data` are never
  written by the Origin side.
- **Prerequisite (unchanged):** root on the *current* stock build. The phone was
  factory-reset via recovery on 2026-12-29 (lock screen cleared; MOT-volume contents
  backed up host-side to `device-backup/MOT`, 2,362 files / 192 MB). Exact Android/
  kernel build still to be captured over ADB once USB debugging is enabled.
- This supersedes the "replace the OS" reading of Phase 3; all other phases stand.

---

## 7. Safety Rules in Effect

- No bootloader unlock, partition erase, firmware flash, or boot-partition modification
  without presenting the proposed operation and receiving explicit approval.
- Original firmware snapshot (Phase 0) precedes any deployment attempt — no exceptions.
- No generic Motorola firmware image will be assumed compatible with this XT912 unit.
- Hardware-specific code stays isolated (`kernel/board-xt912/`, `hal/<device>/`).
- Existing Origin projects (language runtime, desktop Origin OS plan) are preserved
  untouched; this port is a new tree that consumes them.

*Generated from Phase 1 reconnaissance. No device-modifying commands were run.*
