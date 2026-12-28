# Plowdown

The player with the most points when the snow runs out wins. Drive through snow to claim
ground in your color. Your machine always moves and throws snow. On a phone, drag anywhere to steer
and lift to keep going straight. The chute looks for open bonfires, avoids burying your
tracks and aims at rivals moving into range.

## Straight passes and contested patches

The yellow arrow on the floating stick shows the course your machine will hold.
A drag within 12° of up, down, left or right selects that exact direction. The rest
of the range turns continuously through the diagonals. Lift to hold your course.

In an unfinished zone, throw snow over a rival’s tracks and clear it yourself to
take the patch. Covering bare ground pauses its contribution for six to seven
seconds. The snow thins, then the previous color returns if nobody cleared it.
More snow on the same pile cannot extend the timer. Clearing your own throw lets
you claim the ground without earning repeated snow points or XP. Completed zones
stay locked. The end-of-round sun can melt snow sooner.

## Chute controls

Choose a style in the **Garage**. Unlocks use lifetime career XP and never change your
selection. You can keep steering with one thumb at every level.

| Career level | Total XP | New choices |
| --- | ---: | --- |
| 1 | 0 | **Balanced** aims for bonfires, protects your tracks and takes shots at nearby rivals. |
| 2 | 100 | **Zone Offense** keeps snow out of active zones and skips shots at rivals. **Aggressive Defense** favors hitting rivals over feeding fires and looks for rival tracks to cover. |
| 3 | 225 | **Manual** gives you separate steering and aiming sticks. You can also take over briefly with a second finger while using any automatic style. |

Starting at level 2, the bottom-right button shows the active automatic strategy.
Tap it to cycle from Balanced to Offense to Defense and back. Your plow keeps its heading
and the Garage remembers your last choice. Select Manual separately in the Garage.

In Manual, steer on the left and aim on the right. Drag up to throw ahead of the machine
or sideways to throw left or right. The chute holds its angle when you lift. With an
automatic style, lift the second finger to return to your chosen strategy.

On desktop, use WASD, arrows or the mouse to steer. Q/E or the mouse buttons take over
aiming at any level. Press R to resume the equipped automatic strategy. All styles use
the same five angles, range and throwing rules.

## What to try in a round

1. **Follow the arrow to a zone.** Sweep back and forth inside the outline. Everyone who
   clears part of the zone scores their share when it reaches 95% clear. The gauge fills
   to 100% at that threshold. The player who finishes the zone gets another 20% of its value.
   Your share so far rolls behind you as a snowball with its worth written on it. It grows as
   you claim ground and shrinks when a rival takes some back. When the zone is finished it
   breaks up and the pieces fly to your score. The place under the number is the one you'd
   hold if the zone paid out now.
2. **Choose your next route.** The gold zone pays 50% more and moves after capture.
   Completed zones melt incoming snow and give everyone a 32% speed boost. Help finish
   another zone in under 20 seconds for 10 extra career XP. Each link resets the clock.
3. **Break a rival’s claim.** Cover a rival's unfinished patches and clear them yourself. Spray a
   rival to jam them, then keep the pressure on to bury them. A wipeout costs a machine
   tier. You keep your points and get a short shield when you respawn.
4. **Watch the sun.** Throw snow into orange bonfires for points. They pay double once
   the sun comes out, after 138 seconds or when all zones are finished. The round ends
   at 10% remaining snow and the next one starts five seconds later.

The first match shows four tips as you steer and enter a zone. With automatic aim,
the chute tip advances on its own.
Skip them at any point or replay them from **How to play**. A player joining an ongoing round
starts with a walk-behind after 20 seconds or a two-stage after 60 seconds, always on zero points.

## What's on screen

The snow is the interface. During play nothing sits in a card or a panel.

- **Always:** your place and score, the strip that fills toward the next machine, the trail map
  with the clock, one menu button, and the chute sign once it's unlocked.
- **In the world:** the snowball's worth, an arrow circling your machine toward the next zone,
  rings over unfinished zones, and a jam bar over a machine only while it's jammed.
- **Only when it matters:** the zone's name and progress while you're inside it, one callout at a
  time, and the way to a fire once the sun is out.
- **Behind the menu button:** full standings, faces, sound, invite and leave.

Lettering is white or yellow with a dark rim, so it reads on snow, paint and road. Progress is a
strip of snow being plowed. The chute button is a ski trail sign: green circle for Defense, blue
square for Balanced, black diamond for Offense. Tablets and desktops show the same
things larger, plus the rival just ahead of you. Anything new has to replace something here.

### The lobby and other menus

Menus are built from the same few parts, so they read as the same place.

- **Title:** the picture fills the screen and nothing sits in a card. Play online is a plowed path
  running in from the left edge; it finishes plowing when you point at it or press it, and plows
  slowly while connecting. The other rows are a trail sign and lettering. The wordmark's foot and
  every row share one left edge. Pressing or focusing a row plows a path under it.
- **Your name and level** sit over the bear, where names float in play. The dice picks another name.
- **Garage, Missions, How to play and the results** are one flat, snow-white board that takes the
  menu's place, its title painted across the top edge. Nothing is dimmed or blurred, and nothing
  inside is boxed.
- **Locked paint and chutes** can be tapped to look at. They say which level unlocks them.

The picture is cropped differently on every screen, so anything tied to the bear is placed on the
picture, not on the window.

## What carries over

Clearing snow upgrades the machine for this round. A round without a wipeout speeds up early
upgrades next round in the same arena. Career progress stays on the device across launches.
Offline and online rounds count equally. There is no sign-in or cloud sync.

Finishing pays 50 career XP, plus 1 per 60 points up to 80, plus 40 for first place or
20 for second or third. Chain and mission bonuses are included in the total shown at the end.
Each of the three missions advances independently on round completion. The first completed
round guarantees enough XP for Glacier. The garage offers Stock and Lifeguard immediately,
then Glacier, Wasabi, Supernova and Black Gold at levels 2, 4, 7 and 11. Paint changes the
machine on your screen. Territory colors and stats stay the same for everyone.

On iOS, returning to an idle lobby after playing through a round can trigger a StoreKit
request after at least two completed rounds. Opening a board or starting another game cancels
the two-second wait. Requests are limited to one per app version and at least 120 days apart.
[StoreKit controls display and suppresses requests in TestFlight](https://developer.apple.com/documentation/storekit/requestreviewaction).

## How the bots learn your pace

In your first game, bots spend more time sweeping open snow, take longer to turn
and aim, and pass up deliberate shots at rivals. You have time to follow the arrow
and finish a zone. A win raises the bot level one step for the next round. Finishing
behind one or two bots drops it one step. Three or more bots ahead drops it two.
Losing only to people leaves it alone. Speed, upgrades, scoring and throwing rules
stay the same. You can win every round.

The device saves a bot level from 0 to 5 separately from career XP. New players
start at 1, leaving room to ease up after an opening loss. Older saves start one
step higher per previous win, up to the original bots at 5.

Online, levels 0–2 start in a new beginner arena or one opened in the last five
seconds. Invites and reconnects still take priority. Everyone faces the same bots.
The arena rounds the players' average level to the nearest step before play starts
and keeps it fixed until the next map. Results count toward bot level only for
players there within the first five seconds and only with at least four bots in
the field. The server receives a level with the join request and returns each
player's own level with the results.

### Design references for the opening rounds

- [Epic's Fortnite matchmaking update](https://www.fortnite.com/news/fortnite-matchmaking-update-battle-royale?lang=en-US)
  describes reducing bot encounters as players improve. Plowdown changes how the
  bots play so a beginner can still learn in a busy arena.
- [Valve's Left 4 Dead AI talk, slides 79–82](https://cdn.fastly.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf)
  describes giving players breathing room after a peak in intensity. Here the change
  happens between rounds so taking the lead never makes the bots smarter mid-game.
- [Supergiant's Hades FAQ](https://www.supergiantgames.com/blog/hades-faq/) explains
  how optional God Mode adds resilience after each death. Plowdown gives a struggling
  player a gentler rematch by changing opponents' decisions.

## Checking motion on iPhone

Open **How to play** and enable **Show frame rate**. The counter below the minimap
counts frames presented by Metal over the last sample window of about one second.
A dash means no sample is available, including on the simulator. Use a physical
ProMotion device to check sustained performance. Try a long turn offline, repeat it
online, and watch for dips when several machines are spraying snow at once.

The simulation runs at 20 Hz. The app requests up to 120 Hz and draws intermediate
poses for the plow and camera. Under GPU pressure only the 3D scene drops in resolution.
The minimum is 60% of each screen dimension. Metal can update the view's content
scale after a resize, so each new size must use the window's screen scale. Run
**Product → Test** in the Snowblower scheme to check repeated frames, sustained
load, rotation and recovery on a simulator.

Run `cargo test --release -p snowblower-client local_motion -- --nocapture` to check
the pose samples at 60, 90 and 120 Hz and continuity across network updates.

## Server limits

A home, a school or an office usually shares one internet address, so an address may hold 32
connections: three full games of ten and two people over, or a whole class. On IPv6 a home counts as one
address. If the line drops, its old connections make way for the people coming back. Someone turned away
is told their network is crowded. Counts and addresses are only ever in memory.

A client sends 20 short messages a second. A connection may keep up twice that, and may deliver ten
seconds of play at once when a phone's signal comes back. Past either limit it's closed, and the player
can come straight back to their machine. The numbers are in `crates/server/src/guard.rs`. With a server
running, `node scripts/limits.mjs` checks them.

## Design references

- [Paper.io 2](https://www.crazygames.com/game/paper-io-2), [Splix](https://splix.io/about)
  and [TileMan](https://www.crazygames.com/game/tileman-io) make ownership visible and
  reversible. Here, a player has until a zone locks to take back snow-covered patches.
- [Hexanaut](https://hexanaut.io/) gives opponents a leader to hunt and valuable locations
  to compete over. The crown and rotating gold zone give Plowdown players those choices.
- [OpenFront](https://www.crazygames.com/game/openfront-gsw) rewards choosing where to expand.
  In Plowdown, short routes chain nearby zones while longer trips can earn a gold bonus.
- [Snowball.io](https://apps.apple.com/us/app/snowball-io/id1435899684) and
  [Cubes 2048.io](https://www.crazygames.com/game/cubes-2048-io) connect collecting resources
  to visible power. The faster blower upgrades, larger intake and bursts make those gains visible.

## Recheck the balance

Run `cargo run --release -p snowblower-tools --bin balance -- 20` for 20 seeded bot rounds
on each of three maps. During tuning, the first four seeds per map averaged 268 seconds
on the original build and 155 seconds in Plowdown. Across 60 updated rounds the first
zone was captured in a median of 11 seconds. These measure bot pacing. For human tests,
watch when a first-time player figures out how to keep their snow outside a zone, whether
they notice gold moving, and when they choose between scoring and burying a rival.

Run `cargo run --release -p snowblower-tools --bin learning -- 50` to compare the
six settings on the same 50 starts per map and follow 150 five-round sessions.
The driver waits four seconds and then takes an experienced bot's steering and
chute choices every 0.8 seconds. It knows the maps and objectives.

| Starting bot level | Wins in 150 starts | Top three | Rounds with a wipeout |
| --- | ---: | ---: | ---: |
| 0 (recovery) | 140 | 150 | 0 |
| 1 (opening) | 124 | 147 | 2 |
| 2 | 98 | 134 | 2 |
| 3 | 31 | 83 | 12 |
| 4 | 7 | 33 | 25 |
| 5 (original) | 4 | 15 | 48 |

With adaptation on, 104 of 150 sessions included a win, a loss and an immediate
win. The driver won 166 of 213 rounds following losses. These numbers measure one
scripted driving style. For a human playtest, offer new players five rounds without
coaching. Record time to first zone payout, first win, whether they choose a
rematch after losing and whether they win it. Ask what they did to earn the win
and when the opponents started to feel difficult.

## Assets

The full-size [snowblower icon](../apps/ios/App/Assets.xcassets/AppIcon.appiconset/icon.png)
is also the source for the web and home screen icon. Run `swift art/make.swift`
from `apps/ios` to rebuild the web copy and iOS font.

The clients share [resort.webp](../apps/web/public/resort.webp). The
[wordmark](../apps/web/public/plowdown.svg) is an original vector drawing. To refresh
the iOS copy, use `rsvg-convert -w 1200 apps/web/public/plowdown.svg -o apps/ios/App/Wordmark.png`.
The display name is Plowdown. The existing app identifier, project, server routes and package
names keep their Snowblower names for update compatibility.

<details>
<summary>Lobby art prompt for the built-in imagegen tool</summary>

Use case: stylized-concept. Original wide 16:9 landscape title-screen background key art for a premium snow-clearing arcade racing game. Edge-to-edge finished stylized 3D cartoon illustration, cinematic low action camera. Strictly no letters, words, logos, UI or frame. Bright sunny ice-blue ski resort, sweeping crisp mountain peaks, stylized snowcapped fir trees, tiny distant timber chalets, a few tiny red gondolas on a cable up in the top right sky, deep saturated azure blue sky with swooping white clouds, glowing powder snow sparkling in sunlight. Hero subject ENTIRELY ON THE RIGHT HALF of the image centered at 73% x 55% y: a big chunky cherry red ride-on snowblower racing diagonally toward the viewer and left, slightly tilted for action. A very cute funny determined polar bear mascot driver with white fur, black round nose, cobalt blue ski goggles with mirror reflection pushed up on forehead, mustard yellow puffer, blue gloves and long red scarf blowing back, driving with both hands. Red vehicle with large black rubber wheels, golden yellow glowing square headlights, a big wide front red intake with spiraling heavy black steel auger plowing through a snowdrift, and a red curved chute blasting a satisfying arc of white snow up and off the right edge of screen. Exaggerated proportions, thick beveled edges, gorgeous tactile glossy toy-like 3D materials, crisp bold silhouettes, sunlight and cool blue shadows, adventurous and playful. Dynamic snow spray around the wheels. Keep entire LEFT 46% entirely quiet negative space with smooth gradient blue sky above, hazy receding blue mountains at horizon, and empty snowy slope below, intended for menu elements that will be overlaid later. NO TEXT.

</details>
