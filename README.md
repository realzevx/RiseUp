<div align="center">

<img src="docs/cat.png" alt="RiseUp samurai cat" width="120">

# RiseUp (Beta)

**Daily motivation, habits, workouts and focus in one app, with a samurai cat.**

![Status](https://img.shields.io/badge/status-alpha-orange)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust-b7410e)
![Platform](https://img.shields.io/badge/platform-Windows-7c6cff)
[![X](https://img.shields.io/badge/X-@realzevx-000000?logo=x)](https://x.com/realzevx)

</div>

> [!WARNING]
> RiseUp is a project made **"for fun"**. It is still in **alpha** and may get cancelled. Expect bugs.

## Features

| | |
|---|---|
| 🏠 **Today** | Rotating quotes, daily habits and streaks |
| 💪 **Workout** | Weekly plan with animated demonstrations and a rest timer |
| 🍎 **Nutrition** | Nutrition targets and a weight chart |
| ⏳ **Focus** | Focus sessions and a one-minute breathing break |
| 🎯 **Quests** | Quests and events |
| 🏆 **Leaderboard** | Optional, friendly competition |
| 🛡 **Blocker** | Adult-site blocker (Windows) |

## Quick start

Install [Rust](https://rustup.rs) (and the Visual Studio C++ Build Tools if asked), then run this in the project folder:

```bash
cargo run --release
```

The app is built to `target/release/riseup.exe`.

Android and iOS builds are experimental: see [MOBILE.md](MOBILE.md).

## Your data

- Sign-in uses Firebase. The app does not save your password.
- A sign-in token is stored **unencrypted** on your PC until you sign out.
- Progress stays on your device and does not sync.
- Joining the leaderboard shares your nickname, points, streak and profile picture with signed-in users.

## Blocker limits

The blocker is a speed bump, not a wall. VPNs, proxies, Tor, browser "Secure DNS" or an administrator can get around it. It changes your hosts file and DNS settings, so read [the details](docs/DEVELOPMENT.md) first.

## Docs

[Setup, testing and limits](docs/DEVELOPMENT.md)

## Contact

Made by [@realzevx](https://x.com/realzevx). Bug reports and ideas are welcome.
