# Mesurer les performances

Plafonds : RAM 250 Mo, CPU 2 % de la machine en moyenne, perte de FPS 2 %.

Avant de mesurer : utiliser la version installée (pas `npm run dev`), couper l'enregistreur, fermer la fenêtre principale, mettre le jeu en « Sans bordure ».

## RAM et CPU

- **Windows**, en partie, overlay affiché : `powershell -ExecutionPolicy Bypass -File tools\perf\measure.ps1 -Minutes 10`
- **macOS** : `tools/perf/measure.sh "/Applications/Rift Coach.app" 10`. Méthode à valider sur le M1.

Les relevés sont écrits dans `tools/perf/results/`, hors Git.

## FPS

Outil d'entraînement, même endroit, caméra fixe, FPS non plafonnés. Trois relevés de 60 s avec l'application quittée, puis trois avec l'overlay affiché. Comparer les moyennes et le 1 % bas.

- **Windows** : [PresentMon](https://github.com/GameTechDev/PresentMon), qui lit les événements du système sans toucher au jeu.
- **macOS** : relever à la main le compteur du jeu (Ctrl+F). Moins précis.

## Lire la RAM

Le script donne deux valeurs à comparer au plafond. « Totale » additionne tous les processus et compte plusieurs fois la mémoire qu'ils partagent. « Propre » ne compte que ce qui appartient à chacun, comme le Gestionnaire des tâches. Laquelle fait foi reste à décider.
