# Origin OS — Motorola XT912 dual-boot developer phone

Real hardware project: build a small, heavily customized **Origin OS** (Debian armhf rootfs
+ our own init / shell / runtime / framebuffer UI) that dual-boots alongside **untouched
stock Android 2.3.5** on a Motorola DROID RAZR XT912 (`cdma_spyder`, TI OMAP4430).

**Hard rule:** stock Android must stay intact and bootable. No flash, erase, unlock,
format, or modification of boot/system partitions without explicit owner approval.

## Start here (for a fresh agent or a fresh laptop)

1. **[HANDOVER.md](HANDOVER.md)** — complete current state, verified device facts, owner
   rules, toolchain saga/dead ends, verbatim command playbook, fresh-laptop setup,
   GitHub PR workflow, hashes, troubleshooting, and a paste-ready kickoff prompt.
2. **[ORIGIN_OS_ROADMAP.md](ORIGIN_OS_ROADMAP.md)** — hardware recon, approach
   comparison, architecture, dual-boot model, and phased roadmap.

## Current status (2026-12-31)

- Stock fingerprint verified over ADB; full pre-reset `/sdcard` (`MOT`) backup taken.
- Root achieved via patched `zergRush` built with NDK r10e (API 9 Bionic); persistence
  still to be confirmed on reconnect.
- Stock partition snapshot is the next read-only step before any persistent change.

## Contributing

Work on a branch `agent/<task>` and open a pull request against `master`. Do not push
directly to `master`. See `HANDOVER.md` Appendix B for the exact workflow and PR template.
