# How the numbers were measured

The table is in the [README](../README.md#performance). One PC: Intel i9-13900, 64 GB RAM, Samsung 990
PRO NVMe, Windows 11 (build 26200), with real-time antivirus scanning on, which slows every program
down. File system caches were warm.

- **Index**: Arke's search service reading the NTFS master file table, in a fresh profile; Everything
  1.4.1 Lite with its service, file size and date modified indexed (the defaults), after deleting its
  database. Arke's numbers come from `arke --bench index`, Everything's from its debug log; memory is
  the working set once indexing finished.
- **Search**: each program started in `C:\` and searched for the same file name; the timer starts when
  typing starts. File Explorer and Files rely on Windows Search for indexed folders and scan the disk
  elsewhere. The file was outside the folders Windows Search indexes; inside them, File Explorer finds
  files much faster.
- **Folder**: a folder of 100,000 generated files (`cargo run -p genfiles -- 100000`), opened from a
  cold start of each program; median of three runs after a warm-up, timed until the window stopped
  changing. File Pilot (free beta) is only in this test: it has no whole-disk search yet.
- **Recycle Bin**: the same folder (20,000 files in 20 folders, 2.48 GB) sent to the Recycle Bin from
  each program in one take, timed from Delete until the folder left the list. Arke uses its fast
  Recycle Bin (on by default for local drives); both restore from the Windows Recycle Bin as usual.

Your numbers will differ. Arke logs its own timings in `%LOCALAPPDATA%\Arke\arke.log`, and
`arke --bench index` measures the index on your machine.

## Arke 0.12.3 vs Arke+ 0.13.0-rc.5

The performance figures at the top of the README are the upstream developer's measurements
described in the [窓の杜 review](https://forest.watch.impress.co.jp/docs/review/2163895.html). The
following is a separate local A/B check, measured on 2026-12-12; it does not replace those results.

This local A/B check used the official upstream `v0.12.3` portable executable and the Arke+ `v0.13.0-rc.5`
portable executable. Both files matched the SHA-256 checksums published beside them. The host was
an Intel Core i5-10400 on Windows build 26300, with fixed `C:` and `D:` drives. Its RAM and drive
model were not available to the measurement process. This is a different machine from the i9-13900
system above.

The same 100,000-entry folder was used for both builds. Its names and one-folder-in-ten layout came
from Arke's benchmark generator. Results below are medians after a warm-up run, with the builds
interleaved. These compare the two complete releases, not the isolated cost of Arke+'s added
features.

| Measurement | Upstream 0.12.3 | Arke+ RC5 | Difference |
| --- | ---: | ---: | ---: |
| Window startup until the first listing is ready, 3 measured runs | 490.5 ms | 456.4 ms | about 7% shorter on Arke+ |
| Headless enumerate and sort of 100,000 entries, 5 runs | 107.4 ms | 105.8 ms | about 1.5% shorter on Arke+ |
| Peak working set during the headless list run | 39.7 MB | 40.7 MB | about 2.4% higher on Arke+ |
| Index the fixed local drives, 2,478,000 entries, 3 runs | 60.9 s (43.2–108.9) | 36.0 s (33.6–39.0) | median about 41% shorter on Arke+; noisy |
| Scroll frame interval, p95, 3 runs | 16.88 ms | 16.87 ms | effectively tied; no frames over 33 ms |
| Visible row-build time, median of run averages | 0.10 ms (p95 0.29 ms) | 0.13 ms (p95 0.37 ms) | 0.03 ms higher on Arke+ |

The index service was **not installed** on this host, so both binaries walked directories on `C:` and
`D:`. This is not the NTFS master-file-table (MFT) measurement in the table above, where the search
service was installed and about four million entries took about 10 seconds. The local index result
has high run-to-run variance and should be treated as an indication, not a stable 41% guarantee. To
use the MFT-backed index, enable **Settings › Search › Live updates** and approve installation of the
optional search service.

The 20,000-file Recycle Bin test and the search comparison from the upstream performance table were
not repeated in this local check. The local folder-open measurement also uses the benchmark's
100,000-entry generator, not the separate dataset used for the upstream headline result.

For scrolling, each executable ran `--bench scroll` three times on that same generated folder. The
benchmark moves through the virtualized list in 40-row steps, recording 2,500 frame intervals and
7,500 row-build samples per run. Both versions had a 16.67 ms median frame interval and no frames
over 33 ms in every run. The Arke+ release showed a slightly higher row-build time (medians across
the three run-level averages and p95 values shown above), without a measurable frame-interval change.
The generated entries had no assigned tags and did not live under configured cloud roots, so this
does not measure rendering a folder with many visible tag or cloud badges.

### Where more speed may come from

The current index walker uses a depth-first work stack to keep reads close together on disk; the
code records a cold HDD improvement from 28 seconds to 18 seconds for 36,000 folders on ext4
([`crates/core/src/index/build.rs`](../crates/core/src/index/build.rs)). The optional MFT-backed
service remains the largest practical lever for whole-drive indexing when it is not installed.

The scroll measurement shows no visible frame-rate regression on an ordinary folder. Row-build time
is measurable but remains below half a millisecond at p95, and it was slightly higher in Arke+.
Caching tag or cloud-provider lookups could reduce that cost, but the current measurement does not
show a user-visible slowdown or prove that caching would help. A useful next profile would use a
tag-heavy folder and configured cloud roots, then compare before and after the lookup changes.
