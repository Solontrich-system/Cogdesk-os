# Cogdesk System Utilities v0.9

## Device Monitor
- CPU model and logical processor count from `/proc/cpuinfo`.
- 1/5/15 minute load averages from `/proc/loadavg`. These are runnable-task/load pressure values, not CPU utilization percentages.
- RAM and swap totals/free values from `/proc/meminfo`.
- Visible network interface names from `/proc/net/dev`.
- Press `r` to trigger a fresh screen snapshot. No background polling is performed.

## Battery Centre
- Reads the first exposed power supply whose `type` is `Battery` under `/sys/class/power_supply`.
- Reads capacity, status, temperature, voltage, health and technology where available.
- Temperature uses the common Linux power-supply `temp` convention of tenths of a degree Celsius; voltage uses microvolts.
- Android vendors may omit or restrict these files. Missing values display as `Not exposed`.

## Navigation
- `8`: Device Monitor
- `9`: Battery Centre
- `Tab` / `Shift+Tab`: cycle through all nine screens
- Launcher: select Device Monitor or Battery Centre and press Enter
- `r`: refresh diagnostics on either new screen

All data is host/Android information, not CogFS virtual storage. The utilities are read-only and add no third-party dependencies.
