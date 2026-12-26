# Coach LoL

App de bureau (Tauri 2 + React/TS) qui coache des joueurs LoL. Usage privé, quelques amis. Spécification de référence : `docs/spec.md`. Cadrage et écarts avec les règles Riot : `docs/phase-0.md`.

## Règles Riot (priment sur tout)
- Sources de données : Live Client Data API (127.0.0.1:2999), LCU (lecture seule), API web Riot (via le serveur uniquement), Data Dragon. Rien d'autre.
- Interdit : lecture mémoire, injection, hook graphique, capture d'écran/OCR, simulation d'entrées, modification des fichiers du jeu (y compris `game.cfg`).
- Interdit : timers de sorts/ultimes/compétences ennemis, alertes de power spike, ordres au joueur en partie, info invisible en jeu, analyse des joueurs masqués, MMR/ELO.
- Builds et champions : toujours plusieurs options avec une raison chacune.
- Clé API Riot : jamais dans l'app, le dépôt ou les logs.
- TLS : certificat racine Riot (`riotgames.pem`) pour 127.0.0.1. Jamais d'erreur TLS ignorée pour un hôte distant.

## Performance en partie (plafonds)
RAM 250 Mo (tous processus, WebView comprise), CPU 2 % machine, FPS −2 %, API locale 1 fois/s maximum. Fenêtre principale détruite en partie, pas d'animation continue, rendu seulement si une valeur affichée change.

## Organisation
- Rust (`apps/desktop/src-tauri`) : mince. Fenêtres, polling, TLS, raccourcis, stockage. Commenter tout ce qui n'est pas évident (le propriétaire ne connaît pas Rust).
- Logique métier en TypeScript pur et testé (`packages/engines`, à créer en phase 3), sans dépendance à Tauri.
- Serveur (`server`, à créer en phase 2) : proxy mince, 10 ms de CPU par requête, ne décode pas les JSON de parties.
- Code et noms en anglais. Interface en français via `apps/desktop/src/i18n`. Explications au propriétaire en français.

## Méthode
- Petits commits. Typage + tests avant d'annoncer une étape finie.
- Dire ce qui a été testé, ce qui ne l'a pas été (surtout macOS), ce que le propriétaire doit vérifier.
- Ne jamais présenter une hypothèse sur une API comme un fait : doc ou vraie réponse enregistrée.
- Pas de nouvelle dépendance ni de fonctionnalité hors spec sans accord. Aucun service payant.
- S'arrêter à la fin de chaque phase et attendre l'accord.
