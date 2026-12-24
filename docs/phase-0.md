# Phase 0 : cadrage

Vérification faite le 22/12/2026 sur les pages Riot, Cloudflare et GitHub listées en fin de document. Dernière version de Data Dragon à cette date : `16.24.1`.

Légende : **[Vérifié]** = lu dans une documentation officielle. **[Source secondaire]** = blog ou article, non confirmé par Riot. **[À vérifier]** = hypothèse à confirmer avec une vraie réponse d'API ou un essai en jeu.

## 1. Écarts entre la spécification et les règles Riot

### 1.1 Overlay en direct et clé personnelle : risque principal

- **[Vérifié]** Dans la liste « Examples of Approved Use Cases for Personal Keys », le seul cas d'overlay est : *« Game overlays that provide static data that is available prior to the game. »*
- **[Vérifié]** Parmi les cas refusés : *« Products may not provide any game-session-specific information that would be previously unknown to the player. »* et *« Apps that dictate player decisions. »*
- **[Vérifié]** Toute application destinée à des joueurs doit être enregistrée, même si elle n'utilise que des API locales : *« If your product serves players, you must register it with us regardless of whether or not your product uses official documented APIs. »*
- Aucune page ne mentionne les timers d'objectifs, l'écart d'or ou les suggestions d'objets en partie. Ce n'est ni autorisé ni interdit noir sur blanc.

**Conséquence.** Les trois modules de 4.2 (objectifs, écart de ressources, build adaptatif) sortent du cas « données statiques » listé pour les clés personnelles. Mon interprétation, à faire valider par Riot : ils ne révèlent rien d'inconnu, puisque tout vient de ce que le client affiche déjà (fil des événements, tableau Tab).

**Proposition.**
1. Décrire honnêtement les trois modules dans la demande de clé (voir [riot-key-application.md](riot-key-application.md)) et demander une confirmation explicite.
2. Si Riot refuse, garder un overlay limité aux données d'avant-partie (builds fréquents du patch, rappel du plan choisi en draft) et basculer le reste dans le bilan d'après-partie.
3. La phase 1 (chronomètre de partie) ne pose pas de problème : le temps de jeu est affiché par le jeu.

À vérifier par toi en jeu, pour appuyer la demande : est-ce que le jeu affiche lui-même le temps avant réapparition du Dragon et du Baron (tableau Tab ou icônes en haut de l'écran) ? Si oui, le module 1 n'ajoute aucune information.

### 1.2 Règles de jeu (« Game Integrity ») : la spécification est plus stricte, donc compatible

| Règle de la spec | Texte Riot | Statut |
|---|---|---|
| Pas de timer d'ultime ennemi | « tracking enemy ultimate cooldowns » cité comme exemple interdit | **[Vérifié]** identique |
| Pas de timer de sorts d'invocateur | Pas dans la doc. Des apps les ont retirés en 2025 | Spec plus stricte, OK |
| Pas d'ordre au joueur | « Apps that dictate player decisions » refusées | **[Vérifié]** identique |
| Plusieurs options de build | « may highlight decisions […] and give multiple choices » | **[Vérifié]** identique |
| Pas de MMR/ELO | « Prohibited alternatives include MMR or ELO calculators » | **[Vérifié]** identique |
| Joueurs masqués en draft | « cannot identify or analyze players who are deliberately hidden by the game » | **[Vérifié]** Riot est plus large : pas seulement la draft, partout |
| Taux de victoire | Interdits seulement pour les Augments et les objets d'Arène | Sans effet (Faille uniquement) |

### 1.3 API locale du client (LCU)

- **[Vérifié]** *« This service is not officially supported for use with third party applications. »* Aucune garantie de stabilité ni d'annonce des changements.
- **[Vérifié] Obligation non prévue dans la spec** : déclarer dans le portail les endpoints LCU utilisés et leur usage. La demande de clé les liste.
- **[Vérifié]** La FAQ Vanguard indique que les apps qui utilisent la LCU et les API en jeu doivent continuer à fonctionner.
- **[À vérifier]** Pour se connecter à la LCU, il faut lire le fichier `lockfile` du dossier d'installation (port et jeton). C'est une lecture, pas une modification, et c'est la méthode standard. Mais ce n'est pas l'une des quatre sources listées en 2.1. Je considère cette lecture comme faisant partie de l'accès à la LCU. Dis-moi si tu n'es pas d'accord.

### 1.4 Live Client Data API

- **[Vérifié]** Base `https://127.0.0.1:2999`, certificat racine `https://static.developer.riotgames.com/docs/lol/riotgames.pem`. La doc propose aussi `--insecure` : on ne le fera pas.
- **[Vérifié]** La doc recommande d'appeler les endpoints ciblés (`gamestats`, `playerlist`, `eventdata`…) plutôt que `allgamedata` quand c'est possible.
- **[Vérifié]** Les joueurs sont identifiés par `riotId`, qui remplace `summonerName`.
- **[Vérifié, incomplet]** L'exemple officiel d'événements ne contient que : `GameStart`, `MinionsSpawning`, `FirstBrick`, `TurretKilled`, `InhibKilled`, `DragonKill` (avec `DragonType`, `Stolen`), `HeraldKill`, `BaronKill`, `ChampionKill`, `Multikill`, `Ace`. **Aucun événement pour les Larves du Néant ni pour Atakhan.** C'est un exemple ancien, pas une spécification : il faut enregistrer de vraies parties pour savoir ce qui est émis. Sans événement, pas de timer (règle « n'invente rien »).
- **[À vérifier]** Le nom d'hôte présent dans le certificat local, le fonctionnement en Outil d'entraînement et le format exact de `gameMode` dans ce mode. Ces points seront vérifiés au premier essai de la phase 1.
- **[Vérifié en jeu le 24/12/2026, Windows, Outil d'entraînement]** Le certificat racine de Riot suffit pour se connecter à `127.0.0.1`, sans rien désactiver. Dans ce mode, `gameMode` vaut `PRACTICETOOL` et `mapNumber` vaut `11`. Un dragon tué donne `{"EventName":"DragonKill","DragonType":"Chemtech","EventTime":803.1,"KillerName":…,"Assisters":[],"Stolen":"False"}` (`Stolen` est un texte, pas un booléen). `BaronKill`, `HeraldKill`, `TurretKilled` et `FirstBrick` ont aussi été reçus, avec leur heure exacte. `InhibKilled` aussi, et `GameEnd` avec `Result: "Win"` à la fin. Larves et Atakhan : pas encore observés. Après un redémarrage de l'app en pleine partie, l'API renvoie tous les événements depuis le début.
- **[Vérifié en jeu le 24/12/2026, Windows]** Quand le jeu est au premier plan, les raccourcis réservés par les autres applications (`RegisterHotKey`) ne se déclenchent pas, alors que l'état des touches reste lisible. Sous Windows, l'app lit donc l'état des seules touches de ses raccourcis (`GetAsyncKeyState`), uniquement quand l'overlay est ouvert.
- **[Vérifié]** L'API Replay demande de modifier `game.cfg`, ce qui est interdit par la spec. On ne l'utilisera pas.
- L'API locale ne fournit pas l'identifiant de file d'attente (classée, normale…). Pour filtrer les modes, on combine `gameMode`/`mapNumber` (API locale) et la file donnée par la LCU (`gameflow`).

### 1.5 Clé API, PUUID et limites

- **[Vérifié]** Clé de développement : expire toutes les 24 h, interdite pour un produit utilisé par d'autres. Clé personnelle : « yourself and a small group », 20 req/s et 100 req/2 min **par région**, **jamais augmentée**. Aucune date d'expiration n'est indiquée pour la clé personnelle.
- **[Vérifié]** Interdit d'utiliser une clé personnelle pour un usage public, y compris une bêta ouverte. Rester à « moi et quelques amis » est donc une contrainte durable.
- **[Vérifié]** Une seule clé par produit. **Le collecteur et le serveur partagent donc la même clé et le même quota.**
- **[Vérifié]** En cas de 429, il faut s'arrêter pendant la durée donnée par `Retry-After`, sous peine de désactivation. Les en-têtes `X-App-Rate-Limit(-Count)` et `X-Method-Rate-Limit(-Count)` ne sont pas décrits dans la page du portail : **[À vérifier]** sur une vraie réponse.
- **[Source secondaire]** Les PUUID chiffrés sont propres à chaque projet ou clé : un PUUID obtenu avec la clé de développement ne marchera pas avec la clé personnelle. Le renouvellement d'une même clé ne les change pas. La resynchronisation prévue par la spec (à partir du Riot ID) est donc nécessaire. Corollaire : **le PUUID renvoyé par la LCU n'est pas celui de l'API web.** On passera toujours par le Riot ID.
- **[Vérifié]** Il faut afficher le Riot ID (`Pseudo#TAG`), pas le nom d'invocateur.

**Contradiction mineure (clé côté serveur).** La spec dit que la clé « reste côté serveur », mais le collecteur tourne sur ton PC et en a besoin. Proposition : le collecteur lit la clé dans une variable d'environnement ou un fichier `.env.local` hors Git, et la masque dans ses logs. La clé n'est jamais dans l'application distribuée.

**Contrainte de volume pour la méta (4.5).** `match-v5` passe par la route régionale `europe`, dont le quota est partagé avec le serveur. En réservant environ 60 req/2 min au collecteur, on obtient environ 40 000 requêtes par jour s'il tourne 24 h/24. Une partie coûte 1 requête, ou 2 si on veut l'ordre d'achat des objets (timeline). Ordre de grandeur : 10 000 à 30 000 parties par jour selon le temps de fonctionnement. C'est suffisant pour les taux de victoire par champion, rôle et groupe. C'est trop peu pour des matchups fiables par groupe de rang, sauf pour les plus joués : le lissage et l'élargissement aux groupes voisins prévus par la spec seront souvent utilisés. Le quota étant par région, collecter aussi sur EUNE (même route `europe`) n'apporte rien. Collecter sur NA ou KR multiplierait le volume, mais avec une méta différente : à décider en phase 5.

### 1.6 Mentions légales et marque

- **[Vérifié]** Texte obligatoire, visible par les joueurs : *« [Nom du produit] is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc. »* (On le traduira dans l'interface, en gardant l'anglais à côté.)
- **[Vérifié]** Logos du kit presse seulement si c'est inévitable. Le produit ne doit pas ressembler aux jeux ou produits Riot. Le nom « Coach LoL » contient la marque « LoL ». Rien ne l'interdit explicitement, mais c'est un point que Riot peut relever : voir les questions.

### 1.7 Vanguard

- **[Source secondaire]** Depuis le 06/10/2026, Riot bloquerait par défaut la lecture mémoire par les apps inconnues. Les apps qui passent par l'API locale, la LCU et l'API web ne sont pas visées. Notre architecture n'est pas concernée.

## 2. Écarts avec la stack et l'infrastructure

### 2.1 Cloudflare, offre gratuite [Vérifié]

| Limite | Valeur | Effet sur la conception |
|---|---|---|
| Requêtes Worker | 100 000 / jour | Large |
| CPU par requête | **10 ms** | Le Worker ne doit pas analyser les JSON de parties (une timeline pèse environ 1 Mo). Il sert de proxy authentifié qui renvoie la réponse Riot sans la décoder. Les calculs se font dans l'application |
| Sous-requêtes | 50 par invocation | Une requête de l'app = un appel Riot |
| D1 : taille max d'une base | **500 Mo** | Pas de cache des timelines côté serveur. Cache local SQLite dans l'app |
| D1 : lignes écrites | **100 000 / jour** | Les agrégats de matchups (environ 100 000 lignes) ne tiennent pas en lignes SQL : on les publie en blocs JSON compressés (une ligne par patch × groupe × type, 2 Mo max par ligne) |
| D1 : lignes lues | 5 millions / jour | Large |
| Durable Objects (SQLite) | Disponibles en gratuit | Option si on doit coordonner le quota Riot entre amis. Au départ, `Retry-After` suffit |
| Cron Triggers | 5 par compte | Suffisant (mise à jour Data Dragon) |

Rien ne force à changer de stack. Il faut seulement que le serveur reste mince.

### 2.2 GitHub Actions [Vérifié, avec une source secondaire contradictoire]

- Dépôt **public** : minutes gratuites illimitées sur les runners standards.
- Dépôt **privé**, offre gratuite : 2 000 minutes par mois, mais une minute macOS compte ×10 et une minute Windows ×2. Un build Tauri macOS dure environ 10 à 15 min, ce qui permet environ 10 à 15 builds Mac par mois. Un blog parle d'un passage à un forfait en dollars en octobre 2026, non confirmé par GitHub.
- Proposition : dépôt privé, builds Mac déclenchés à la main ou sur tag, jamais à chaque commit. Tests et typage sur Linux (×1). Voir les questions.

### 2.3 Signature des applications

- Sans certificat payant : Windows affiche SmartScreen (« Informations complémentaires → Exécuter quand même »). macOS bloque l'app non notarisée : il faut passer par Réglages Système → Confidentialité et sécurité → « Ouvrir quand même ». Le compte Apple Developer coûte 99 $/an : **non prévu**, sauf accord de ta part.
- Sur Apple Silicon, une signature « ad hoc » suffit pour lancer l'app. Le bundler Tauri sait la faire.

### 2.4 Tauri 2 sur macOS [À vérifier en phase 1]

- La transparence, le « toujours au premier plan » et la traversée des clics (`set_ignore_cursor_events`) existent dans Tauri 2. Un changelog indique que `macOSPrivateApi` n'est plus nécessaire pour la transparence. Je le vérifierai sur la version utilisée.
- Point dur : rester au-dessus d'un jeu en plein écran macOS (Space dédié). Il faudra probablement régler le niveau de fenêtre et `collectionBehavior` (`fullScreenAuxiliary`, `canJoinAllSpaces`) par un appel natif, que Tauri n'expose pas forcément. C'est le premier risque technique de la phase 1.

## 3. Autres incertitudes à lever en cours de route

- **Mode d'affichage du jeu** : la LCU expose probablement les réglages du jeu (endpoint `lol-game-settings`), ce qui permettrait de détecter le mode plein écran exclusif. **[À vérifier]** En attendant, un écran d'explication au premier lancement.
- **Files « normales »** : Draft (400), Quickplay (490) ; Swiftplay (480) a des règles accélérées, donc des timers différents. Je propose par défaut : 400, 420, 440, 490, et l'exclusion de Swiftplay, de Clash (700) et des modes spéciaux. L'Outil d'entraînement reste activable en mode développeur pour les tests.
- **Nouvelle saison en janvier 2027** : les objectifs peuvent changer. C'est exactement pour ça que les durées vivent dans un fichier versionné par patch.
- **Classification des champions** (engage, frontline, poke, AD/AP) : Data Dragon ne donne que des tags grossiers (Tank, Mage…). Proposition : dériver la part AD/AP et une partie des rôles des statistiques de parties (dégâts physiques/magiques, temps de contrôle, dégâts subis), compléter par un fichier de tags maintenu à la main.
- **Délai d'approbation de la clé personnelle** : inconnu. La phase 2 (« un ami installe l'app ») en dépend. Il faut donc déposer la demande dès maintenant.

## Sources

- https://developer.riotgames.com/docs/lol
- https://developer.riotgames.com/docs/portal
- https://developer.riotgames.com/policies/general (mise à jour du 29/05/2025)
- https://developer.riotgames.com/docs/faqs
- https://static.developer.riotgames.com/docs/lol/liveclientdata_events.json
- https://static.developer.riotgames.com/docs/lol/queues.json
- https://developers.cloudflare.com/workers/platform/limits/
- https://developers.cloudflare.com/d1/platform/limits/
- https://developers.cloudflare.com/d1/platform/pricing/
- https://developers.cloudflare.com/durable-objects/platform/pricing/
- https://docs.github.com/en/billing/concepts/product-billing/github-actions
- Sources secondaires : https://riot-api-libraries.readthedocs.io/en/latest/ids.html, https://hexgate.app/blog/riot-third-party-apps/, https://senseos.gg/guides/league-of-legends/third-party-apps-after-memory-block/, https://lolnow.gg/riot-cracks-down-on-overlays-in-league-of-legends-a-long-overdue-clean-up/, https://github.com/tauri-apps/tauri/issues/9557
