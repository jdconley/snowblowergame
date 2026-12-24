# Plowdown

Clear zones. Bury rivals. Take the crown. A multiplayer snow-clearing game for the web and iOS.
[Play it in your browser](https://plowdown.conleychaos.com) or get it free [on the App Store](https://apps.apple.com/app/id6849408307) for iPhone and iPad.

Made by Conley Chaos LLC. Open source under the MIT license. Read the [current rules and design notes](docs/plowdown.md).
The [original gameplay prototype](docs/GDD.md) describes the starting point.

On touch screens, drag anywhere with one thumb to steer. The chute aims automatically.
At level 2, tap the strategy button during a match to cycle through **Balanced**, **Offense**
and **Defense**. Your choice carries over to the Garage and your next match.
At level 3, drag a second finger to aim temporarily or equip **Manual** for split controls.
You can keep **Balanced** at every level.

On desktop, use WASD, arrows or the mouse to steer. Q/E or the mouse buttons take over aiming.
Press R to resume your automatic strategy. **Play offline** starts a bot match.
Replay the first-match tips in **How to play**.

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
game that drives itself (`-seed 82` picks the round). [apps/ios/AppStore](apps/ios/AppStore/README.md) has the App Store listing. `apps/ios/scripts/device.sh` installs on a paired iPhone.

## Check it

```bash
pnpm check
```

With a server running, this joins four players and measures the line:

```bash
node scripts/probe.mjs --players 4 --seconds 10
```

## Ship it

Merging to `main` ships:

- **The app** (`.github/workflows/ios.yml`), when `apps/ios`, `crates/client` or `crates/sim` changed. It builds,
  uploads to TestFlight and sends the build to the Family and Friends group, with the commits since the last one as What
  to Test. The Internal group gets every build. Apple reviews the first build of each version before outside testers get
  it; later ones usually clear in minutes.
  It uses the `ASC_KEY_ID`, `ASC_ISSUER_ID` and `ASC_KEY_P8` repository secrets, the App Store Connect key "Snowblower
  CI". The key needs the Admin role to manage signing.
- **The server and web game** (`.github/workflows/ci.yml`), once the checks pass. It uses the `CLOUDFLARE_API_TOKEN` and
  `CLOUDFLARE_ACCOUNT_ID` repository secrets. The token, "Snowblower deploy", can edit Workers and `conleychaos.com`'s
  Worker routes, nothing else.

The app and the server share a wire format (`crates/sim/src/wire.rs`), and installed apps don't update at once. Keep the
server able to talk to the last build.

To send a build that's already uploaded to a TestFlight group:

```bash
gh workflow run ios.yml --ref main -f build=202612181817 -f group="Family and Friends"
```

By hand, the server and web game:

```bash
pnpm run deploy
```

And the app, signed with Xcode's account:

```bash
apps/ios/scripts/testflight.sh
```

`apps/ios/scripts/distribute.swift --status` lists the latest builds and where they are in review. Its header says how to
give it the key.

## License

MIT, see [LICENSE.md](LICENSE.md). The app's font, [Overpass](https://github.com/RedHatOfficial/Overpass), is under the
[SIL Open Font License](apps/ios/App/Fonts/OFL.txt).
