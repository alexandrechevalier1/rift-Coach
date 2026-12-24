# Personal API key application

Fields of the "Register Product → Personal API Key" form on developer.riotgames.com.

- **Product Name:** Rift Coach
- **Product Group:** Default Group
- **Product URL:** https://github.com/alexandrechevalier1/rift-Coach
- **Product Game Focus:** League of Legends

## Product Description

```text
Rift Coach is a free, private desktop app (Windows and macOS), currently in development, that will help me and a few friends (fewer than 10 people) review our own League of Legends games and improve on Summoner's Rift. It will not be distributed publicly, sold or monetized. Every user gets the same features. The app shows facts and several explained options; the player always decides.

FEATURES
1. Post-game review (main feature), for the player's own matches: up to three improvement areas per game, each linked to a number and a moment in the game, plus one positive point. Trends over 20+ games: CS/min, gold and CS difference at 10 and 15 minutes, deaths, vision, kill and objective participation, damage.
2. Aggregated champion statistics per patch and rank group: win, pick and ban rates, common builds, matchups, synergies. Only aggregates are displayed, never individual players. No MMR or ELO calculation.
3. Draft helper: reads the current picks and bans and suggests about five champions for the player's role, with reasons. It never shows or identifies other players, and never picks, bans or locks in anything.
4. In-game overlay: a separate transparent window using only the Live Client Data API, polled at most once per second. It would show the game timer, Dragon and Baron respawn times computed from kill events, estimated resource differences based on visible scoreboard data, and two or three item options with a short reason for each. No tracking of enemy summoner spells, ultimates or abilities, and no power spike alerts. No memory reading, injection, screen capture, input simulation or game file modification.

RIOT APIS USED (server side only)
- ACCOUNT-V1: Riot ID to PUUID
- SUMMONER-V4: summoner by PUUID
- LEAGUE-V4: player rank, and league entries to sample ranked matches for aggregates
- MATCH-V5: match IDs, match details, timelines
- CHAMPION-MASTERY-V4: champion mastery by PUUID
- Data Dragon: static data

LEAGUE CLIENT API (LCU), read-only
- GET /lol-summoner/v1/current-summoner: suggest the logged-in Riot ID during setup
- GET /lol-gameflow/v1/gameflow-phase and /lol-gameflow/v1/session: detect game start, game end and queue
- GET /lol-champ-select/v1/session: picks, bans and the player's own role
- GET /lol-game-settings/v1/game-settings: check borderless mode
The same data may be received through the client's local WebSocket events. To connect, the app reads the port and token from the client's local lockfile. It never sends write requests.

SECURITY AND DATA
The API key is stored only on my backend and on my own computer for the statistics collector. It is never shipped in the app, committed to Git or logged. Rate limits and Retry-After headers are respected. Data stored per player: Riot ID, PUUID, rank and match data for their own review, deleted on request. The app displays the Riot non-affiliation notice and uses no Riot logo.

QUESTIONS
1. Access is limited to my friends with free personal invitation codes, only to keep the group small. Is this compatible with the rule about "exclusive access"?
2. Is the read-only LCU use described above acceptable?
3. Are the overlay features in point 4 acceptable under a personal key? If any of them is not, I will remove it. The other features do not depend on it.
```
