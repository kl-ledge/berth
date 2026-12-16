# Berth — chargeur branché dans la barre

Date : 2026-12-16 · État : dessin B choisi par le propriétaire sur la maquette le 2026-12-16.

Maquette : [`docs/mockups/berth-battery-charging.html`](../../mockups/berth-battery-charging.html) (clair et sombre, interactive).

## Intention

Le PC charge et rien dans Berth ne le dit : le pictogramme de batterie ne montre que le niveau. Le propriétaire veut voir d'un coup d'œil que le chargeur est branché.

## Comportement

- Chargeur branché (`battery.charging`, déjà dans l'instantané) : un éclair corail (`--at-coral`) barre la batterie et dépasse du boîtier en haut et en bas. Le boîtier et le niveau sont évidés d'un trait autour de lui.
- Le nom accessible du bouton finit par « batterie 80 %, branchée ».
- Chargeur débranché, ou machine sans batterie : rien ne change.
- `charging` veut dire « branché » : l'éclair reste à 100 %, ou quand le PC limite sa charge.

## Approches

- **A. Éclair monochrome sur la batterie** : discret, cache presque tout le niveau.
- **B. Le même en corail (retenue)** : se repère le plus vite. Contreparties : le niveau se lit mal tant que le chargeur est branché, et c'est la seule couleur parmi les pictogrammes d'état.
- **C. Boîtier raccourci, éclair à la place de la borne** : niveau lisible, éclair plus discret.

## Hors périmètre

Le pourcentage affiché, le temps restant, une alerte de batterie faible, et toute lecture nouvelle côté Windows.
