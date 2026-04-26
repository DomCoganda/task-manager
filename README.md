# Task Manager

The SeraphOS Task Manager — a native desktop application for monitoring system performance
and managing processes. Built in Rust using the
[kairos-framework](https://github.com/DomCoganda/kairos-framework).

Designed to feel immediately familiar to anyone coming from Windows or macOS, while running
natively on Linux with full Wayland support.

---

## Features

### Performance
Real-time monitoring across all major hardware components:

- **CPU** — per-core utilisation graphs, clock speed, temperature, toggleable grid view
- **Memory** — usage history, total/used/available breakdown
- **Disk** — read/write throughput graphs, NVMe and SATA support
- **Wi-Fi** — send/receive graphs, signal strength, adapter and network details
- **GPU** — engine utilisation, VRAM usage, temperature, power draw

GPU monitoring supports:
- NVIDIA via `nvml-wrapper`
- AMD via sysfs (Linux) and ADL (Windows)
- Intel via PDH (Windows) and `intel_gpu_top` (Linux)

### Processes
- Grouped by Apps, Background, and OS processes
- Collapsible groups
- Sortable columns: Name, Status, CPU, Memory, Disk, Network
- Processes sharing a name grouped under a single expandable entry
- Linux-only: live terminal output panel showing journalctl log streams

---

## Built With

- [kairos-framework](https://github.com/DomCoganda/kairos-framework) — SeraphOS UI stack
- [iced](https://github.com/iced-rs/iced) — GPU-accelerated rendering (via kairos)
- [sysinfo](https://github.com/GuillaumeGomez/sysinfo) — CPU, memory, disk, network metrics
- [nvml-wrapper](https://github.com/Cldfire/nvml-wrapper) — NVIDIA GPU metrics

---

## Status

Active development. Currently in alpha alongside SeraphOS itself.

---

## Part of SeraphOS

SeraphOS is a privacy-focused Linux distribution built entirely in Rust, targeting a clean
and familiar desktop experience with GrapheneOS-level hardening as a long-term goal.
