# Coach LoL : prompt de démarrage pour Claude Code

Tu vas construire avec moi une application de bureau qui coache des joueurs de League of Legends. Ce document est la spécification de référence. Lis-le en entier avant d'écrire du code, puis suis la section « Démarrage » à la fin.

## 1. Contexte

- **Utilisateurs** : moi et quelques amis. Usage privé, gratuit, aucune commercialisation prévue.
- **Niveaux** : de Fer à Master, tous rôles. Les conseils doivent s'adapter au rang et au rôle du joueur.
- **Plateformes** : Windows 10/11 et macOS (Apple Silicon, machine de test : MacBook M1).
- **Mode de jeu visé en V1** : Faille de l'invocateur (classées solo/duo et flex, normales). Région par défaut EUW, modifiable. Dans les autres modes, l'overlay reste masqué.
- **Langue** : interface en français, textes isolés dans des fichiers de traduction.
- **Priorité n°1** : ne pas dégrader les performances en jeu.
- **Mon profil** : développeur full-stack (React/TypeScript, C#, Python). Je ne connais pas Rust : commente les parties Rust non évidentes et garde-les simples.

## 2. Règles non négociables (Riot)

Ces règles priment sur toute demande de fonctionnalité, y compris les miennes. Si une idée les enfreint, dis-le et propose une alternative.

1. **Sources de données autorisées, et rien d'autre** :
   - Live Client Data API (`https://127.0.0.1:2999`), pendant la partie ;
   - API locale du client LoL (LCU), pour la draft ;
   - API web officielle de Riot ;
   - Data Dragon, pour les données statiques.
2. **Interdits techniques** : lecture de la mémoire du jeu, injection, hook graphique, lecture de l'écran ou OCR, simulation d'entrées clavier/souris dans le jeu, modification des fichiers du jeu.
3. **Interdits fonctionnels** :
   - aucun timer ni suivi des sorts d'invocateur, ultimes ou compétences des ennemis, même déclenché manuellement ;
   - aucune alerte de power spike ennemi ;
   - aucun ordre donné au joueur pendant la partie (« va gank top », « focus le farm ») ;
   - aucune information que le joueur ne pourrait pas voir lui-même en jeu ;
   - aucune identification ni analyse des joueurs masqués pendant la sélection des champions ;
   - aucun calcul de MMR ou d'ELO.
4. **Toujours proposer plusieurs options** pour les builds et les champions, avec la raison de chacune. Le joueur décide.
5. **Clé API Riot** : jamais dans l'application, le dépôt Git ou les logs. Elle reste côté serveur.
6. Afficher la mention légale de non-affiliation exigée par Riot, et ne pas utiliser son logo.

Avant de coder, relis les règles à jour :
- https://developer.riotgames.com/docs/lol
- https://developer.riotgames.com/docs/portal
- https://developer.riotgames.com/policies/general

Si elles contredisent ce document, elles gagnent : signale-le-moi.

## 3. Stack

- **Application** : Tauri 2. Rust pour la partie système et la collecte de données, React + TypeScript + Vite pour l'interface.
- **Stockage local** : SQLite.
- **Serveur** : TypeScript sur Cloudflare Workers + D1, dans les limites de l'offre gratuite. Vérifie ces limites avant de t'engager.
- **Collecteur de méta** : script TypeScript (Node) indépendant, lancé sur mon PC. Il publie des agrégats vers le serveur.
- **Organisation** : monorepo avec types partagés entre application, serveur et collecteur.
- **Builds** : GitHub Actions pour Windows et macOS, car je développe sous Windows et ne peux pas compiler la version Mac chez moi.

Reste sur cette stack, sauf si le prototype de la phase 1 prouve qu'elle ne tient pas le budget de performance.

### Budget de performance en partie

Mesuré sur tous les processus de l'application, WebView comprise :

| Mesure | Cible | Plafond |
|---|---|---|
| RAM | 150 Mo | 250 Mo |
| CPU (moyenne, total machine) | < 1 % | 2 % |
| Perte de FPS moyenne | non mesurable | 2 % |
| Interrogation de l'API locale | 1 fois/s | 1 fois/s |

Moyens attendus : fenêtre principale détruite pendant la partie, aucun calcul lourd ni téléchargement en jeu, pas d'animation continue, rendu uniquement quand une valeur affichée change.

## 4. Fonctionnalités

### 4.1 Profil et connexion

- Pas de connexion officielle Riot (RSO) en V1 : elle demande une clé de production.
- Le joueur saisit son Riot ID (`Pseudo#TAG`) et sa région. Si le client LoL est ouvert, propose le compte détecté.
- Rang, rôles joués, champions et historique sont récupérés automatiquement. Ne les demande jamais au joueur.
- Accès au serveur par code d'invitation personnel et révocable, stocké dans le trousseau du système.
- Plusieurs profils possibles. L'application ne demande jamais de mot de passe Riot.
- Les PUUID dépendent de la clé API utilisée : conserve aussi le Riot ID, et prévois une resynchronisation si la clé change.

### 4.2 Overlay en partie

**Comportement** : fenêtre transparente, toujours au premier plan, traversée par les clics. Raccourcis configurables pour afficher/masquer et passer en mode déplacement. Position et modules affichés mémorisés. Le jeu doit être en mode fenêtré sans bordure : détecte le problème ou explique-le au premier lancement.

**Modules, tous désactivables** :

1. **Objectifs neutres** : temps avant réapparition de Dragon, Baron et autres objectifs épiques, calculés à partir des événements de l'API locale. Les durées sont dans un fichier de configuration versionné par patch. Pas de timer pour les camps normaux si l'API ne fournit pas leur mort : n'invente rien.
2. **Écart de ressources** : avance ou retard par rapport à l'adversaire de lane et entre équipes. L'or adverse n'étant pas fourni, estime-le avec la valeur des objets visibles, et affiche aussi CS, niveau et KDA. Marque toujours ces valeurs comme des estimations.
3. **Build adaptatif** : 2 ou 3 options pour le prochain objet, chacune avec une raison courte (« anti-soin », « résistance magique : 60 % de leur or est sur l'AP »).
   - Entrées : champion et rôle, objets actuels, or disponible, compositions, répartition AD/AP adverse, soins, tanks.
   - Détecte une menace dominante quand un ennemi concentre une part anormale de l'or estimé et des kills de son équipe, puis fais remonter les réponses adaptées. Le seuil est configurable.
   - Moteur à règles déterministe et testable, appuyé sur les builds fréquents du patch. Pas de LLM en partie.

Les conseils du type « farm ou teamplay » vont dans le bilan d'après-partie. En jeu, l'overlay montre des faits, pas des consignes.

### 4.3 Draft

- Lecture de la sélection en cours via la LCU. Cette API n'étant pas officiellement prise en charge, isole-la derrière une interface. Si elle échoue, l'utilisateur saisit les champions à la main.
- Propose environ 5 champions pour le rôle du joueur, en priorité dans ceux qu'il maîtrise, avec le détail du score :
  - équilibre AD/AP de l'équipe ;
  - engage, frontline, contrôle, dégâts soutenus, poke, scaling ;
  - matchup de lane et synergies ;
  - force dans le patch pour son groupe de rang ;
  - expérience du joueur sur le champion.
- Mets à jour après chaque pick ou ban et n'affiche jamais les joueurs, seulement les champions.
- Ne verrouille ni ne sélectionne jamais un champion à la place du joueur.

### 4.4 Bilan hors partie

- **Après chaque partie** : 3 axes d'amélioration maximum, chacun relié à un chiffre et à un moment de la partie, avec une action concrète. Ajoute un point positif.
- **Tendances sur 20 parties ou plus** : CS/min, écart d'or et de CS à 10 et 15 minutes, morts (nombre et moments), vision, participation aux kills et aux objectifs, dégâts. Compare avec le même rôle et le même groupe de rang.
- **Répondre à la question « où gagner des ressources ? »** : farm, plaques et tours, objectifs, ou combats, d'après les données du joueur.
- **Champions à apprendre** : 2 ou 3 suggestions justifiées, avec deux modes : « suivre la méta » et « couvrir le plus de situations » (combler les manques du pool : type de dégâts, engage, matchups difficiles).
- Si l'échantillon est trop faible, dis-le au lieu de conclure.

### 4.5 Données de méta

- Collecte de parties classées par patch, via l'API web, sur 4 groupes : Fer-Argent, Or-Platine, Émeraude-Diamant, Master et plus.
- Respecte les limites de la clé personnelle (20 requêtes/s et 100 requêtes/2 min par région) et les en-têtes de réponse. La collecte doit pouvoir être arrêtée et reprise.
- Calcule par champion, rôle, groupe et patch : victoires, sélections, bannissements, builds, matchups, synergies. Affiche toujours la taille d'échantillon, lisse les petits échantillons et élargis au groupe de rang supérieur ou inférieur si nécessaire.
- Seuls les agrégats sont publiés. Nouveau patch : données statiques mises à jour automatiquement, et utilisation du patch précédent, signalée à l'écran, tant qu'il n'y a pas assez de parties.

### 4.6 LLM (option, après la V1)

Tout doit fonctionner sans LLM. Prévois seulement une interface pour qu'un petit modèle reformule plus tard le bilan d'après-partie à partir des chiffres déjà calculés. Désactivé par défaut, appelé depuis le serveur, avec un plafond de dépense mensuel.

## 5. Qualité

- Application utilisable hors ligne avec les dernières données en cache.
- Aucune panne d'API ne doit bloquer l'application ni gêner le jeu. En cas de donnée manquante, masque le module concerné.
- **Simulateur** : enregistre de vraies réponses de l'API locale et de la LCU, anonymise-les, puis rejoue-les pour développer et tester sans lancer de partie.
- Tests automatisés sur les moteurs de build, de draft, de bilan et de timers.
- Certificat local : utilise le certificat racine de Riot. N'ignore jamais les erreurs TLS pour un hôte distant.
- Ne présente jamais une hypothèse sur une API comme un fait : vérifie avec la documentation ou une vraie réponse.

## 6. Phases

Arrête-toi à la fin de chaque phase, montre-moi comment la tester, et attends mon accord avant de continuer.

| Phase | Contenu | Validée quand |
|---|---|---|
| 0. Cadrage | Vérification des règles et API, structure du dépôt, `CLAUDE.md` court, texte de demande de clé personnelle Riot (en anglais, mentionnant l'usage de la LCU) | J'ai validé le plan |
| 1. Prototype d'overlay | Fenêtre transparente avec chronomètre de partie, builds Windows et macOS, script de mesure des performances | L'overlay s'affiche au-dessus du jeu sur les deux OS et respecte les plafonds |
| 2. Socle | Serveur, codes d'invitation, profil par Riot ID, historique | Un ami peut installer l'application et voir son profil |
| 3. Bilan | Bilan d'après-partie et tendances, sans comparaison au rang | Le bilan de 5 vraies parties est juste et utile |
| 4. Overlay utile | Objectifs, écart de ressources, build adaptatif à règles | Une partie complète sans erreur, dans le budget |
| 5. Méta | Collecteur, agrégats, comparaison au rang | Les agrégats du patch sont publiés et utilisés |
| 6. Draft | Suggestions de champions et champions à apprendre | Une vraie draft suivie en direct, plus la saisie manuelle |

La phase 1 est décisive. Si l'overlay macOS est impossible ou si les plafonds sont dépassés, présente-moi les mesures et les options (par exemple un overlay natif en Rust sans WebView) avant de poursuivre.

## 7. Méthode de travail

- Petits commits clairs. Lance les tests et le typage avant d'annoncer qu'une étape est finie.
- Dis clairement ce que tu as testé, ce que tu n'as pas pu tester (notamment sur Mac) et ce que je dois vérifier moi-même.
- Pas de dépendance ajoutée sans utilité nette. Pas de fonctionnalité hors spécification sans me demander.
- Aucun service payant sans mon accord.
- Explique-moi les choix importants simplement, en français. Code et noms de variables en anglais.

## Démarrage

Commence par la phase 0, sans écrire de code applicatif :

1. Vérifie les règles Riot et les API citées, puis liste ce qui contredit cette spécification ou reste incertain.
2. Propose l'arborescence du dépôt et le plan détaillé de la phase 1.
3. Liste ce que je dois faire moi-même : comptes, clés, installations.
4. Pose-moi uniquement les questions qui bloquent, puis attends mon accord.
