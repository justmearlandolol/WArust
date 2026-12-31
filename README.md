# WArust

WArust is a small native Linux desktop shell that opens the **official
WhatsApp Web** website (`https://web.whatsapp.com/`) in a dedicated GTK4 window
backed by the system WebKitGTK engine.

It exists for one reason: running WhatsApp Web inside a full Firefox session
carries the overhead of a general-purpose browser. WArust gives the same website
its own minimal window, with a persistent session so the QR code does not have
to be scanned on every launch.

> **WArust is an unofficial desktop wrapper for WhatsApp Web and is not
> affiliated with or endorsed by WhatsApp or Meta.** WhatsApp, WhatsApp Web and
> the WhatsApp logo are trademarks of Meta Platforms, Inc. Use it at your own
> discretion; WhatsApp's own terms of service still apply.

---

## What WArust is, and what it is not

**It is:**

- A native GTK4 + WebKitGTK 6.0 window that loads the real WhatsApp Web page.
- A thin shell: one window, one web view, no extra browser tabs.
- Session-persistent: cookies and site storage live in a private per-user
  directory, so the linked device survives a restart while WhatsApp allows it.
- A normal Debian package that uses the WebKitGTK libraries already installed on
  your system. No bundled browser, no Electron, no Node.js, no Python runtime, no
  remote backend.

**It is not:**

- A WhatsApp client, API client, protocol implementation, scraper or bot.
- A clone with its own login system — linking happens exactly as on the website.
- A promise of lower memory usage. See [Benchmark](#firefox-vs-warust-benchmark)
  for how to measure it yourself; no numbers are claimed here.
- A way around WhatsApp's limitations. Whatever WhatsApp Web cannot do in
  WebKitGTK, WArust cannot do either.

All application code lives in a single file, [`src/main.rs`](src/main.rs).

---

## Supported systems

| Item | Supported |
| --- | --- |
| Architecture | `amd64` (x86_64) |
| Package | Debian `.deb` |
| Distributions | Linux Mint 22+, Ubuntu 24.04+, Debian 13+ (any distribution with GTK ≥ 4.10 and WebKitGTK 6.0) |
| Display server | Wayland or X11 |

The minimum requirement is **GTK 4.10** and **WebKitGTK 6.0** (API version
`webkitgtk-6.0`, package `libwebkitgtk-6.0-4`). This is a property of the GTK4
WebKitGTK bindings, not an arbitrary choice: the `webkit6` Rust bindings are
written against GTK4 and require GTK 4.10 or newer to compile. Systems that only
ship GTK 4.6 (Ubuntu 22.04, Linux Mint 21) are therefore **not** supported — use
a newer release or build against WebKitGTK 4.1 with a different binding crate.

WArust does not support ARM, and does not ship a Flatpak or AppImage.

### Runtime dependencies

The binary links against the system libraries; the `.deb` declares them
automatically with `dpkg-shlibdeps` when CI packages it. In practice:

```
libgtk-4-1 (>= 4.10), libwebkitgtk-6.0-4, libjavascriptcoregtk-6.0-1,
libsoup-3.0-0, libglib2.0-0, libc6
```

No system library is bundled inside the package; APT installs them.

---

## Install, run, uninstall

```bash
# Install the .deb (see below for where to get it)
sudo apt install ./warust_0.1.0_amd64.deb

# Run it from the application menu ("WArust") or from a terminal
warust
```

Uninstall the application:

```bash
sudo apt remove warust
```

Removing the package deletes only `/usr/bin/warust`, the desktop entry and the
icons. **Your session data is left untouched**, so reinstalling keeps the device
linked. Delete the data manually if you want it gone — see below.

---

## Session data: where it lives, and how to clear it

WArust uses WebKit's persistent (non-ephemeral) network session with
application-specific directories:

| Path | Contents |
| --- | --- |
| `~/.local/share/warust/webkit/` | Cookies, local storage, IndexedDB, service workers — i.e. the linked device session |
| `~/.cache/warust/webkit/` | WebKit caches |
| `~/.config/warust/window.conf` | Last window size and maximised state (no personal data) |

`XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_CONFIG_HOME` are respected if you set
them. The data and cache directories are created with `0700` permissions so only
your user can read them.

WArust never copies WhatsApp credentials into its own file format, never prints
cookies, QR payloads, tokens or message contents to the terminal, and never
uploads this data anywhere.

### Clearing the session

Use the menu → **Clear Session Data…**. WArust asks for confirmation, then
closes. On the next start it deletes the session and cache directories *before*
WebKit is initialised, so nothing can be written back to disk. You will have to
link the device again by scanning the QR code.

Manual alternative (with WArust closed):

```bash
rm -rf ~/.local/share/warust ~/.cache/warust
```

There is no promise of a permanent login. WhatsApp can expire or revoke a linked
session at any time, independently of WArust.

---

## Features and known limitations

Works through the official site: QR device linking, chats and groups, sending and
receiving messages, emoji/reactions, images, video, documents, voice notes,
search, chat navigation, file upload pickers, notifications (after you allow
them), and downloads (saved to `~/Downloads` with de-duplicated file names).

Depends on the environment and is **not guaranteed**:

- **Calls and screen sharing** need WebRTC support from the installed WebKitGTK
  build and a working PipeWire/PulseAudio desktop. Many combinations work, some
  do not.
- **Camera and microphone** access requires WebKitGTK media permission support;
  WArust always asks you first.
- **Desktop notifications** depend on a notification daemon being available.
  WArust asks for permission and passes notifications to the desktop service.
- **Geolocation is always denied.** WhatsApp Web has no legitimate use for it.
- **Media playback** (voice notes, video) depends on the system's GStreamer
  codec set.

Deliberate limitations:

- One window, one web view. Links that try to open a new window are loaded in the
  same view, or handed to your default browser.
- No tray icon, no unread-count badge on the launcher, no background running, no
  autostart entry, no auto-update mechanism.
- Only `https://`/`http://` links on `whatsapp.com`/`whatsapp.net` stay inside
  the window. Everything else opens in your default browser; `mailto:` and
  `tel:` are handed to the desktop; `file:`, `javascript:`, `data:`, `blob:` and
  other schemes are blocked.
- WebKitGTK decides what the website can do. If a WhatsApp Web feature is
  unsupported in WebKitGTK on your distribution, it will not work here either.

---

## Privacy and security notes

- No telemetry, analytics, ads, tracking, crash reporting or auto-updaters.
- No custom network stack: WArust loads the WhatsApp Web origin over normal TLS
  through WebKitGTK. Certificate validation, the WebKit sandbox and WebKit's
  security settings are left at their defaults and are never weakened.
- No JavaScript is injected into the page and no message content is inspected.
  The only script interaction is none at all — the app never calls
  `evaluate_javascript`.
- Permission prompts (notifications, camera, microphone) are explicit; nothing is
  granted automatically, and the default for unknown permissions is deny.
- External URIs are validated by scheme before they are handed to the desktop.
- The only logging is an occasional error line on stderr. Logs contain URL
  failure descriptions, never session data.

---

## Building locally

Build dependencies (Ubuntu/Debian names):

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev
```

Build and run:

```bash
cargo build --release --locked
./target/release/warust
```

Checks used by CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

The tests cover the pure logic — URI/host classification, base64 decoding of the
embedded icon, window-geometry parsing and download-name sanitising — so they run
without a display server.

### Project layout

```text
warust/
├── .github/workflows/release.yml   # CI: checks, .deb build, release
├── src/main.rs                     # the entire application
├── Cargo.toml
├── Cargo.lock
├── README.md
└── LICENSE
```

`Cargo.toml`, `Cargo.lock`, the workflow and this documentation are project
metadata. The one-file rule applies to the Rust application source.

The WhatsApp logo reference is embedded in `src/main.rs` as base64. CI decodes it
and generates the `hicolor` icon sizes for the package, so no loose image file is
needed at runtime.

---

## Getting the `.deb`

- **GitHub Actions:** every push/PR builds the package. Open the workflow run and
  download the `warust-deb` artifact.
- **Releases:** pushing a tag such as `v0.1.0` triggers a release build that
  attaches `warust_<version>_amd64.deb` to the GitHub Release. The `.deb` is the
  primary deliverable — no `.zip` is published as the installer.

CI validates the package with `dpkg-deb --info`, `dpkg-deb --contents`, installs
it on the runner, checks the installed launcher and icons, and removes it again to
confirm that user data survives an uninstall.

---

## Firefox vs WArust benchmark

The motivation for WArust is *incremental* overhead, not a rewrite of WhatsApp.
A web app still has to load WhatsApp's JavaScript, media, caches and conversation
data. Measure before believing anything.

Suggested procedure (same machine, same account, similar conversations/media,
AC power, idle for the same period):

1. Note the WebKitGTK and Firefox versions:
   `dpkg -l | grep -E 'webkitgtk|firefox'`.
2. **Firefox baseline:** start Firefox with a single `https://web.whatsapp.com/`
   tab, wait until the chat list has loaded, then leave it idle for 10 minutes.
3. Record the whole process tree, not just the parent:
   ```bash
   # PID of the app/browser
   pgrep -f firefox | head -n1
   # All related processes with their resident set size (KiB)
   ps -o pid,ppid,rss,comm -g "$(ps -o sid= -p <PID>)" | sort -k3 -n -r
   # Readable tree view
   pstree -p <PID>
   ```
   Sum the RSS column (`ps -o rss= -g <SID> | awk '{s+=$1} END {print s/1024 " MiB"}'`).
   Note that summed RSS double-counts shared libraries; compare like with like.
4. **WArust:** `warust`, wait until the chat list has loaded, idle for exactly the
   same 10 minutes, then repeat the measurement. WArust's process tree is the
   `warust` UI process plus WebKit processes: `WebKitWebProcess`,
   `WebKitNetworkProcess`, and (when media is playing) GStreamer helpers, which
   `WebKitWebProcess` spawns as its own children.
5. `top`/`htop` work too: enable tree view (`H`/`F5`) and sort by `RES`.
6. Repeat each measurement 2–3 times and report the median, plus the versions and
   desktop session used.

**No benchmark results are published here.** Nothing has been measured on your
machine by this project, and any "WArust uses X% less RAM" claim would be
fabricated. Report your own observations, including cases where WArust is *not*
lighter — a single idle window against a freshly started Firefox is one thing, a
Firefox session you already had open is another.

---

## Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| `error while loading shared libraries: libwebkitgtk-6.0.so.4` | The WebKitGTK 6.0 runtime is missing. Install it with `sudo apt install libwebkitgtk-6.0-4`. The `.deb` declares this dependency, so this only happens with a hand-copied binary. |
| "Could not load WhatsApp Web" screen | No network, a captive portal, or a proxy that blocks `web.whatsapp.com`. The retry button re-requests the page. |
| Window stays blank and the log mentions `bwrap`/`Failed RTM_NEWADDR` | WebKitGTK's bubblewrap sandbox needs user namespaces, which some containers and hardened kernels block. WArust deliberately does **not** disable the sandbox; run it in a normal desktop session. |
| No notifications | No notification daemon on the session, or the permission prompt was declined. |
| Icon missing in the task switcher (Wayland) | The desktop entry must be installed (`/usr/share/applications/org.warust.WArust.desktop`); launching the raw binary from a terminal will not show the themed icon. |
| QR code does not appear | WhatsApp Web failed to reach its servers, or the linked-device limit of your account is reached. Check in a normal browser first. |

## License

MIT — see [LICENSE](LICENSE). The bundled icon is derived from the WhatsApp logo
provided as a design reference for this project; it is a trademark of Meta
Platforms, Inc., and is used only to identify the wrapped service.
