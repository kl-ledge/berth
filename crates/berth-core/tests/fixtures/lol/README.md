# League client fixtures

Recorded on 2026-12-12 from the local League of Legends client (LCU API) and anonymised. JSON is kept compact, as the client wrote it.

| File | Route |
| --- | --- |
| `summoner.json` | `/lol-summoner/v1/current-summoner` |
| `ranked.json` | `/lol-ranked/v1/current-ranked-stats` |
| `matches.json` | `/lol-match-history/v1/products/lol/current-summoner/matches?begIndex=0&endIndex=49`, cut to 25 games |
| `champions.json` | `/lol-game-data/assets/v1/champion-summary.json`, cut to the champions of those games (plus id -1) |
| `ranked-master.json` | `ranked.json` with the solo entry set to MASTER, division `NA`, 210 LP |
| `ranked-unranked.json` | `ranked.json` with the solo and flex entries unranked (empty tier, 0 games) and `isProvisional` set to `true` on them, as the real client gives a never-played queue |
| `matches-empty.json` | `matches.json` with an empty `games.games` |

## What was rewritten

- Identity: `gameName` is `Joueur1`, `tagLine` is `TEST`, `puuid` is `puuid-1`, `summonerId`, `accountId` and `currentAccountId` are `1`, `profileIcon` and `profileIconId` are `1`. `displayName`, `internalName`, `summonerName` and `matchHistoryUri` were empty in the capture and stay empty.
- Queues: the captured history only had queues 400, 440 and 2400. In `matches.json`, 11 games are set to 420 (solo), 9 are 440 (flex, left as captured) and 5 are set to 450 with `gameMode` `ARAM` and `mapId` 12. The games themselves (stats, champions, timestamps) are real, newest first by `gameCreation`. Queue ids were reassigned for coverage, so the `mapId` and `gameMode` of the relabelled games are not meaningful (the five games labelled 420 that carry `mapId` 12 are among them).
- Rank: `ranked.json` solo is PLATINUM II, 64 LP (52 wins, 47 losses); flex is GOLD IV, 12 LP (31 wins, 29 losses). The highest-entry fields follow the solo entry. These values are not the player's.
- Match identity: every `gameId` is replaced by 1000001, 1000002, … (newest first), and every `gameCreation` is shifted 60 days into the past, with `gameCreationDate` rewritten to match. A real `gameId` on EUW1 is a public key to the match and its players, so none is kept. No other field of the file identifies a match or an account.
