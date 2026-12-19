# Fenêtre « Quoi de neuf » — maquette

Validée par le propriétaire le 2026-12-19. Spec : [`docs/superpowers/specs/2026-12-18-whats-new-design.md`](../../superpowers/specs/2026-12-18-whats-new-design.md).

Canevas (Claude Design, privé au propriétaire) : <https://claude.ai/artifact/66Mrd7fZ8sBBKySxoov8xQ>. Ses vues :

1. Premier démarrage de la 0.17.3, sombre, mouvement complet : la vidéo démarre seule et boucle, contrôles sous la vidéo (lecture/pause, avancement, « 0:07 / 0:25 »), la nouveauté de la 0.17.0, pied « À revoir dans Réglages › À propos. » et « Continuer ».
2. Thème clair : la carte change, la vidéo reste sombre.
3. Mouvement réduit ou aucun : image fixe (carton titre, 1,6 s) avec un bouton « Lire » au milieu.
4. Plusieurs versions depuis la dernière vue : un intertitre « Berth x.y.z » par version, la plus récente en haut, la liste défile.
5. Réglages › À propos : la ligne « Quoi de neuf » dans le groupe « Mises à jour », description « Le widget Mercedes, arrivé avec la 0.17.0. », bouton « Voir ».

Mesures retenues : carte 640 px de large, coins 16 ; en-tête 16/12/14/20 px de marge, titre 18 px semi-gras ; vidéo à 20 px des bords, coins 12 ; contrôles à 10 px sous la vidéo, bouton 32×28 ; liste à 18 px, 14 px entre versions ; pied bordé en haut, 14/20 px de marge, bouton « Continuer » 32 px de haut. Couleurs : les jetons Établi de `apps/berth/src/styles/tokens.css`.

Les images de la vidéo dans le canevas sont rendues depuis `docs/mockups/whats-new/0.17.0/scene.html` (1,6 s, 7 s, 16,95 s).
