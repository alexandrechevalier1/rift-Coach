#!/bin/bash
# Mesure la RAM et le CPU de Rift Coach sur macOS, WebView comprise.
# NON TESTÉ : la méthode est à valider sur le MacBook M1.
#
# Les processus WebKit ne sont pas des enfants de l'app. Le script note donc ceux
# qui existent avant le lancement, et compte ceux qui apparaissent ensuite.
# Ne lance ni Safari ni une autre app utilisant WebKit pendant la mesure.
#
# Usage : ./measure.sh "/Applications/Rift Coach.app" [minutes]
set -euo pipefail
export LC_ALL=C

app="${1:?Chemin de l\'application manquant}"
minutes="${2:-10}"
process="coach-desktop"
folder="$(cd "$(dirname "$0")" && pwd)/results"
csv="$folder/macos-$(date +%Y%m%d-%H%M%S).csv"
cores="$(sysctl -n hw.logicalcpu)"

if pgrep -x "$process" >/dev/null; then
  echo "Quitte d'abord Rift Coach : le script doit le lancer lui-même." >&2
  exit 1
fi

before=" $(pgrep -f 'com.apple.WebKit' | tr '\n' ' ' || true) "
open "$app"
sleep 5
pgrep -x "$process" >/dev/null || { echo "L'application ne s'est pas lancée." >&2; exit 1; }

echo "Lance maintenant ta partie, puis appuie sur Entrée quand l'overlay est affiché."
read -r

mkdir -p "$folder"
echo "Seconds,Processes,ResidentMb,CpuPercent" >"$csv"
start="$(date +%s)"
end=$((start + minutes * 60))
while [ "$(date +%s)" -lt "$end" ]; do
  main="$(pgrep -x "$process" || true)"
  [ -n "$main" ] || { echo "L'application s'est arrêtée." >&2; break; }
  ids="$main"
  for id in $(pgrep -f 'com.apple.WebKit' || true); do
    case "$before" in *" $id "*) ;; *) ids="$ids,$id" ;; esac
  done
  # %cpu est donné par cœur : on le rapporte à toute la machine.
  { ps -o rss=,%cpu= -p "$ids" || true; } | awk -v t="$(($(date +%s) - start))" -v cores="$cores" \
    '{ rss += $1; cpu += $2 } END { printf "%d,%d,%.1f,%.3f\n", t, NR, rss / 1024, cpu / cores }' >>"$csv"
  sleep 1
done

awk -F, 'NR > 1 { n++; ram += $3; cpu += $4; if ($3 > max) max = $3 }
  END {
    if (!n) { print "Aucune mesure."; exit 1 }
    printf "RAM : moyenne %.1f Mo, max %.1f Mo (plafond 250) %s\n", ram / n, max, (max <= 250 ? "OK" : "DÉPASSÉ")
    printf "CPU : moyenne %.2f %% (plafond 2) %s\n", cpu / n, (cpu / n <= 2 ? "OK" : "DÉPASSÉ")
  }' "$csv"
echo "Relevés dans $csv"
