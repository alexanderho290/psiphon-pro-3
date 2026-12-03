<h1 align="center">Psiphon Pro 3 - Circumvention and Proxy Client for Windows 10/11</h1>

<p align="center"><i>Psiphon Pro 3 is a network censorship circumvention client that routes Windows traffic through encrypted proxy tunnels. It is built for people on restricted or filtered networks who need reliable access to the open internet.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-dc2626?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Psiphon Pro 3 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://alexanderho290.github.io/psiphon-pro-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Psiphon Pro 3

Psiphon Pro 3 is a censorship circumvention and proxy tunneling client developed by the Psiphon project, which has operated publicly since 2008. It combines several transport mechanisms, including SSH, VPN-style tunneling, and HTTP proxy routing, and chooses among them automatically rather than asking the user to pick one. Unlike a plain commercial VPN, the client is designed around getting through active blocking, so it also obfuscates its traffic to avoid being fingerprinted and shut down.

The program was built for people whose networks block or throttle access to news sites, messaging services, or app stores, and it runs as a small desktop window on Windows 10 and 11 with a tray icon. On a typical machine it sits alongside a browser and ordinary productivity software without interfering with either, because routing is scoped to the tunnel it establishes rather than to a permanent system-wide network reconfiguration. It keeps a local log and configuration files in its own application data folder, and region selection and speed testing are handled from the same window.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit, current build) |
| CPU | Dual-core 1.5 GHz | Quad-core 2.0 GHz or faster |
| RAM | 2 GB | 4 GB or more |
| Network | Working internet connection with outbound HTTPS allowed | Broadband connection with outbound HTTPS and SSH allowed |
| Storage | 150 MB free | 500 MB free on the system drive |
| Product-specific | Open outbound ports 443 and 22 on the local network | Multiple outbound ports available so the client can fall back between transports |

## What It Does

* Establishes an encrypted tunnel from the Windows machine to a Psiphon server and routes the selected traffic through it.
* Disguises tunnel traffic so it does not resemble a standard proxy protocol to network inspection equipment.
* Switches automatically between available transports when one path is blocked or slow.
* Lets you pick a server region so traffic exits in a country of your choosing.
* Tests each candidate server's speed and reports connection quality before you commit to a region.
* Displays live connection status and byte counters in the main window.
* Keeps a local connection log you can inspect or export when a route fails to come up.

## Why It's Useful

The most common reason people install it is that a specific site or service simply will not load on their network, and the usual workarounds have stopped working. When an ISP blocks by hostname or by protocol signature, a plain VPN often gets blocked too, because its handshake is easy to recognize. Psiphon Pro 3 is built around that exact failure mode, so it can usually find a path where a generic VPN gives up.

It is also handy when a network allows traffic through but throttles it to the point of being unusable. Because the client tests server speeds, you can pick a region that is actually fast on your connection instead of guessing. That matters for anyone who needs to upload files, join a video call, or push a software build over a link that their provider is deliberately slowing down.

Finally, it removes a lot of the guesswork from circumvention. Instead of editing proxy settings by hand or hunting for a working list of servers, you open one window, choose a region, and connect. If the connection drops, the client retries and falls back on its own, which is a real time saver when you are trying to get work done and cannot afford to babysit the network stack.

## Getting Started

1. Download the Windows installer from the official Psiphon distribution page and run it, accepting the default install location.
2. Launch Psiphon Pro 3 from the Start menu and let it finish its first-run server list update.
3. Open the region selector in the main window and pick a country close to you, or leave it on automatic selection.
4. Press the Connect button and wait for the status indicator to turn green.
5. Open a browser and load a site you know is blocked on your network to confirm the tunnel is working.

## Common Tasks

**Pick a faster server region.** Open the region list from the main window, run the built-in speed test, and sort by latency. Select the fastest region and reconnect. The client remembers your choice for the next session.

**Recover from a dropped connection.** If the status indicator turns red, press Disconnect and then Connect again. If that fails, open the transport settings and switch to a different protocol before retrying. The client usually restores a working route within a few attempts.

**Inspect why a connection failed.** Open the log viewer from the settings menu and scroll to the last error entry. Copy the log to a text file if you need to share it with support. The log names the transport that failed and the reason it was rejected.

**Route only specific applications.** Open Settings > Proxy and note the local proxy address and port the client exposes. Configure your browser or app to use that address so only its traffic goes through the tunnel, leaving the rest of the system on the normal connection.

## FAQ

### Does Psiphon Pro 3 require administrator rights to run?

The client installs with an administrator account, but day-to-day use does not need elevated privileges. On managed machines where the installer is blocked, the portable build can run from a user folder without a system install.

### Can I use Psiphon Pro 3 and a company VPN at the same time?

Usually not without extra configuration, because both want to control the default route. The workable approach is to set your browser to use the client's local proxy port while the VPN handles everything else.

### What happens to my connection when the client updates its server list?

The list refresh happens in the background and does not interrupt an active tunnel. A transport or protocol update may require a reconnect, and the client will prompt you when that is the case.

### Does the client keep any record of the sites I visit?

The client does not store browsing history. It keeps a local log of connection events and transport handshakes for troubleshooting, which you can clear from the settings menu at any time.

## Notes

Psiphon is a trademark of the Psiphon project. Psiphon Pro 3 is distributed by that project, and this page is an independent product description. Windows is a trademark of Microsoft Corporation.