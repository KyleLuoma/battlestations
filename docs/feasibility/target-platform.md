# Target Platform Feasibility

**Status:** Initial inventory; `DISC-01` remains open.  
**Observed:** 2026-12-04 via noninteractive SSH from WSL, before and after the image change. These are snapshots, not assurances of future hardware or service state.  
**Owner confirmation:** The attached audio hat is a HiFiBerry DAC+ ADC; physical identification was supplied by the owner, not independently verified over SSH.  
**Related:** [development environment plan](../DEVELOPMENT-ENVIRONMENT.md), [implementation backlog](../IMPLEMENTATION-BACKLOG.md).

## New image: 1.4.0

The owner installed a newer image. A subsequent SSH inventory found:

- Elk 1.4.0 (Wrynose), kernel `6.18.33-v8`, `aarch64`, glibc 2.43, GCC 15.3.0 and Sushi 1.4.0. `rsync` was not found on the inspected PATH.
- **Rust toolchains, 2026-12-05:** installed stable Rust/Cargo 1.100.1 on WSL (`x86_64-unknown-linux-gnu`, with rustfmt/clippy) and on the Pi (`aarch64-unknown-linux-gnu`, minimal profile). Minimal Cargo projects built and ran offline on both; WSL formatting and clippy checks passed. The Pi installation is under `/udata/battlestations-build/{rustup,cargo}`; activate it with the exports in the [setup guide](../DEVELOPMENT-ENVIRONMENT.md#c-build-and-stage-the-candidate-on-the-pi). Shell startup files were not modified. The Pi had approximately 1.3 GiB free on `/udata` after installation and the small build; future dependency and space needs remain unverified.
- **Initial TUI build, 2026-12-05:** selected source and example files were transferred with tar over SSH to `/udata/battlestations-build/tui-preview`, then the application and its seven tests built and passed natively. A `170x48` Linux pseudo-terminal test verified startup, song/page navigation and exit. Physical-screen usability and a repeatable release deployment remain unverified. About 997 MiB remained on `/udata` after the build.
- `/tmp/audio_hat` reports `hifi-berry`, matching the owner's HiFiBerry DAC+ ADC identification. `/dev/audio_evl` exists and the driver-loading one-shot service reports successful exit.
- **Analog output tested:** Sushi 1.4.0 ran temporarily with the RASPA frontend, the included MDA JX10 VST3 synth and a low-gain internal processor; three short note sequences were sent via local OSC. The owner confirmed hearing the notes through both mixer channels. Sushi exited normally, and the temporary configuration was removed. This establishes a basic output path, not measured output levels, latency, reliability, or audio input.
- The 29.8 GiB card has `p2` mounted at `/`, followed by `p3` and then `p4` mounted at `/udata`. `/` has about 497 MiB free; `/udata` has about 1.8 GiB free. Approximately 22.5 GiB follows `p4` unallocated. The root partition cannot be extended into it without moving other partitions; growing `/udata` would provide build/data headroom while preserving the existing root layout.
- The `mind` account could not use `sudo -n`; `resize2fs`, `growpart` and `parted` were not found on PATH. The owner's `sudo sfdisk --dump` confirmed a DOS partition table and that `p4` starts at sector 11071488. No partition or filesystem changes were made; the owner chose to defer the resize. Confirm recovery and obtain authorized administrator access and a compatible resize tool before attempting it later.
- The connected `mio` raw MIDI endpoint now enumerates as `hw:2,0,0`, illustrating why device numbers must not be hard-coded.
- **Display:** HDMI-A-1 is connected; framebuffer virtual size is `1360x768` and the local console is `48` rows by `170` columns. The owner reports a flat LCD in a Macintosh Classic case, approximately 1 cm obscured around the edges with curved corners, and no apparent stretching. A temporary corner-marker test on the local console found marker `3` was the smallest fully visible at all four corners. This suggests an initial conservative inset of **3 rows and 6 columns on each side** (about `42x158` usable terminal cells); verify legibility and the entire boundary with real application content. A different font, resolution, screen mode, or terminal size requires recalibration.
- **Preview:** The owner ran a representative, noninteractive performance-screen mockup on the Pi and confirmed that the entire border was visible. The text was a little small but acceptable for now. This was not a test of the actual application; validate its real layout and readability from playing position.

The earlier 1.0.0 observations below are retained for comparison and **do not describe the currently running image**.

## Earlier 1.0.0 observations

| Area | Observation | Implication |
|---|---|---|
| Remote access | SSH login to `mind@10.0.0.56` succeeded with batch mode and strict host-key checking | A WSL-to-Pi control path works now; address and host key can change |
| Host | Raspberry Pi 4 Model B Rev 1.5; `uname -m` is `aarch64`; 64-bit userspace | Build for the observed 64-bit ARM environment, not WSL x86-64 |
| OS | `/etc/os-release`: Elk Poky/Yocto distribution 1.0.0, `kirkstone`; kernel `5.15.78-v8`; glibc `2.35` | Match the target's ABI and image; `1.0.0` is the installed image version, not the latest release |
| WSL tools | `x86_64`; `ssh`, `rsync`, and `gcc` found; `rustc`, `cargo`, and `rustup` not found on the inspected PATH | Install Rust in WSL as a separate approved setup step before attempting a Rust build |
| Pi tools | GCC 11.3.0, `make`, Git, `opkg`, ALSA tools and `sushi` present; `rustc`, `cargo`, `rustup`, and `rsync` not found on PATH | Neither planned Rust native build nor rsync deployment is ready; avoid installing into the image without a decision |
| SSH transfer | `/usr/libexec/sftp-server` exists | SFTP-based transfer is a candidate; actual transfer and server configuration have not been tested |
| Storage | 29.8 GiB `mmcblk0`: `p2` mounted at `/` (ext4, 2.5 GiB filesystem, 997 MiB free), `p3` follows `p2`, and `p4` mounted at `/udata` (ext4, 1.9 GiB filesystem, 1.8 GiB free). Approximately 22.5 GiB of unallocated sectors follow `p4` | `/home/mind` is on `/`, not `/udata`. Root cannot grow into the trailing free space without relocating intervening partitions. `p4` is the candidate for expansion; no changes were made |
| Sushi | `sushi --version` reports 1.1.0, with VST2/VST3/LV2, RASPA and RPC control build options; `sushi.service` disabled and inactive; no Sushi process observed | Binary capabilities do not prove an active host, usable plugins, working audio or reachable RPC |
| Audio driver | `/dev/audio_evl` exists; `load-drivers.service` shows its one-shot command exited successfully and is now inactive | Device-node existence and a successful service exit do not prove the physical hat or audio routing works |
| Hat detection | Owner identifies the hat as HiFiBerry DAC+ ADC. `/tmp/audio_hat` absent; no device-tree HAT product/vendor fields observed; ALSA lists the USB MIDI interface and HDMI devices but no named hat audio card | The current Pi image's detection and functional audio I/O remain **unverified**. Elk's custom audio path need not appear as an ALSA sound card |
| MIDI | `amidi -l` reports `mio MIDI 1` input/output, `hw:0,0,0`; `aconnect -l` reports an iConnectivity `mio` client; the login account can read/write the raw-MIDI and sequencer nodes | Discovery and filesystem permissions only; cable destination, data, channel, navigation and Program Change behavior have not been tested. Numbers are ephemeral |
| Display/input | HDMI-A-1 reports connected; framebuffer virtual size reports `1360,768`; a USB keyboard is enumerated | Physical monitor size/aspect ratio, current displayed mode, terminal dimensions and legibility are not verified; `1360x768` must not be interpreted as proof of the physical screen |

No packages were installed, services deliberately started/stopped, MIDI messages sent, files copied, or OS updates performed. `aconnect -l` may have caused automatic kernel module loading: the sequencer was not visible in the earlier `/proc` check but was available afterward. Its initial absence is therefore not evidence of permanent unavailability.

## Earlier recommendation and current status

The owner has since installed and booted 1.4.0. The checklist below is retained as a record of the original evaluation plan; media provenance, backup and rollback have not been independently confirmed.

The prior recommendation was to evaluate an update because Elk 1.0.0 was installed while the official [Elk Pi release page](https://github.com/elk-audio/elk-pi/releases/tag/1.4.0) listed 1.4.0. Yocto's [release index](https://docs.yoctoproject.org/releases.html) lists Kirkstone under outdated releases. These facts do not establish which security fixes were backported into the old image.

The [Elk Raspberry Pi setup guide](https://elk-audio.github.io/elk-docs/html/intro/getting_started_with_raspberry.html) lists the HiFiBerry DAC+ ADC as supported; 1.4.0 now reports `hifi-berry`, and basic stereo output has been heard through the mixer. Input and sustained performance remain untested. Although the release offers both a fresh image and a software-update artifact, a supported direct upgrade path from 1.0.0, preservation of data, and rollback have not been established.

Suggested owner checklist:

1. [x] Identify the hat: the owner confirms HiFiBerry DAC+ ADC. The Elk Raspberry Pi setup guide lists this model as supported.
2. [ ] Back up the current card and all user data; verify the backup and retain the original card unchanged. Note working networking, audio routing, and MIDI setup.
3. [ ] Obtain a spare compatible SD card (the [Raspberry Pi setup guide](https://elk-audio.github.io/elk-docs/html/intro/getting_started_with_raspberry.html) specifies at least 8 GB), and independently verify the selected image and download integrity using the release's published digest where available.
4. [ ] Follow the vendor's instructions to flash **the spare card**, carefully selecting the correct device. Boot it with local keyboard/display and a recovery path. Do not copy production data or secrets to it by default.
5. [ ] Verify secure SSH, hat detection and low-level audio operation, MIDI discovery and deliberate I/O, screen, Sushi and service behavior. Confirm real-time audio stability and existing plugin/config compatibility before calling it a replacement.
6. [ ] Record the outcome and select the image and matching SDK for the project. If unsupported or a test fails, boot the original card and keep investigating. No in-place update without separate approval and a documented compatible path.

Keep the current Pi on a trusted network; avoid public SSH exposure and follow the image owner's security procedures. Image detection is not proof of working audio or a verified security posture.

## Deployment decision pending

- **Current-image candidate:** Elk publishes a [matching 1.4.0 cross-compiling SDK](https://github.com/elk-audio/elkpi-sdk/releases/tag/1.4.0) for C/C++ and the 64-bit Pi image. Assess its linker/sysroot with a Rust target in WSL; its existence does not prove a Rust application will compile or run.
- Native Rust builds now work for the initial TUI and its tests on the Pi. Repeatable deployment, release builds and future dependency/storage requirements remain unverified; monitor the limited `/udata` space.
- [Elk's filesystem documentation](https://elk-audio.github.io/elk-docs/html/embedded/working_with_elk_board.html#partition-layout) describes redundant root filesystems and says persistent user data belongs on `/udata`, not `/`. The observed layout is consistent with that scheme, but the purpose of each partition on this particular image has not been independently proven. Preserve the layout and its update/recovery mechanism.
- As a separate approved storage operation, investigate expanding `/udata` into the adjacent free space rather than moving partitions to grow `/`. `resize2fs`, `growpart` and `parted` were not found on the target PATH; availability of a compatible offline tool and the vendor's supported procedure are unverified. Any partition change requires a tested full-card backup, verified recovery path, and explicit approval. Do not resize or install tools based on this note alone.
- After the Rust project/toolchain and compatible SDK exist, perform a minimal host build, cross-build, secure candidate transfer, checksum comparison, launch and rollback test. No build, copy, or remote application launch has yet been demonstrated.

## Reproducible inspection

Run on the Pi via an authenticated SSH session; these commands enumerate status and should not send MIDI or produce audio. Opening the sequencer with `aconnect` can load kernel modules.

```sh
uname -a
cat /etc/os-release
getconf GNU_LIBC_VERSION
command -v cargo; command -v rustc; command -v rsync
df -h / "$HOME"
sushi --version
systemctl is-active sushi.service
systemctl is-enabled sushi.service
amidi -l
aconnect -l
aplay -l
test ! -r /tmp/audio_hat || cat /tmp/audio_hat
ls -l /dev/audio_evl
```

Port listing does not validate MIDI delivery, and `aplay -l` is not a comprehensive Elk/RASPA hardware probe. The latest Elk board guide describes `/tmp/audio_hat` for newer image versions; its absence on 1.0.0 is inconclusive.

## Remaining work to close DISC-01

- [x] Identify the hat and check the published supported hardware list: owner-confirmed HiFiBerry DAC+ ADC is listed.
- [x] Verify image-specific hat detection: 1.4.0 reports `hifi-berry`.
- [x] Test basic analog audio output through both mixer channels at safe levels.
- [ ] Test analog audio input, sustained audio performance and recovery with safe levels.
- [ ] Record 1.4.0 media provenance, tested backup/rollback and supported update path.
- [x] Record the framebuffer size, local terminal dimensions and a first conservative corner-based safe-area estimate with the owner.
- [ ] Verify the physical screen dimensions/aspect ratio and performer-position readability with actual application content; confirm the local controls work in the application.
- [ ] Identify the `mio` cable destinations, test input and deliberate safe Program Change, disconnect/reconnect, channel/program/bank numbering and device permissions.
- [x] Install WSL and Pi Rust toolchains and exercise a minimal native build on each.
- [x] Build and test the initial application with the native-build alternative.
- [ ] Validate a repeatable deployment workflow and any cross-build SDK if needed.
- [ ] Test secure artifact transfer and a real target binary; record exact commands, tool versions, libraries and checksums.
- [ ] Evaluate Sushi startup, available configuration, plugins and control interface **without disrupting a working audio path**; validate target performance.
- [ ] Compare MIDI adapter candidates with target evidence, then resolve selection/event/failure behavior under `DISC-02`.

