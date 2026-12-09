# Recettes

> Les captures restent en local, hors git : `captures/…` et `docs/screens/…`, cités dans ces notes, ne sont que sur la machine du propriétaire.

Une note par passage au banc : le build testé, ce qui a été mesuré, ce qui reste à voir. Le banc se pilote avec `tools/win-test/bt` (voir `AGENTS.md`, « Testing »). `bt` copie `tools/win-test/bt.ps1` dans `%TEMP%\berth-trial\test` quand les deux diffèrent, avant de le lancer : c'est toujours la version du dépôt qui tourne.

Avant chaque action du banc (lancer un build, une touche, un clic, un glisser), `bt idle 120` doit répondre `inactif depuis …` : il refuse, avec le code 1, quand le propriétaire a touché le clavier ou la souris depuis moins de 120 s. Sans argument, il donne seulement les secondes d'inactivité (`GetLastInputInfo`). En cas de refus, attendre et redemander, et vérifier aussi `bt fg`.

## Touches injectées

Le crochet de Win+← et Win+→ laisse passer toute touche injectée : `bt key` et `SendInput` n'y placent rien. Un build debug lancé avec `BERTH_BENCH_INJECTED_AS_PHYSICAL=1` les lit comme des touches physiques (`placement/win_arrows.rs`, `bench_mode`) ; le journal le dit au démarrage (`placement: bench mode`). Un build release n'a jamais ce mode, quelle que soit la variable. Depuis WSL, `tools/win/berth-win run` transmet la variable quand elle vaut `1` (WSL ne passe rien à Windows sans `WSLENV`) ; vérifier dans `berth.log` la ligne `placement: bench mode` avant de jouer une case. En mode banc, le build debug lit comme physiques les touches injectées de **tous** les programmes, pas seulement du banc. Le mode éprouve les décisions du crochet, pas le rythme d'un vrai clavier. Les raccourcis Ctrl Alt passent par `RegisterHotKey`, qui reçoit déjà les touches injectées.
