# App Store listing

What the [App Store page for Plowdown](https://apps.apple.com/app/id6849408307) says and shows, as entered in App Store Connect for 1.0.

| File | Where it goes | Limit |
| --- | --- | --- |
| `promo.txt` | Promotional Text (can change any time without a new version) | 170 characters |
| `description.txt` | Description | 4,000 characters |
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

The app plays itself for the camera: `-demo solo -seed 82` is a win on The Courtyards and `-seed 61` a win on MegaMart,
the same way every time. `capture.sh` records both rounds in a simulator, sound included, and `cut.sh` makes the preview
and the screenshots from them.
