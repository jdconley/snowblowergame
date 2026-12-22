# Snowblower Game - Gameplay Prototype GDD

## 1. Document purpose
This document defines the **first playable gameplay prototype** for a web-based multiplayer snow-clearing territory game.

The goal of this GDD is not to describe every future feature. It is to give a clear, buildable specification for the first set of gameplay prototypes so core feel can be tested quickly.

This document should help answer:
- what the game is
- what the player does every second
- how scoring works
- how PvP works
- what needs to exist in the first playable build
- what questions the prototype must answer before expansion

---

## 2. Game summary
A bright, playful, competitive multiplayer game where players clear snow, throw it through a chute, discover hidden scoring zones, and sabotage each other using snow itself.

The game combines:
- the territory tension of **Paper.io**
- the readability of **Splatoon-style colored ground control**
- the instant-join accessibility of a browser **.io game**

Its unique mechanic is that **snow is both the resource and the weapon**.

Players do not simply paint territory. They physically move a finite material around the map.

---

## 3. Product goals
### Primary goal
Create a gameplay loop that is immediately readable, easy to control, and satisfying within seconds.

### Secondary goals
- make snow clearing feel intrinsically good
- create simple but expressive PvP without separate weapons
- make route planning and sabotage equally important
- support instant drop-in multiplayer play
- keep the rule set small enough for a focused v1 prototype

### Non-goals for the first prototype
- deep cosmetics
- private lobbies
- long-term progression systems
- text chat
- multiple objective types beyond standard zones and bonfires
- complex vehicle simulation
- advanced map hazards
- realistic snow physics

---

## 4. Core pillars
### 4.1 Snow is the shared resource
Snow is finite during a round. It can be:
- cleared
- redirected
- piled into enemy progress
- routed into bonfire dump targets
- used to congest hot areas

This is the game’s defining mechanic.

### 4.2 Zone completion is the main scoring objective
The biggest score bursts come from discovering and fully clearing hidden zones.

### 4.3 PvP is indirect and snow-only
There are no guns, no projectiles separate from snow, and no ability system required in v1.

Combat comes from:
- direct fresh snow hits
- jam pressure
- stalls
- wipeouts
- path sabotage
- congestion

### 4.4 Simple controls, skillful routing
Skill should come from:
- chute placement
- route planning
- timing sabotage
- managing scarce snow late in the round

Not from complicated movement simulation.

### 4.5 The board state must stay readable
At all times, players should be able to understand:
- where snow is deep
- which areas are completed
- who is winning a zone
- where the dump targets are
- where the valuable unfinished work is

---

## 5. Player fantasy
The player begins in a pathetic, funny low-power state and quickly upgrades into increasingly ridiculous snow-clearing machines.

Tone:
- goofy
- bright
- playful
- competitive without trying to feel gritty

The player fantasy is not military power. It is winter maintenance dominance.

---

## 6. Platform and target experience
### Platform
- web first
- playable on desktop and mobile browser

### Target player count
- 10 players per public match target

### Session style
- instant join
- join mid-match allowed
- players can keep playing round to round in the same server

### Match structure
- no round timer
- the map is cleared over time
- a round ends when enough snow has been removed / processed and the remaining snow is below a round-end threshold
- 5-second end-of-round countdown before reset

---

## 7. Audience and positioning
### Target player
A player looking for:
- instantly understandable multiplayer gameplay
- satisfying clearing / tidy-up mechanics
- short-commitment browser sessions
- lighthearted competitive play

### Positioning
This game should feel like a browser-first arcade territory game with a very strong physical theme and a distinct toy-like identity.

---

## 8. First playable success criteria
The first playable build is successful if:
1. clearing snow feels satisfying within the first 10 seconds
2. players understand zone discovery and completion without explanation
3. players understand that bonfires remove snow and give secondary score
4. players can intentionally sabotage unfinished enemy zones
5. PvP pressure feels readable through fresh-snow hits and jam meter
6. a player can feel themselves becoming more powerful as they tier up
7. the endgame becomes more strategic as snow becomes scarce

If one or more of these fails, the prototype needs iteration before adding more content.

---

## 9. Core gameplay loop
### Moment-to-moment loop
1. move through snow
2. clear snow under the machine
3. eject snow through chute
4. reveal or progress zones
5. decide whether to:
   - finish a zone
   - dump snow into a bonfire
   - sabotage an enemy’s unfinished zone
   - pressure an opponent directly
6. gain score and XP
7. upgrade machine tier
8. use stronger machine to clear faster and throw farther

### Match-level loop
1. spawn at edge
2. discover nearby starter zones
3. leave the weak starting tier quickly
4. contest richer central zones and bonfires
5. use congestion and sabotage to deny enemy progress
6. finish heated zones and create clean route networks
7. optimize remaining snow late in the round
8. round ends once the map is sufficiently cleared

### Session loop
1. play consecutive rounds in one server
2. accumulate session score
3. build warm-start streak if avoiding wipeouts
4. break streak on wipeout

---

## 10. Camera and presentation
### Camera
- 3D engine
- slight isometric tilt
- fixed camera angle
- no rotation in v1

### Design intent
The camera should feel like a casual RTS or arcade strategy game. It must support:
- strong snow depth readability
- readable machine silhouettes by tier
- clear zone outlines
- simple spatial awareness on mobile and desktop

---

## 11. Controls
## 11.1 Shared control principles
- the machine always moves forward in its current heading
- player input changes heading and chute direction
- there is no throttle input in v1
- the blower is always on
- the machine uses **small stepped turning**, not full simulation steering
- the chute uses **5 fixed forward-facing angles** across a 180-degree arc
- chute rules do not change by tier

## 11.2 Mobile controls
### Left thumb
- controls machine heading / driving direction

### Right thumb
- controls chute angle
- should feel like a popular arcade driving game
- recommended implementation: radial hold snapping to one of 5 angles

## 11.3 Desktop controls
Two valid control styles should be supported.

### Keyboard style
- arrows or A/D: rotate machine heading
- Z/C or Q/E: rotate chute left/right

### Mouse-assisted style
- mouse movement changes machine heading
- left click rotates chute left
- right click rotates chute right

### Important behavior
The machine continues moving straight in its current heading until the player changes it.

---

## 12. Map structure
Maps should be medium-sized and built from recognizable real spaces:
- city blocks
- parking lots
- courtyards
- sidewalks
- drive lanes
- driveways

### Target structure per map
- 8-12 discoverable standard zones
- moderate variation in zone size/value
- 1-3 bonfire dump targets depending on map
- edge spawn areas
- neutral snow between zones
- a few easy starter zones near spawns
- richer and more contested zones deeper into the map

### Spatial intent
The map should support:
- immediate early actions
- central conflict points
- alternative routes and detours
- congestion around bonfires
- a meaningful late-round scarcity phase

---

## 13. Snow system
This is the defining gameplay system.

## 13.1 Base snow behavior
- the machine clears snow directly under its path
- cleared snow is immediately ejected through the chute
- thrown snow lands in a small splash area
- snow does not simulate slope in v1
- snow remains in play unless processed by a bonfire dump target

## 13.2 Snow depth states
There are 3 snow depth levels:
1. light
2. medium
3. deep

### Mechanical effect of depth
Depth affects:
- movement speed
- ease of reclearing
- quality of route lanes
- danger around congestion and PvP setups

### Visual readability
Snow depth must be obvious through:
- height shading
- silhouette / mound shape
- material contrast
- movement feedback

## 13.3 Fresh snow
Freshly thrown snow stays fresh for **1 second**.

Fresh snow should have:
- sparkly visual feedback
- lively powdery feel
- stronger PvP relevance than old snow

### Gameplay function of fresh snow
Fresh snow is the main direct-hit PvP layer.
After 1 second, it becomes standard snow and no longer counts as direct hit pressure unless interacted with physically as a pile.

## 13.4 Self snow versus enemy snow
A player can drive through and reclear their own thrown snow, but their own snow slows them less than enemy snow.

This allows skillful snow placement without making self-created routes feel unusable.

---

## 14. Zones
## 14.1 Zone types in v1
Only three zone categories matter in v1:
- standard zones
- bonfire dump targets
- spawn areas

All bonus behavior should emerge from these systems rather than from extra objective types.

## 14.2 Standard zone discovery
Standard zones begin hidden under the snow.

On first contact:
- the zone outline is revealed
- the outline glows up through the snow
- the minimap updates
- the player gets immediate spatial awareness of the zone

## 14.3 Zone completion rule
A zone completes when it is **95% cleared**.

This avoids frustrating cleanup of tiny edge fragments.

## 14.4 Zone ownership model
Zone progress uses **per-patch ownership**.

When a player clears a patch:
- that patch becomes their color
- their contribution to the zone increases

### Contribution persistence
Fresh snow on cleared ground pauses its contribution. It melts over six to seven
seconds and restores the original claim. Extra throws do not restart the timer.
Whoever plows the pile before it melts takes the patch, even if they threw the snow
themselves. Plowing your own throw gives no extra snow points or XP. The sun may
melt piles sooner, and completed zones stay heated and locked.

## 14.5 Zone scoring
Zone completion is the main score source.

When a zone completes:
- score is divided proportionally by patch contribution
- the player who clears the final required amount gets a **finisher bonus**
- finisher bonus is a **percentage of total zone value**

## 14.6 Heated state
When a zone is fully completed:
- it becomes heated
- it is locked in
- incoming snow melts quickly
- it stays visually obvious
- it becomes a clean transit lane
- any player can drive through it freely

Heated zones are both a reward and a routing system.

---

## 15. Neutral snow
Not all snow belongs to a scoring zone.

Neutral snow exists between zones and serves several purposes:
- route shaping
- tiny XP gain
- snow supply for bonfire dumping
- snow supply for offensive PvP setups
- choke-point creation

Clearing neutral snow should not rival zone completion as a score source.

---

## 16. Bonfire dump targets
Bonfire dump targets are visible from the start of the round.

## 16.1 Function
Bonfires:
- score immediately per unit of snow dumped
- permanently remove snow from the map
- create hot spots for contention
- reward stronger range and routing

## 16.2 Value rules
- any snow from anywhere can be dumped into any bonfire
- all bonfires on a map are equal in scoring value
- map geometry, not score multipliers, creates their tactical difference

## 16.3 Processing behavior
Snow thrown into a bonfire does not vanish instantly.
It should be visibly processed in a fun, readable way.

## 16.4 Overload behavior
Bonfires have a melt rate.
When overloaded:
- snow visibly banks up around them
- physical congestion increases
- movement becomes worse around the area
- danger is created through emergent gameplay, not artificial hazards

Score efficiency should remain simple in v1. Overload should mainly create physical congestion, not hidden penalties.

---

## 17. PvP system
PvP must feel like it emerges from snow behavior, not from a separate combat system.

## 17.1 Direct pressure
Direct enemy fresh-snow hits fill a **jam meter**.

The jam meter should:
- rise from sustained direct pressure
- decay after a short delay when no longer under pressure
- be readable enough that the player understands when they are in danger

## 17.2 Stall state
When the jam meter fills:
- the player enters a stall for about **1.5 seconds**
- the machine stops moving
- the machine visually coughs, clunks, or struggles
- the player is vulnerable to follow-up pressure

## 17.3 Wipeout rule
If the stalled player takes enough additional enemy pressure during the punish window, they wipe out.

Sources that can contribute to wipeout pressure:
- direct fresh-snow hits
- fresh enemy piles contacting the stalled player

## 17.4 Wipeout presentation
A wipeout should feel playful and readable.
The default presentation is:
- the player becomes buried in a little snow mound
- machine / avatar is visually overwhelmed by snow accumulation

## 17.5 Respawn
On wipeout:
- player respawns at an edge spawn area
- choose the spawn furthest from other players when possible
- player gets **5 seconds of ghost/shield protection**
- player loses **1 machine tier**
- player does **not** lose score

## 17.6 PvP rewards
PvP gives **XP only**.
It should not be a major direct score source in v1.

This keeps zone completion as the primary objective.

---

## 18. Collision
Players use **soft collision**.

### Intent
Soft collision should:
- create crowding and bumping
- make bonfire congestion feel physical
- prevent grief-heavy hard blocking
- preserve motion flow in chaotic spaces

---

## 19. Progression and tiers
Progression is automatic.

XP is earned from:
- zone clearing
- zone completion involvement
- bonfire dumping
- neutral snow clearing
- PvP pressure

## 19.1 Tier ladder
### Tier 0 - Shovel
- weakest state
- very narrow clear width
- shortest throw
- slowest movement
- intentionally funny / vulnerable

### Tier 1 - Small walk-behind blower
- baseline machine

### Tier 2 - Large walk-behind blower
- wider clear width
- modest range increase

### Tier 3 - Small rider
- noticeable speed gain
- stronger route control
- better bonfire interaction

### Tier 4 - Large rider
- strongest width, range, and speed in v1
- best objective closer

## 19.2 Progression priorities
Tier strength should scale primarily through:
1. width
2. range
3. speed

## 19.3 Round progression target
In a typical round:
- average players should finish around Tier 2-3
- strong players can reach Tier 4
- top tier should feel earned rather than guaranteed

## 19.4 Early progression intent
Players should leave the shovel state very quickly.
It is a funny start state, not the main game state.

---

## 20. Session loop and warm-start streak
### Round winner
The player with the highest round score wins the round.

### Session score
Players also accumulate score across rounds while staying in the same server.

### Warm-start meter
Players build a **warm-start meter** by surviving rounds without wipeout.

Warm-start meter effect:
- accelerates the player’s early progression next round
- helps them get out of the weak starting state faster
- does not grant a full free tier at round start

### Streak break rule
Any wipeout breaks the streak.

This preserves a meaningful survival incentive without introducing runaway snowballing.

---

## 21. Join in progress
Players can join an in-progress match immediately.

### Rules
- they spawn into the current round
- they can fully participate
- they can score immediately after spawn protection ends
- UI clearly communicates that the round is already underway

### Message
**"Jump in now. New round soon."**

This keeps public matchmaking frictionless.

---

## 22. UI and feedback
## 22.1 Ground feedback
- cleared ground takes on the player’s color
- completed zones intensify their color treatment
- zone outlines show dominant owner color

## 22.2 Snow feedback
Players must always be able to read:
- snow depth level
- fresh versus old snow
- congestion around bonfires
- clean heated routes

## 22.3 Zone feedback
Zones should show:
- discovery state
- progress state
- dominant owner
- near-completion intensity
- heated completion state

## 22.4 Minimap
The minimap should show:
- terrain layout
- discovered zone outlines
- heated completed zones very clearly
- fog of war for undiscovered zone information
- enemy presence only when nearby or relevant

## 22.5 Jam / danger feedback
The player needs clear feedback for:
- jam buildup
- entering stall
- danger of wipeout

This should be readable without cluttering the screen.

---

## 23. Social layer
V1 social interaction is intentionally minimal.

### Included
- emote wheel only

### Excluded
- free text chat
- preset speech text

The goal is playful, low-friction communication without toxicity overhead.

---

## 24. Prototype feature list
## 24.1 Must-have systems for first gameplay prototype
1. player movement and heading control
2. independent 5-angle chute control
3. always-on snow clearing and ejection
4. 3 snow depth levels
5. fresh snow state with visual distinction
6. standard zone discovery
7. patch ownership and contribution tracking
8. 95% completion rule
9. heated completed zones
10. bonfire dump targets with visible processing
11. overload congestion around bonfires
12. jam meter
13. stall state
14. wipeout and respawn
15. 5 machine tiers
16. XP progression
17. score tracking
18. minimap with discovered zone outlines
19. end-of-round clear-map condition
20. 5-second countdown and reset

## 24.2 Nice-to-have but not required for first playable
- emote wheel
- warm-start streak meter
- session score display
- multiple map variants
- polished wipeout animation

---

## 25. Prototype implementation order
### Prototype A - movement and clearing feel
Build first:
- movement
- turning
- chute angles
- snow clearing under machine
- snow ejection and landing
- basic snow depth rendering

Question to answer:
- does moving and clearing feel good on its own?

### Prototype B - zone game
Add:
- hidden zones
- discovery outlines
- contribution tracking
- completion logic
- heated zones
- basic score

Question to answer:
- is zone completion fun and readable?

### Prototype C - bonfire routing
Add:
- bonfires
- dump scoring
- snow removal from map
- congestion around overloaded bonfires

Question to answer:
- does the game gain meaningful tension from routing snow instead of only finishing zones?

### Prototype D - PvP pressure
Add:
- fresh snow direct-hit logic
- jam meter
- stall
- wipeout
- respawn and tier loss

Question to answer:
- does PvP feel fair, readable, and snow-native?

### Prototype E - progression and full match loop
Add:
- tier progression
- end-of-round threshold
- round reset
- session score
- join-in-progress flow

Question to answer:
- does the full loop create a satisfying arc from weak start to strategic late round?

---

## 26. Balance targets for prototype tuning
The prototype should tune toward these outcomes:
- a new player can understand the goal in under 30 seconds
- early zones are easy to discover and worth doing
- bonfires matter but do not overshadow zone completion
- sabotage is annoying in a fun way, not hopelessly destructive
- stalls happen often enough to create tension
- wipeouts happen rarely enough to remain meaningful
- strong players can express mastery through routes and timing, not just raw speed

---

## 27. Open questions for prototype testing
The prototype should explicitly test these unknowns:
1. is a no-timer clear-the-map round structure more satisfying than a timed round?
2. are bonfires strong enough as secondary objectives without overpowering zone play?
3. is 1 second the right fresh-snow window?
4. is 1.5 seconds the right stall duration?
5. how much tier loss feels fair on wipeout?
6. does soft collision create fun congestion or just frustration?
7. how visible does snow depth need to be for good decision-making?
8. does the 5-angle chute feel expressive enough on both mobile and desktop?
9. does late-round scarcity improve strategy or create downtime?
10. how quickly should warm-start progression matter across rounds?

---

## 28. Risks
### Risk: bonfires become the only thing that matters
Mitigation:
- keep zone completion score dominant
- keep neutral snow value low

### Risk: sabotage feels too punishing
Mitigation:
- use partial re-cover rather than full reset
- keep heated completion as a strong lock-in reward

### Risk: controls feel awkward across input types
Mitigation:
- prototype movement and chute feel before building full match logic

### Risk: wipeouts feel unfair
Mitigation:
- strong visual language for fresh snow, jam, and stall
- generous spawn protection
- no score loss on wipeout

### Risk: map cleanup endgame feels slow
Mitigation:
- tune round-end threshold rather than requiring literal 100% empty map state

---

## 29. Build recommendation
The team should not start with networking polish or content scale.

Start by proving, in order:
1. snow clearing feel
2. chute placement feel
3. zone discovery and completion readability
4. bonfire routing tension
5. PvP jam / stall / wipeout fairness
6. machine tier progression satisfaction

If those six work, the game has a strong foundation.

---

## 30. One-sentence design test
If the game is working, a player should be able to say:

**"I discovered a zone, stole part of yours by dumping snow back onto it, jammed you with fresh spray, finished my zone, and used the heated lane to route the last snow into the bonfire."**

If that sentence describes real play, the prototype is on the right track.

