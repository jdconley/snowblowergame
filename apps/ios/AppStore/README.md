# App Store listing

What the [App Store page for Plowdown](https://apps.apple.com/app/id6849408307) says and shows, as entered in App Store Connect for 1.0.1.

| File | Where it goes | Limit |
| --- | --- | --- |
| `promo.txt` | Promotional Text (can change any time without a new version) | 170 characters |
| `description.txt` | Description | 4,000 characters |
| `whats-new.txt` | What's New in This Version | 4,000 characters |
| `keywords.txt` | Keywords. Don't repeat words from the name or subtitle; Apple already searches those | 100 characters |
| `review-notes.txt` | Notes for App Review | 4,000 characters |
| `iphone/` | iPhone screenshots, 2622 × 1206 | 10 |
| `ipad/` | iPad 13" screenshots, 2752 × 2064 | 10 |

- Name: Plowdown: Snowblower Battle
- Subtitle: Clear snow. Bury your friends.
- Categories: Games (Action, Casual), then Entertainment
- Age rating: 9+. The one non-"none" answer is infrequent cartoon violence, for burying machines in snow
- App Privacy: Data Not Collected. It can only be changed on App Store Connect's website
- Free in every country but mainland China, where games need a license

Apple doesn't allow prices in the name, subtitle, screenshots or previews, so "free" belongs in the description only.

## Screenshots and the preview video

The app plays itself for the camera. In a debug build, `-demo solo -seed 82` is a win on The Courtyards and `-seed 61` a
win on MegaMart, the same way every time as long as the simulator has no saved career. The tools are in `media/`:

1. `record.sh <simulator> <dir> p82 82 175` and `... p61 61 135` film both rounds on an iPhone 17 or 18 Pro held sideways.
   Use `t82` and `t61` on a 13" iPad.
   For the Garage picture, set `career` to a level 11 save (`xp` 2350, `skin` 4) in the app's own preferences file.
2. `make.sh <dir>` cuts both previews (28.5 seconds, on the beat of the music in `music.swift`) and the screenshots.
   For a vertical video to post on TikTok, Reels or Shorts, also film `v82 82 175` and `v61 61 105` with the iPhone held
   upright and save its title screen as `title-tall.png`. It comes out as `social.mp4`, 1080 × 1920.
3. `upload.py shots APP_IPHONE_61 iphone/*.jpg`, `upload.py preview IPHONE_61 <dir>/preview-iphone.mp4 00:00:02:00`, and
   the same with `APP_IPAD_PRO_3GEN_129` and `IPAD_PRO_3GEN_129`, put them on the listing. They need `ASC_KEY_ID`,
   `ASC_ISSUER_ID` and `ASC_KEY_PATH`. For a later version, change the localization ID at the top.

The previews are too big for the repo; the uploaded copies are in App Store Connect.
