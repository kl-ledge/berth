# Recettes

> Les captures restent en local, hors git : `captures/…` et `docs/screens/…`, cités dans ces notes, ne sont que sur la machine du propriétaire.

Une note par passage au banc : le build testé, ce qui a été mesuré, ce qui reste à voir. Le banc se pilote avec `tools/win-test/bt` (voir `AGENTS.md`, « Testing »).

## Touches injectées

Le crochet de Win+← et Win+→ laisse passer toute touche injectée : `bt key` et `SendInput` n'y placent rien. Un build debug lancé avec `BERTH_BENCH_INJECTED_AS_PHYSICAL=1` les lit comme des touches physiques (`placement/win_arrows.rs`, `bench_mode`) ; le journal le dit au démarrage (`placement: bench mode`). Un build release n'a jamais ce mode, quelle que soit la variable. Les raccourcis Ctrl Alt passent par `RegisterHotKey`, qui reçoit déjà les touches injectées.
