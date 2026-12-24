# Personal API key application (draft)

Text to paste into the "Register Product → Personal API Key" form on developer.riotgames.com.
Replace the two placeholders in brackets before sending: `[PRODUCT NAME]` and `[N]`.

---

**Product name:** [PRODUCT NAME]

**Product description**

[PRODUCT NAME] is a free, private desktop app (Windows and macOS) that helps a small group of friends improve at League of Legends on Summoner's Rift. It will be used by me and [N] friends (fewer than 10 people). Access requires a personal invitation code that I can revoke. The app will not be distributed publicly, sold, or monetized in any way.

The goal is to help players understand their own games and track their progress, never to play for them. Whenever the app suggests items or champions, it shows several options and explains each one. The player always decides.

**Features**

1. Post-game review and trends (main feature). For the player's own matches only: up to three improvement areas per game, each linked to a number and a moment in the game, plus one positive point. Trends over 20+ games: CS/min, gold and CS difference at 10 and 15 minutes, deaths, vision, kill and objective participation, damage. The app says when the sample is too small instead of drawing conclusions.
2. Aggregated champion statistics per patch and rank group (Iron–Silver, Gold–Platinum, Emerald–Diamond, Master+): win, pick and ban rates, common builds, matchups, synergies. Only aggregates are stored and displayed, never individual players. Sample sizes are always shown.
3. Draft helper. During champion select, the app reads picks and bans and suggests about five champions for the player's role, mostly from their own champion pool, with the reasons behind each score. It only shows champions, never other players' names, ranks or histories, and it never identifies players hidden by the game. It never picks, bans or locks in anything.
4. In-game overlay. This is the part I would like you to confirm explicitly. The overlay is a separate transparent window (no injection, no memory reading, no screen capture, no input simulation, no file modification). It uses only the Live Client Data API, polled at most once per second. It would show:
   - the game timer;
   - Dragon and Baron respawn times, computed from the kill events of the Live Client Data API. No timers for normal jungle camps, and no timers of any kind for enemy summoner spells, ultimates or abilities;
   - estimated resource differences (item value, CS, level, KDA visible on the scoreboard), clearly labeled as estimates;
   - two or three options for the next item, each with a short reason based on the visible enemy composition (for example "anti-heal" or "magic resist: most of their item value is AP").

   The overlay shows facts and options, never orders. It does not show enemy power spike alerts or any information that is not already visible in the game client. If any of these overlay features is not acceptable under a personal key, please tell me and I will remove it. The review and draft features do not depend on it.

**Riot APIs used** (server side only, through a small backend on Cloudflare Workers)

- ACCOUNT-V1: Riot ID → PUUID (`/riot/account/v1/accounts/by-riot-id/...`, `/by-puuid/...`)
- SUMMONER-V4: by PUUID
- LEAGUE-V4: player rank by PUUID; league entries to sample ranked matches for aggregated statistics
- MATCH-V5: match IDs by PUUID, match details, match timelines
- CHAMPION-MASTERY-V4: by PUUID
- Data Dragon for static data

Rate limits: all requests go through the backend, which honors `Retry-After` on 429 responses. A separate data collector, run by me, gathers ranked matches for the aggregates within a fixed share of the limits, and can be paused and resumed.

**League Client API (LCU) usage**

Read-only. The app never sends POST, PUT, PATCH or DELETE requests to the League Client. Endpoints:

- `GET /lol-summoner/v1/current-summoner`: suggest the logged-in account's Riot ID during setup (the app never asks for a Riot password)
- `GET /lol-gameflow/v1/gameflow-phase` and `GET /lol-gameflow/v1/session`: know when a game starts or ends, and its queue, so the overlay only appears on Summoner's Rift
- `GET /lol-champ-select/v1/session`: current picks, bans and the player's own assigned role, for the draft helper
- `GET /lol-game-settings/v1/game-settings`: check that the game runs in borderless mode, which the overlay needs

Events for these endpoints are received through the client's local WebSocket instead of polling.

**Security and data**

- The API key is stored only on the backend and on my own machine for the collector. It is never shipped in the app, committed to Git or written to logs.
- Data stored per player: Riot ID, PUUID, rank, and match data used for their own review. A player's data is deleted on request.
- The app displays the required legal notice: "[PRODUCT NAME] is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc." It does not use Riot logos.
