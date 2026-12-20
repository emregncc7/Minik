<p align="right"><strong>EN</strong> &nbsp;/&nbsp; <a href="README.tr.md" lang="tr">TR</a></p>

![Minik — five pixel friends watching the evening sky](docs/minik.svg)

<h3 align="center">Five little faces. Seven live readings. One corner of your taskbar.</h3>

<p align="center">
  <a href="https://github.com/emregncc7/Minik/releases/latest/download/Minik.exe"><strong>↓ Download Minik.exe</strong></a>
  &nbsp; · &nbsp; Windows 11 x64 &nbsp; · &nbsp; 21 KiB &nbsp; · &nbsp; <a href="LICENSE">MIT</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/dark.png">
    <img src="docs/light.png" alt="Taskbar preview with CPU, RAM, GPU, SSD and HDD percentages and two network speeds" width="720">
  </picture>
</p>

Run **Minik.exe**. The panel sits on the left of your primary taskbar and follows the Windows light or dark theme. There's no installer, admin prompt, background service or automatic startup. Clicks pass through to the taskbar underneath.

> [!TIP]
> Look for the mint cat under **^** by the clock. **Left-click** to hide or show the panel. **Right-click → Çıkış** to quit. The tray menu is in Turkish. If you launch a second copy, choose **Hayır** to keep the first one running.

### Meet the crew

| 🐱 Cat | 🐰 Bunny | 🐻 Bear | 🐥 Chick | 🐸 Frog | ↓ Mint · ↑ Lilac |
| :---: | :---: | :---: | :---: | :---: | :---: |
| CPU busy | RAM used | Busiest GPU engine | SSD busy | HDD busy | Download · Upload |

Minik needs **502 × 36 logical pixels** of space, with a 16-pixel left margin. Centered Start works best. Left-aligned icons or Widgets may overlap the panel.

### When the lights go out

![Five sleeping pixel pets under a crescent moon](docs/goodnight.svg)

- **At your desk** · Updates every 2 seconds. Three quiet samples in a row switch it to 4 seconds. A busy sample switches it back.
- **In a game or fullscreen video** · Once the foreground window covers the primary display, Minik hides and stops sampling. Windows focus and resize events wake it up, including when you exit fullscreen in the same window. If event registration fails, Minik checks the window every 4 seconds without sampling hardware.
- **Hidden from the tray** · The timer stops completely. The tray cat stays available. After waking, counters that need two samples briefly show `--`.

### What it used on one PC

**Minik 1.3.0** · Windows 11 x64 · Ryzen 5 5600, 12 logical processors · Radeon RX 6600

| State | Time | Avg. CPU | Private working set | Total working set | Writes |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Desktop, no test load | 64 s | 0.0366% | 1.18 MiB | 10.83 MiB | 0 B |
| CPU load from a separate process | 24 s | 0.0597% | 1.16 MiB | 10.86 MiB | 0 B |
| Hidden from tray | 64 s | 0.0000% | 1.16 MiB | 10.86 MiB | 0 B |
| Foreground fullscreen window | 64 s | 0.0000% | 1.16 MiB | 10.89 MiB | 0 B |
| Back from fullscreen | 16 s | 0.0570% | 1.16 MiB | 10.89 MiB | 0 B |

During both 64-second pauses, neither process CPU time nor the cycle counter advanced. The panel reappeared about **41 ms** after the test window shrank. This was a fullscreen window test. Game FPS and anti-cheat compatibility were not tested.

<details>
<summary><strong>How to read the measurements</strong></summary>

The figures are averages from one run, sampled about once a second after startup. CPU is normalized across all logical processors. Private resident pages are part of the total working set. Time spent asleep still leaves memory resident. Zero means no increase observed during that interval. Results vary with drivers, workload and the desktop.

Writes are process I/O counters. Windows and other processes can still write to disk. Minik queries device counters without logging samples, reading file contents or contacting a server. To measure it yourself, run `.\tools\measure.ps1 -Seconds 64` in 64-bit PowerShell while Minik is running.

</details>

<details>
<summary><strong>Counter details and sleep thresholds</strong></summary>

- A quiet sample requires CPU and available GPU usage ≤ 15%, each available disk ≤ 10%, and combined network traffic ≤ 256,000 B/s. RAM occupancy alone never keeps the panel busy. Windows may coalesce timer events by up to 250 ms.
- CPU uses `GetSystemTimes`. RAM is the physical memory load. GPU is the busiest readable engine across adapters. Driver support for [D3DKMTQueryStatistics](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtquerystatistics) varies.
- Disk percentages show busy time on the first detected SSD and HDD. Network rates include LAN traffic on active physical adapters, with decimal KB/s and MB/s. A missing reading appears as `--`.

</details>

### Build a copy

Use Rust with the x64 MSVC toolchain, Visual Studio C++ build tools and a Windows SDK. Minik calls Win32 directly and uses no external crates.

```powershell
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo test --offline
cargo build --release --offline
```

The binary lands in `target\release\Minik.exe`. To run the nine live checks, start Minik with the panel visible and run `cargo test --offline -- --ignored --test-threads=1`. One check briefly moves the panel behind the taskbar.

<p align="center">✦ &nbsp; <a href="https://github.com/emregncc7/Minik/releases">Releases</a> &nbsp; · &nbsp; <a href="LICENSE">MIT License</a> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; ✦</p>
