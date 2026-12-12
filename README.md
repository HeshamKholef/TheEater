# The Eater 🐉

A polished little dragon adventure — a classic Snake-style game where you play a hungry emerald dragon, eating apples, breathing fire, and travelling through 10 magical lands.

![The Eater gameplay](screenshots/gameplay.png)

## What it is

**The Eater** is a free, open-source desktop game built with [Tauri v2](https://tauri.app/) (Rust + plain HTML/CSS/JS). No network, no accounts, no telemetry — everything runs on your machine. Steer the dragon, eat the glowing apples, grow longer, and try to conquer all 10 lands without crashing into a wall or your own tail.

## Features

- **A dragon, not a snake** — a serpentine emerald dragon with a horned head, gold accents, scaled body and tail
- **Fire breath** — the dragon breathes a burst of flame every time it eats an apple, and a big fire celebration on level-ups, new best scores and victory
- **3 difficulty modes** — Easy (relaxed), Medium (balanced), Hard (a real challenge). Your last choice is remembered
- **10 levels, 10 worlds** — each level is a different location with its own look: Garden, Castle, Sky, Space, Desert, Ocean, Volcano, Enchanted Forest, Clouds, Moon. The location name is shown when a level starts and in the HUD
- **Win at Level 10** — eat your way through all 10 lands to reach the victory screen
- **Background music + sound effects** — a cheerful chiptune loop and all sound effects are synthesised live with the Web Audio API. No audio files, no copyrighted music. Mute button + `M` key (setting is remembered)
- **High score** — saved locally, shown in the HUD
- **HKMedia logo** — click it to visit [heshamkholef.com](https://www.heshamkholef.com)

## How to play

| Key | Action |
| --- | --- |
| Arrow keys / WASD | Steer the dragon |
| Space / P | Pause |
| R | Restart |
| M | Mute / unmute |
| Mouse | Buttons, difficulty picker, logo |

Eat 5 apples to clear a level. Each level the dragon gets faster. Reach Level 10 and eat its apples to win.

## Build from source

Prerequisites: [Node.js](https://nodejs.org/) 20+, [Rust](https://rustup.rs/) (stable), and the Tauri system dependencies for your OS (see the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)).

```bash
# Linux (.deb)
npx --yes @tauri-apps/cli@2 build --bundles deb

# Windows (.exe installer, NSIS)
npx --yes @tauri-apps/cli@2 build --target x86_64-pc-windows-msvc --bundles nsis
```

The game frontend is dependency-free plain HTML/CSS/JS in `src/` — no `npm install` needed.

## Download

Grab the latest release for Windows (.exe) and Linux (.deb) from the [Downloads page](https://www.heshamkholef.com/downloads) or from [GitHub Releases](../../releases).

## Tech stack

| Layer | Tech |
| --- | --- |
| App shell | Tauri v2 (Rust) |
| Game | Plain HTML / CSS / JavaScript (canvas) |
| Audio | Web Audio API (synthesised, no files) |
| Icon | Original coiled-dragon silhouette, drawn for this game |

## License

ISC — free and open source. See [LICENSE](LICENSE).

---

Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net
