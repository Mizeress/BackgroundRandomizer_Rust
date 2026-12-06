# Desktop Background Randomizer
This project is a tool to periodically randomize your desktop wallpaper! Personally, I find picking and using one wallpaper to be a difficult choice, and often a little boring. I like my wallpaper to be randomized periodically. So, I wrote a Java application to handle this for me. However, that application was innefficient and was constantly running the JVM on my machine. So, I decided to rewrite it in Rust.

This Rust rewrite will compile to low level binaries and boast a far more efficient architecture. 

Initially this project is going to target Windows, but I have plans to generalize to other OSes later.

The app will consist of the following elements:
- [Background Randomizer](#background-randomizer)
- [Watchdog/Scheduler](#watchdogscheduler)
- [Config Parser](#config-parser)
- [Config Manager](#config-manager)

## Background Randomizer
**Package:** `random-bg`

The Background Randomizer is a binary triggered on a schedule by the OS. When called, itt will read the active config, select a random image according to the rules specified, apply it as the desktop wallpaper, and exit. 

## Watchdog/Scheduler
**Package:** `TBD`

A lightweight background daemon that hooks into native OS file-system events to watch for changes to the configuration file. When a valid update is detected, it automatically creates or updates the native OS scheduled task (e.g., Windows Task Scheduler or `systemd` user timers) to run `random-bg` at the configured interval.

## Config Parser
**Package:** `TBD`

A shared internal library that serves as the single source of truth for configuration handling. It provides cross-platform config path resolution, default file generation, and strongly-typed TOML parsing and validation for the other binaries in the workspace.

## Config Manager
**Package:** `TBD`

The Config Manager is a convenience tool to handle updating the config file safely and easily through a UI. 