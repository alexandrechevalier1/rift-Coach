# Rift Coach

A free, private desktop app (Windows and macOS) that helps a small group of friends review their own League of Legends games and improve on Summoner's Rift.

**Status: early development.** Only the overlay prototype (a game timer) is being built. The other features below are planned.

## Planned features

- **Post-game review:** up to three improvement areas per game, each linked to a number and a moment in the game, plus one positive point. Trends over 20+ games.
- **Champion statistics:** aggregates per patch and rank group. Never individual players, no MMR or ELO.
- **Draft helper:** about five champion options for the player's role, each with its reasons. It never identifies other players and never picks, bans or locks in anything.
- **In-game overlay:** game timer, Dragon and Baron respawn times, estimated resource differences, and several item options with a short reason. It shows facts and options, never orders.

## Fair play

- Data comes only from the Riot Games API, the Live Client Data API, the League Client API (read-only) and Data Dragon.
- No memory reading, injection, screen capture, input simulation or game file modification.
- No tracking of enemy summoner spells, ultimates or abilities, and no power spike alerts.
- The Riot API key stays on the backend and on the developer's computer. It is never in the app or in this repository.
- Free for every user, with the same features for everyone. No ads, nothing for sale.

## Tech

Tauri 2 (Rust), React and TypeScript for the app. TypeScript on Cloudflare Workers is planned for the backend.

```
npm install
npm run dev         # run the app (needs Rust and the platform's build tools)
npm run typecheck
npm test
```

## Legal

Rift Coach is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
