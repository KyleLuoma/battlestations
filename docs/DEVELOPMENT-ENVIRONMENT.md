# Development Environment and Remote Integration Setup

**Status:** Setup plan with an initial target inventory; not a fully verified installation or deployment guide.  
**Audience:** The owner and future implementers.  
**Related:** [Project plan](./PROJECT-PLAN.md), [architecture](./ARCHITECTURE.md), [implementation backlog](./IMPLEMENTATION-BACKLOG.md).

## 1. Goal and current status

Develop and run fast tests on the existing x86/x86-64 WSL Linux environment, transfer a build to a Raspberry Pi 4 on the local network, and test the actual screen, MIDI devices, and eventually audio hardware on the Pi. Keep performance data and the last working build separate from experimental deployments.

The project now contains an early read-only TUI and example song cards; see the [README](../README.md). The release workflow below is still proposed, not fully verified. For the SSH inventory and unresolved hardware questions, see [target platform feasibility](./feasibility/target-platform.md).

**Current toolchain:** Rust is installed for WSL and natively on the Pi. The themed TUI snapshot was transferred with tar over SSH, built and tested offline on the Pi; a pseudo-terminal verified the theme and card expansion. Physical color rendering and the release workflow remain unverified; Pi `rsync` is absent and `/udata` has limited free space (about 645 MiB after the build). Cross-compilation with the image-matched Elk SDK remains an unverified alternative.

To try the staged development build on the Pi's local screen:

```sh
cd /udata/battlestations-build/tui-theme-NGRiBgfD
./target/debug/battlestations examples/set-themed.yaml
```

This is a development snapshot, not an automatically updated deployment or performance release. Use `examples/set.yaml` instead for the default terminal colors. The previous snapshot remains at `/udata/battlestations-build/tui-preview` for rollback. Use the README for navigation. The app does not send MIDI or audio.

## 2. Entities and connections

```text
  DEVELOPMENT COMPUTER                                  PHYSICAL TEST RIG
  Windows host
    |
    +-- VS Code + WSL extension
    |      |
    |   WSL Linux, x86/x86-64
    |   source + Cargo + tests
    |      |
    |      +--- SSH + rsync over trusted LAN ----------> Raspberry Pi 4
    |                                                   Elk image + Pi audio hat
    |                                                   |
    |                              display cable --------+----> 4:3 display
    |                              USB ------------------+----> computer keyboard/mouse
    |                              USB ------------------+----> MIDI controller*
    |                              MIDI OUT -------------+----> synth/keyboard MIDI IN*
    |                              MIDI IN <-------------+---- MIDI controller OUT*
    |                              USB ------------------+----> effects pedal* (research only)
    |                              audio in/out ---------+----> instrument/mixer* (later)
    |
    +-- network router/switch or trusted Wi-Fi ----------> Pi network connection

  * Illustrative paths, not verified connector or protocol compatibility.
```

SSH runs commands on the Pi; it does **not** make a remotely launched TUI appear on the Pi's local screen. Perform display acceptance with the app actually running in the terminal/session on the Pi display. The Windows computer is not in the live MIDI/audio signal path.

### Connection inventory

| Entity | Role | Initial connection / verification |
|---|---|---|
| Windows PC + WSL | Editor, Rust build/test host, deployment client | Existing WSL Linux workspace at `/home/kyle/battlestations`; confirm CPU architecture and available tools |
| Trusted LAN | Carries SSH and source/artifact transfer | Prefer wired Ethernet for a stable rehearsal bench; Wi-Fi is acceptable if reachable and reliable |
| Pi 4 + HiFiBerry DAC+ ADC | Target host, eventual MIDI/audio integration | Hat model confirmed by owner; verify image-specific detection, power, storage and network before testing |
| 4:3 display | Real live-view acceptance | Connect to a supported Pi video output; determine native resolution, orientation, obscured edges, and active terminal |
| Computer keyboard / optional mouse | Local recovery and performance navigation | Connect to Pi; verify they work at local login and in the eventual TUI |
| Novation FL Key 2 | Candidate MIDI navigation input | Verify exact model and MIDI/USB ports; connect one supported path at a time; identify the input endpoint |
| Roland RD-700 | Keyboard and possible MIDI input/output | Confirm actual ports and channel; use compatible MIDI connections, not an assumed USB capability |
| Microkorg S and FM-1 with Baudgirl firmware | Candidate external synths | Confirm physical ports, power, MIDI channels, and patch behavior before connecting; test one device at a time |
| Guitar and multi-effects pedal, described as Digitech RP-360X | Guitar audio chain and possible USB control | Verify make/model and port functions from the physical unit/manual. Preserve the existing working guitar chain; USB-specific investigation is separate |
| Mixer, powered speaker, headphones, or audio interface | Monitoring and optional future audio route | Start muted and turn up slowly; select suitable output/input levels and connectors from device manuals |

MIDI DIN is directional: source **OUT → IN** destination. If a single hardware output must reach multiple instruments, use a suitable MIDI THRU/splitter or independent interfaces; do not assume one port addresses every device or that a device's OUT acts as THRU. USB MIDI requires a compatible USB host and appropriate device support; USB and DIN MIDI are alternatives only after each device's ports are confirmed. Keep all instrument and speaker power/levels safe while connecting cables.

## 3. Before touching the rig

- [ ] Identify the exact Pi model, hat, storage medium, power supply, display adapter, and the installed Elk image/version; locate their official setup/recovery documentation.
- [ ] Record the intended target user account, hostname/IP, screen resolution, and how to regain local access if networking fails.
- [ ] Back up the current Pi image and any existing song, patch, or audio configuration by a method appropriate to that image. Do not reflash or upgrade the working performance image as part of this guide.
- [ ] Prefer a spare SD card or separate development image if the platform supports it. Label development versus performance media.
- [ ] Have a physical Pi keyboard and display available for first boot and recovery.
- [ ] Confirm the PC and Pi are on a trusted network where SSH connections are permitted. Do not expose SSH to the public internet.
- [ ] Keep audio outputs muted and MIDI output disconnected or disabled while doing initial OS and display checks.

## 4. Set up the WSL development host

Run these in the **WSL terminal**, not Windows PowerShell:

```sh
. "$HOME/.cargo/env"
cd /home/kyle/battlestations
uname -m
cat /etc/os-release
command -v git; command -v ssh; command -v rsync
command -v rustup; command -v cargo; command -v rustc
```

- [ ] Confirm `uname -m` is the actual host architecture, usually `x86_64`; do not confuse it with the Pi target architecture.
- [ ] Keep the source in the WSL Linux filesystem. Microsoft recommends this for Linux-side performance; the current `/home/kyle/battlestations` location already satisfies it.
- [ ] Open the folder with VS Code's WSL integration and use a WSL terminal/toolchain. Install or enable the WSL and Rust tooling extensions if needed.
- [ ] Install missing Git, OpenSSH client, `rsync`, a C compiler/linker, and standard build tools using the WSL distribution's documented package manager. Request elevated privileges only on this development machine as needed.
- [x] Install a Rust toolchain in WSL using the [official Rust installation instructions](https://www.rust-lang.org/tools/install/). On 2026-12-05 stable Rust 1.100.1, rustfmt and clippy were installed for this user; source `"$HOME/.cargo/env"` in each shell, as shell startup files were not modified. Prefer the project's pinned toolchain once `FOUND-01` defines one; do not assume WSL's Rust compiler can produce a compatible Pi binary without an appropriate target and linker.
- [ ] Verify `rustc --version`, `cargo --version`, and `rustup show`. Install formatting/lint components as directed by the future project toolchain.
- [ ] This folder is not currently a Git repository. If the owner chooses to initialize or clone a repository, do so deliberately and configure the remote; do not assume a repository/remote already exists.

After the Rust project exists, run from its workspace root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build
```

These are proposed baseline checks; `FOUND-01` should finalize and document the authoritative commands and any required native libraries. Host tests use fake MIDI adapters and fixtures where available; passing them does not establish that the Pi's MIDI or audio paths work.

## 5. Bring up and inspect the target

1. Connect the Pi, hat, display, keyboard, and network according to the actual hardware/image instructions. Boot the existing or dedicated development image without changing the boot configuration.
2. Log in locally using the image's documented account. Use the supported image-specific procedure to enable SSH **only if needed**. Do not assume a default username, password, package manager, systemd service, or writable root filesystem.
3. On the Pi, record:

   ```sh
   uname -m
   uname -a
   cat /etc/os-release
   id
   df -h
   command -v cargo; command -v rustc; command -v rsync
   ```

4. Record the Pi's LAN IP using an image-supported network command or the router's device list. If available, `hostname -I` or `ip addr` can help. Set a DHCP reservation in the router if convenient; do not hard-code an unverified address in project files.
5. From WSL, set these **example shell variables** to your actual values; they last only for the current terminal session:

   ```sh
   PI_USER='replace-with-pi-user'
   PI_HOST='replace-with-pi-ip-or-resolvable-hostname'
   ssh "$PI_USER@$PI_HOST"
   ```

   Verify the SSH host key fingerprint against the Pi locally or through the image's trusted administration procedure **before accepting it**. Exit the remote shell with `exit`.
6. Configure key-based login if the image supports it. On WSL, use an existing suitable SSH key or create a dedicated one with `ssh-keygen -t ed25519 -f ~/.ssh/battlestations_pi` (do not overwrite an existing key). Install its **public** key using the image's supported procedure; `ssh-copy-id -i ~/.ssh/battlestations_pi.pub "$PI_USER@$PI_HOST"` is one option only if both sides support it. Never copy the private key to the Pi.
7. Test `ssh -i ~/.ssh/battlestations_pi "$PI_USER@$PI_HOST"` and then, if using this key for the commands below, add a host entry in WSL's `~/.ssh/config` with the correct `HostName`, `User`, and `IdentityFile`. Replace `PI_HOST` with that alias and use the matching account in the commands below. Protect private keys and use a passphrase where practical.
8. Verify that remote login and normal use of the Pi's local display can coexist. An SSH terminal is good for logs and transfer, but is a different terminal from the physical display.

**Gate:** Record image version, `uname -m`, libc/ABI if applicable, SSH procedure, writable paths, free space, and what tools the target actually provides. If SSH, writable storage, native builds, or `rsync` are unsupported, stop and consult the image's documented SDK/deployment path; don't install or enable arbitrary services on the performance image.

## 6. Establish separate development and performance data

The observed Pi mounts `/home/mind` on `/`, while `/udata` is a separate filesystem owned by root. [Elk's filesystem documentation](https://elk-audio.github.io/elk-docs/html/embedded/working_with_elk_board.html#partition-layout) says files that must survive OS updates belong under `/udata`, not `/`. Do not use the home-directory paths in earlier versions of this plan for persistent data. Agree on and explicitly provision appropriately owned directories under `/udata` using the image's supported administration procedure; permissions and persistence across an update have not yet been tested on this specific image.

| Target path | Purpose |
|---|---|
| `/udata/battlestations-dev/source/` | Disposable development source copy; WSL is the source of truth |
| `/udata/battlestations-dev/candidates/` | Staged candidate binaries and checksums |
| `/udata/battlestations-dev/releases/` | Current and previous manually promoted binaries |
| `/udata/battlestations-data/` | User-owned song cards, rig settings, and set lists; never overwritten by source deployment |

Once an administrator has provisioned access to `/udata` for this project, create these on the **Pi** after checking they do not conflict with existing paths:

```sh
mkdir -p /udata/battlestations-dev/source /udata/battlestations-dev/candidates \
  /udata/battlestations-dev/releases /udata/battlestations-data
```

Back up real performance data separately before testing migrations. Use a copy of the user's data for experiments, and don't store credentials or personal data in the source tree. Establish the final config path and CLI flags when the application exists; none are assumed below.

## 7. Iteration loop: WSL → Pi → physical test

### A. Edit and test on WSL

- [ ] Make a small change and run the relevant local tests, followed by the baseline checks when available.
- [ ] Review what will be copied. Source deployment can include untracked files; never transfer secrets, private keys, personal song files, or unrelated files just because they are in the workspace.
- [ ] Identify the change/revision and record it along with build/toolchain versions. If Git has not been initialized, record a manual identifier and date.

### B. Transfer source to the Pi

This route requires `rsync` and SSH on **both** hosts, a writable target directory, and a native Pi build environment. Pi `rsync` was not on PATH at the latest check, so these steps cannot yet be used as written. One initial source transfer via tar over SSH and native TUI build succeeded; a repeatable deployment and release workflow still needs validation. Set `PI_USER`/`PI_HOST` as in section 5. From the project root in **WSL**, first preview:

```sh
rsync -avn --exclude='.git/' --exclude='target/' --exclude='.env' \
  --exclude='battlestations-data/' ./ \
  "$PI_USER@$PI_HOST:/udata/battlestations-dev/source/"
```

The exclusions are only examples, **not a complete privacy filter**. Inspect the preview and add explicit exclusions for every local-only or sensitive path. The destination must be the dedicated development source directory, not the data or release directory. Once reviewed, run the same command without `n`:

```sh
rsync -av --exclude='.git/' --exclude='target/' --exclude='.env' \
  --exclude='battlestations-data/' ./ \
  "$PI_USER@$PI_HOST:/udata/battlestations-dev/source/"
```

There is deliberately no `--delete`: files removed locally remain on the Pi and can affect a build. Before each build, inspect for stale files and remove only specifically identified obsolete development files after confirming their paths, or use a new empty per-revision source directory. Never point synchronization at user data. If `rsync` is unavailable, use the image-supported secure copy or SDK deployment procedure to a new dedicated directory instead; verify its contents before building.

### C. Build and stage the candidate on the Pi

After the Rust application exists and the image supports a native toolchain:

```sh
ssh "$PI_USER@$PI_HOST"
export RUSTUP_HOME=/udata/battlestations-build/rustup
export CARGO_HOME=/udata/battlestations-build/cargo
. "$CARGO_HOME/env"
cd /udata/battlestations-dev/source
cargo test --workspace
cargo build --release
```

The installed Pi toolchain is minimal (without rustfmt/clippy); the exports select its persistent `/udata` installation and are needed in each new shell. Rustup's environment script adds Cargo to PATH but does not set `RUSTUP_HOME`. The build/source directories must be provisioned separately as described above. If dependency downloads are needed, the Pi needs access to the configured registry or an approved offline/vendor workflow; a later live performance does not need internet. Native libraries and toolchain must match the installed image. If the build is unsupported, use section 8 instead of altering the image blindly.

Find the actual binary path from the project documentation. For the following example, **replace** `APP_NAME` with that binary's real filename; the example assumes Cargo's standard `target/release` output:

```sh
APP_NAME='replace-with-actual-binary-name'
cp "target/release/$APP_NAME" /udata/battlestations-dev/candidates/candidate
chmod u+x /udata/battlestations-dev/candidates/candidate
sha256sum /udata/battlestations-dev/candidates/candidate
```

Record the hash, source revision, target architecture, toolchain, image version, and test result together. Run the candidate with the application's eventual documented configuration/test flags. Do not claim a program-change or audio test is safe until that workflow is implemented and its behavior verified.

### D. Test on the physical Pi

- [ ] Log in on the Pi's **physical display and keyboard** and launch the staged candidate from that local terminal/session, using the documented app command and a test configuration. Confirm the application renders on the target display, not merely in the WSL SSH window.
- [ ] Navigate the sample set and pages by keyboard. Confirm readable text and safe-area settings at the real resolution and obstructed edges.
- [ ] Use SSH in parallel for non-interfering diagnostics. Avoid attaching a second terminal to or resizing the live TUI while measuring its layout.
- [ ] Run the appropriate MIDI checks in section 9 with the output disconnected or in an explicitly verified test mode first.
- [ ] Capture the result, failure details, candidate hash, device endpoints, and any recovery steps. Stop the candidate cleanly before replacing any release.

### E. Promote or roll back

Only after a candidate passes its intended test and is stopped, promote it from a **Pi shell**. These examples keep one previous binary; coordinate with anyone sharing the rig and avoid doing this during a performance:

```sh
cd /udata/battlestations-dev/releases
# If current exists, preserve it before replacing it:
test ! -f current || cp -p current previous
cp -p ../candidates/candidate current.new
mv -f current.new current
sha256sum current
```

Verify the hash matches the tested candidate, then start `/udata/battlestations-dev/releases/current` using the eventual documented config. If the new release fails, stop it and restore the previous one:

```sh
cd /udata/battlestations-dev/releases
test -f previous && cp -p previous current.new && mv -f current.new current
```

If `previous` does not exist, the command does not restore anything: use the known-good backup or performance image. Rollback of a binary does **not** undo configuration/data migrations or changes to the OS/audio service; restore those separately from verified backups. Keep the candidate and known-good version until the full rehearsal passes.

## 8. Alternative: cross-build on WSL

Use this if native Pi builds are unsupported or unacceptably slow, after identifying the image's actual architecture, libc/ABI, linker, sysroot, and SDK. The Pi 4 hardware alone does not establish whether the installed image is 32-bit or 64-bit. A Rust target component supplies Rust libraries, **not** a cross-linker, sysroot, or target versions of native dependencies.

1. From `DISC-01` and the image/SDK documentation, record the exact Rust target triple and target-compatible cross-toolchain/sysroot. Examples might include `aarch64-unknown-linux-gnu` or a 32-bit ARM target, but select neither based only on the Pi model.
2. Install the supported Rust target and SDK/cross-linker in WSL as documented by the target vendor; configure Cargo's target linker and any native dependency/`pkg-config` sysroot appropriately. Avoid accidentally linking WSL x86 libraries.
3. Once `FOUND-01` defines the actual configuration, build with `cargo build --release --target <verified-target-triple>`. Check the executable architecture and dynamic-library requirements with suitable tools such as `file` and `readelf`; compare them with the target image and SDK.
4. Transfer only the candidate binary to the Pi's `candidates/` directory using the approved secure copy mechanism, compare `sha256sum` on both hosts, and proceed from section 7D. Resolve missing loader, GLIBC symbol version, or library errors using an image-compatible toolchain/sysroot, not by replacing system libraries.

Record a verified, exact cross-build command and its toolchain versions in the feasibility note after it works. Native compilation of the initial TUI is verified, but cross-build is not. The [target inventory](./feasibility/target-platform.md) links to the SDK matching the currently observed Elk 1.4.0 image and records the remaining backup and hardware checks.

## 9. Hardware integration checklists

### Screen and local controls

- The initial 1.4.0 console test measured 170 columns by 48 rows; the owner saw corner markers fully at an inset of 6 columns and 3 rows per side. Treat `158x42` as a starting viewport, not a substitute for testing the full boundary, legibility, and final application layout. See the [target inventory](./feasibility/target-platform.md); recalibrate after any display or font change.
- [ ] Note physical resolution, terminal dimensions/font, orientation, and the blocked area on each edge. If `stty size` works in the Pi's local terminal, record rows/columns there; pixel and terminal-cell dimensions are different.
- [ ] Preview the safe area after the feature exists; check first/last rows, song title, cues, and navigation status are visible from normal playing position.
- [ ] Verify keyboard navigation and a local recovery/quit path. Add mouse testing when implemented.

### MIDI input and output

- [ ] Connect one verified device/path at a time and record cable direction, port/endpoint identity, device, and configured MIDI channel. Device names or port numbers may change after replug/reboot.
- [ ] Use only the target image's supported port-listing and MIDI diagnostics. If standard Linux tools are present, their output is informative but may not reflect a custom Elk service; do not assume ALSA tools or `/dev` names are the whole routing picture.
- [ ] Confirm the navigation controller's intended action appears once per press and does not trigger unexpected navigation; test disconnect/reconnect and keyboard fallback.
- [ ] With speakers muted and destination verified, deliberately test a known harmless Program Change using the eventual explicit test workflow. Confirm channel, program numbering/bank convention, and destination on the instrument. A MIDI note is not a Program Change; do not substitute one as proof.
- [ ] Check that an absent endpoint and send failure are clearly reported and do not freeze navigation. Reconnect and verify recovery per the implemented policy.
- [ ] For multiple synths, verify routing independently and make sure no other device receives unintended changes.
- [ ] Keep the RP-360X USB protocol investigation separate (`PEDAL-01`); do not send speculative USB commands.

### Audio and plugin routing — post-MVP

- [ ] Keep the existing guitar/synth-to-mixer signal path usable independently until the new route is proven.
- [ ] Consult the installed image and hat manuals for correct audio connectors, levels, clocking, input/output routing, and the supported control interface. Start with muted outputs and raise levels gradually.
- [ ] Verify the actual host/service and plugin formats in the image. Elk's published architecture describes Sushi as its audio engine/plugin host and mentions VST/LV2 and gRPC control; this does not prove a specific image has them installed or exposes them to this application.
- [ ] Test one input → host → output route or one generator → output route at a time. Record actual latency, glitches, CPU load, and recovery after service/device failure before attempting song-triggered changes.

## 10. Troubleshooting and recovery

| Symptom | First checks |
|---|---|
| SSH cannot connect | Pi powered and locally usable; correct IP/user; same trusted LAN; SSH enabled by supported procedure; firewall/routing. Verify host key changes out of band. |
| Transfer fails | SSH login, target writable directory/free space, `rsync` installed on both sides, correct alias/user; do not retry into a data directory. |
| Pi build fails | Rust version, architecture, toolchain/linker, native dependencies, storage and registry access; consult the image SDK before installing packages. |
| Binary won't start | `uname -m`, executable permissions, binary architecture, loader/libc and shared-library compatibility, target logs. |
| TUI appears only on PC | It was launched in the SSH terminal. Launch in the Pi's local display session and verify its terminal size. |
| No MIDI or wrong instrument responds | Physical cable direction, source/destination endpoint, channel, port identity and supported service routing; isolate one device, disable output until corrected. |
| Audio silent, distorted, or unstable | Mute first; verify levels/cabling, routing, service/host and plugin compatibility, then inspect target-specific diagnostics. Preserve the known-working external signal chain. |
| New build or config breaks rehearsal | Stop it, restore known-good binary and separately restore backed-up config if necessary; revert to the separate performance image when appropriate. |

## 11. Setup completion and handoff

- [ ] WSL host tools and local checks are documented and work once the project exists.
- [ ] Pi image, architecture, display, SSH login, writable paths, and recovery method are recorded with their verification date.
- [ ] One source or cross-build deployment has been tested end-to-end with a candidate checksum and known-good rollback.
- [ ] Actual local-screen behavior and at least one supported MIDI input/output path have been verified with a harmless test.
- [ ] Experimental source/binaries and real performance data are separate; backups have been tested.
- [ ] Target-specific observations, limitations, exact commands, and open issues are written into `docs/feasibility/target-platform.md` under `DISC-01`; don't include passwords, private keys, or sensitive network details.

**References:** [Elk OS architecture](https://www.elk.audio/architecture) · [Elk documentation](https://elk-audio.github.io/elk-docs/html/index.html) · [Microsoft WSL filesystem guidance](https://learn.microsoft.com/en-us/windows/wsl/filesystems) · [Rust installation](https://www.rust-lang.org/tools/install/).

