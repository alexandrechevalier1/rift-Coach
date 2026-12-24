# Phase 1 : prototype d'overlay (plan détaillé)

Objectif : prouver qu'un overlay Tauri s'affiche au-dessus du jeu sur Windows et macOS, et qu'il respecte les plafonds de performance. Aucune fonctionnalité de coaching dans cette phase.

## Arborescence du dépôt (cible)

Les dossiers marqués *(phase N)* ne sont créés qu'à cette phase. En phase 1, seuls `apps/desktop`, `tools/perf`, `.github` et `docs` existent.

```
coach-lol/
├─ CLAUDE.md
├─ package.json              # workspaces npm (npm est déjà installé, pas de pnpm)
├─ tsconfig.base.json
├─ .github/workflows/
│  ├─ ci.yml                 # typage, tests TS, clippy + tests Rust (Linux, à chaque push)
│  └─ build-desktop.yml      # builds Windows + macOS arm64 (manuel ou sur tag)
├─ apps/desktop/
│  ├─ src/
│  │  ├─ main-window/        # fenêtre principale (profil, bilan…)
│  │  ├─ overlay/            # fenêtre overlay, rendu minimal
│  │  └─ i18n/fr.json
│  └─ src-tauri/
│     ├─ certs/riotgames.pem
│     ├─ capabilities/       # permissions Tauri par fenêtre
│     └─ src/
│        ├─ main.rs
│        ├─ live_client.rs   # client HTTPS 127.0.0.1:2999, polling ≤ 1/s
│        ├─ game_watcher.rs  # états : hors partie → en partie → fin
│        ├─ overlay.rs       # création de la fenêtre, traversée des clics, réglages macOS
│        ├─ hotkeys.rs
│        ├─ recorder.rs      # (dev) enregistrement des réponses pour le simulateur
│        └─ lcu/             # (phase 2) interface + implémentation LCU
├─ packages/
│  ├─ shared/                # (phase 2) types partagés app / serveur / collecteur
│  ├─ engines/               # (phase 3) moteurs purs TS : timers, build, draft, bilan
│  └─ game-data/             # (phase 4) durées d'objectifs par patch, tags de champions
├─ server/                   # (phase 2) Worker Cloudflare + D1
├─ collector/                # (phase 5) collecteur Node
├─ simulator/                # (phase 4) rejoue les enregistrements anonymisés
├─ tools/perf/
│  ├─ measure.ps1            # Windows
│  ├─ measure.sh             # macOS
│  └─ README.md              # protocole de mesure
└─ docs/
```

Choix important : le Rust reste mince (fenêtres, réseau local, TLS, raccourcis). Toute la logique métier ira en TypeScript pur, testable sans Tauri et partagée avec le serveur. Tu pourras donc la lire et la modifier toi-même.

## Étapes

1. **Initialisation** : `git init`, workspaces npm, app Tauri 2 + React + Vite + TS (gabarit officiel), Vitest, `cargo clippy`. Premier commit.
2. **Client de l'API locale (Rust)** : `reqwest` avec `rustls`, `riotgames.pem` comme seule racine de confiance, et uniquement pour `127.0.0.1:2999`. Hors partie : une tentative toutes les 5 s (connexion refusée, coût quasi nul). En partie : `GET /liveclientdata/gamestats` une fois par seconde. En phase 2, la détection passera par les événements `gameflow` de la LCU.
3. **Filtre de mode** : overlay visible seulement si `mapNumber == 11` et `gameMode == "CLASSIC"`. Un réglage développeur autorise l'Outil d'entraînement pour les tests.
4. **Fenêtre overlay** : transparente, sans bordure, toujours au premier plan, absente de la barre des tâches, sans prise de focus, traversée par les clics. Un raccourci affiche ou masque l'overlay, un autre passe en mode déplacement (les clics sont alors captés et une poignée apparaît). La position est enregistrée dans le dossier de données de l'app.
   - macOS : niveau de fenêtre au-dessus d'un jeu en plein écran et `collectionBehavior` adapté, par appel natif si Tauri ne l'expose pas. L'app passe en mode « accessoire » (pas d'icône dans le Dock) pendant la partie, pour ne pas voler le focus.
5. **Cycle de vie** : icône dans la zone de notification (barre de menus sur Mac) pour rouvrir ou quitter. La fenêtre principale est **détruite** au début de la partie et recréée à la fin. L'app ne se ferme pas quand il n'y a plus de fenêtre.
6. **Premier lancement** : écran qui explique le mode fenêtré sans bordure, avec la mention légale Riot.
7. **Enregistreur (dev uniquement, désactivé par défaut)** : sauvegarde `allgamedata` toutes les 10 s, Riot ID remplacés par des alias. Il sert à constater les événements réellement émis (Larves, Atakhan…). Il est désactivé pendant les mesures de performance.
8. **Scripts de mesure** :
   - Windows (`measure.ps1`, PowerShell, sans dépendance) : un échantillon par seconde sur le processus de l'app et tous ses descendants `msedgewebview2.exe`. Il produit la RAM (working set et mémoire privée), le CPU rapporté au total de la machine, un CSV, et un résumé moyenne / p95 / max comparé au budget (OK / DÉPASSÉ).
   - macOS (`measure.sh`) : la même chose avec `ps`. Les processus WebKit n'étant pas des enfants directs de l'app, le script les repère par différence avant et après le lancement. Cette méthode est à valider sur le M1.
   - FPS Windows : PresentMon (outil open source Microsoft/Intel, qui lit les événements système sans toucher au jeu). Protocole : Outil d'entraînement, caméra fixe, 3 × 60 s sans overlay puis 3 × 60 s avec, comparaison de la moyenne et du 1 % bas.
   - FPS macOS : pas d'équivalent simple et gratuit. On relève à la main le compteur du jeu (Ctrl+F) avec le même protocole. La mesure est moins précise : je le signalerai dans les résultats.
9. **CI** : `ci.yml` à chaque push (Linux, le moins coûteux). `build-desktop.yml` à la demande : installeur Windows (NSIS) et `.dmg` macOS arm64 avec signature ad hoc, publiés comme artefacts.
10. **Bilan de phase** : tableau des mesures (Windows mesuré chez toi, macOS sur le M1), ce qui a été testé et ce qui ne l'a pas été.

## Comment tu valideras

1. Windows : installer l'artefact, passer le jeu en « Sans bordure », lancer une partie d'entraînement, vérifier que le chronomètre est juste, que les clics traversent, que les raccourcis marchent et que le jeu ne perd pas le focus. Lancer `measure.ps1` pendant 10 min, puis le protocole PresentMon.
2. macOS M1 : même chose avec le `.dmg` (« Ouvrir quand même » dans Réglages Système), `measure.sh` et le compteur FPS du jeu.
3. Critère : overlay visible au-dessus du jeu sur les deux OS, et les trois plafonds respectés. Sinon, je te présente les mesures et les options (dont un overlay natif sans WebView) avant d'aller plus loin.

## Résultats

Essai du 24/12/2026, Windows, vrai jeu (Outil d'entraînement), version 0.1.2.

| Point | Résultat |
|---|---|
| Overlay au-dessus du jeu | OK |
| Chronomètre calé sur celui du jeu | OK |
| Afficher, masquer, déplacer, position enregistrée | OK (la 0.1.1 ne réagissait pas en jeu, voir phase-0.md, 1.4) |
| Fin de partie | OK : l'overlay se ferme et la fenêtre principale revient. Le chronomètre continue pendant l'écran de victoire, tant que le jeu tourne |
| CPU, 1 min en partie | 0,07 % en moyenne, max 0,73 % (plafond 2 %) |
| RAM propre aux processus | 84 Mo max (plafond 250 Mo) |
| RAM totale, mémoire partagée comptée plusieurs fois | 379 Mo max : dépasse 250 Mo. Le choix de la mesure qui fait foi reste à faire |
| FPS (2560 × 1440, très élevé, fenêtré) | Environ 273 sans plafond, stable à 144 avec. Alexandre estime la variation entre 2 et 5 %, sans gêne en jeu. Pas de comparaison mesurée : le plafond de 2 % n'est donc pas confirmé |

L'enregistreur était actif pendant la mesure, qui n'a duré qu'une minute.

Reste à faire sur Windows : une vraie partie normale ou classée, et une mesure de 10 min. Mesurer les FPS avec PresentMon si un ami constate une baisse.

macOS : la version compile, mais l'essai est reporté, faute de Mac disponible. L'affichage au-dessus du jeu en plein écran reste à prouver.
