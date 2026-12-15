# Cogdesk OS v1.0 — Network Centre & Process Manager

## Network Centre
Reads `/proc/net/dev` for cumulative receive/transmit byte counters and `/sys/class/net/<interface>/operstate` and `address` when available. These counters are totals since the kernel counters were reset, not instantaneous speeds. Press `r` to refresh the view. Android permissions and device configuration may hide details.

## Process Manager
Scans numeric `/proc` entries and reads each accessible `status` and `cmdline`. The list is bounded to 100 visible records and sorted by resident memory. Android commonly restricts visibility of other applications' processes. The screen is strictly read-only: it does not signal or terminate processes.

## Navigation
- `0`: Network Centre
- `x`: Process Manager
- `r`: refresh diagnostics while on information/monitor pages
- `Tab` / `Shift+Tab`: cycle through all 11 screens

## Compatibility
No new Cargo dependencies are introduced. The feature uses Rust standard library file access and gracefully omits fields unavailable on the host. Host metrics describe the Android/Linux host, not CogFS virtual storage.
