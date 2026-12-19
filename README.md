# Snowblower

Clear the most snow. Throw it at everyone else. A multiplayer game for the web and iOS, at
[snowblower.conleychaos.com](https://snowblower.conleychaos.com). The design is in [docs/GDD.md](docs/GDD.md).

## What's where

| | |
| --- | --- |
| `crates/sim` | The rules, in Rust. The same code runs on the server and in both clients. |
| `crates/server` | The Cloudflare Worker: a lobby per region and a Durable Object per game, at 20 Hz. |
| `crates/client` | What both clients share: prediction, camera, meshes, snow, particles, HUD data. A C interface. |
| `crates/tools` | `balance` plays bot rounds and prints how they went. |
| `apps/web` | The browser shell: WebGL2, DOM, WebAudio. The client core is WebAssembly. |
| `apps/ios` | The native app: SwiftUI and Metal. The client core is a static library. |

`apps/web/src/shaders.ts` and `apps/ios/App/Shaders.msl` draw the same picture. Change them together.

## Run it

Needs Node 24, pnpm, Rust with the `wasm32-unknown-unknown` target, and `worker-build`.

```bash
pnpm install
```

The server, on :8787:

```bash
scripts/serve.sh
```

The web client, on :4173:

```bash
pnpm dev:web
```

The iOS app, after which open `apps/ios/Snowblower.xcodeproj`:

```bash
apps/ios/scripts/bootstrap.sh
```

Launch arguments: `-server ws://localhost:8787` plays on your own server, and `-demo solo` or `-demo online` starts a
game that drives itself. `apps/ios/scripts/device.sh` installs on a paired iPhone.

## Check it

```bash
pnpm check
```

With a server running, this joins four players and measures the line:

```bash
node scripts/probe.mjs --players 4 --seconds 10
```

## Ship it

```bash
pnpm run deploy
```

`apps/ios/scripts/testflight.sh` archives and uploads the app.

## License

MIT, see [LICENSE.md](LICENSE.md).
