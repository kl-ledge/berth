# Berth — widget Mercedes

Date : 2026-12-18 · État : approche et dessin « Jauge » validés par le propriétaire le 2026-12-18 ; la maquette interactive entière validée le 2026-12-18 : elle fait foi, et ce qui est construit doit lui être comparé (voir « Tests et recette »). Rien n'est construit.

Maquette : <https://claude.ai/artifact/4nsLDVgt4ixYCUwLQrq5qV>, copie dans [`docs/mockups/berth-mercedes.html`](../../mockups/berth-mercedes.html). La maquette est interactive et ne montre que ce qui est retenu : elle fait foi pour la disposition, les tailles de texte, les couleurs, les cinq états (sélecteur en haut de la page), le bouton de préchauffage, le widget dans la barre du haut avec son menu, et la page de réglages. Ses chiffres sont des exemples.

## Intention

Le propriétaire a une Mercedes 100 % électrique (EQA 250+). Au bureau, il veut savoir d'un coup d'œil où en est la charge de la voiture sans prendre son téléphone ni ouvrir l'app Mercedes : le pourcentage de batterie, si elle charge, quand elle sera pleine. Il n'a ni Home Assistant ni borne connectée : la seule source est le service de l'app Mercedes me, joint depuis le PC du bureau.

## État actuel (main d15187b, v0.16.0)

- Un widget avec données, c'est un dossier `packages/widgets/src/<id>/`, une ligne dans `registry.ts` et une source Rust dans `apps/berth/src-tauri/src/sources/` (`docs/widgets.md`, `pnpm new-widget <id> --source`). La source tourne sur son propre thread, ne travaille que tant qu'une tuile de sa sorte existe (`Publisher::wanted`), publie du JSON (64 Kio au plus, une publication par seconde au plus).
- Précédents : `aircraft` (analyse dans `berth-core`, client HTTP `aircraft_http.rs` dans l'application, source mince, page de réglages avec une clé gardée dans `settings.json`) et `lol` (cache disque dans `berth_shell::cache_dir("lol")`, dernier relevé affiché après un redémarrage).
- `reqwest` 0.13 (rustls) est déjà une dépendance de l'application. Il n'y a ni client WebSocket, ni décodeur protobuf, ni accès au Gestionnaire d'identifiants de Windows dans le dépôt.
- La tuile ne touche pas le réseau (`packages/widgets` n'appelle pas `fetch`).

## Ce qui a été vérifié avec le compte du propriétaire (2026-12-18, PC du bureau, WSL)

Trois scripts jetables en Python, hors du dépôt, ont suivi le chemin de l'intégration Home Assistant [mbapi2020](https://github.com/ReneNulschDE/mbapi2020) (MIT, mise à jour le 2026-12-16), région Europe. Le réseau du bureau laisse passer tous les hôtes ci-dessous.

| Étape | Requête | Résultat |
| --- | --- | --- |
| Version de l'app | `GET https://bff.emea-prod.mobilesdk.mercedes-benz.com/v1/config`, sans jeton | 200. `forceUpdate.status` = `OK` avec la version 1.73.0. Contient aussi `vehicleImagesBaseUrl` (voir « Image de la voiture ») |
| Connexion | flux OAuth2 + PKCE de l'app sur `https://id.mercedes-benz.com` : `GET /as/authorization.oauth2` (paramètre `resume` dans l'URL finale), `POST /ciam/auth/ua`, `POST /ciam/auth/login/user`, `POST /ciam/auth/login/pass` (réponse `result` : `RESUME2OIDCP`), `POST <resume>` avec le `token` (302 vers `rismycar://login-callback?code=…`), `POST /as/token.oauth2` | 200 à chaque étape. `access_token` valable 14 399 s, `refresh_token` fourni. Pas de double authentification sur ce compte |
| Voitures du compte | `GET /v2/vehicles` | `assignedVehicles[0]` : `fin` et `vin` (deux identifiants différents), `licensePlate`, `isOwner`, `vehicleSegment` `EQ`, `salesRelatedInformation.baumuster.baumusterDescription` = « EQA 250+ Luxury Line », `paint.description` « Peinture métallisée Noir cosmos », un concessionnaire, des liens vers le manuel |
| Point d'accès du widget de l'app | `GET https://widget.emea-prod.mobilesdk.mercedes-benz.com/v1/vehicle/<id>/vehicleattributes?usecase=widget_tank` | profil iOS : 502 ; profil Android : 200 mais seulement l'identifiant. Inutilisable pour cette voiture |
| Connexion permanente | WebSocket `wss://websocket.emea-prod.mobilesdk.mercedes-benz.com/v2/ws`, en-têtes de l'app, jeton d'accès sans « Bearer », `OUTPUT-FORMAT: PROTO` | connecté ; dans les 45 s, plusieurs messages binaires `PushMessage` dont le champ 24 (`vehicle_status_updates`) porte l'état complet de la voiture, renvoyé tant qu'aucun accusé de réception n'est envoyé |
| Images de la voiture | `GET /v1/vehicle/<fin>/topviewimage` | 200, un ZIP de PNG : la voiture vue de dessus (rendu générique gris, pas la couleur réelle), plus des calques portes / coffre / vitres |

Valeurs lues ce matin-là, à 08:49, voiture en charge au travail (field number du message `VehicleStatusUpdate` du schéma de mbapi2020, `vehicle-events.proto`) :

| Champ | N° | Valeur |
| --- | --- | --- |
| `soc` | 196 | 72 (%) |
| `chargingactive` | 49 | vrai |
| `chargingstatus` | 50 | 0 = `CHARGINGSTATUS_CHARGING` |
| `charging_power` | 37 | 10,4 (kW) |
| `endofchargetime` | 96 | 649 = 10:49 (minutes depuis minuit ; le service donne aussi le texte « 10:49 ») |
| `rangeelectric` | 183 | 295 puis 297 (km) pendant l'écoute |
| `maxrange` | 141 | 414 (km) |
| `selected_charge_program` | 190 | 3 = `WORK` |
| `charge_programs` | 27 | quatre programmes, chacun avec sa limite (`maxSoc` 100) |
| `max_soc` | 138 | absent (seulement un horodatage et un statut « indisponible ») |
| `vehicle_data_connection_state` | 248 | 1 = connectée |
| `position_lat`, `position_long`, `position_heading` | 165, 166, 164 | présents. Berth ne les lit pas (voir « À éviter absolument ») |

Chaque attribut porte son propre horodatage (secondes et nanosecondes), et un statut quand la valeur manque. Un attribut dont le statut n'est pas `VALID` (0 ; 1 `NOT_RECEIVED`, 3 `INVALID`, 4 `NOT_AVAILABLE`) est lu comme absent, et non comme 0 : une mise à jour partielle garde alors la dernière valeur. La correspondance numéro → nom vient du `FileDescriptorProto` embarqué dans `custom_components/mbapi2020/proto/vehicle_events_pb2.py` (lu sans exécuter le fichier : `ast.literal_eval` de l'argument d'`AddSerializedFile`, puis `descriptor_pb2.FileDescriptorProto.ParseFromString`).

## Buts

- Une sorte de widget `mercedes`, en petite, large et grande taille, conforme à la maquette, dans ses six états : en charge, charge terminée, débranchée, relevé ancien, relevé en attente, pas connecté.
- La connexion se fait une fois, dans une section « Mercedes » de la page Widgets des réglages : e-mail et mot de passe du compte Mercedes me.
- Le mot de passe sert à se connecter puis est oublié. Seul le jeton de renouvellement est gardé, dans le Gestionnaire d'identifiants de Windows.
- Toutes les 5 minutes tant qu'une tuile existe, Berth lit l'état de la voiture, puis referme la connexion.
- Un bouton discret, une icône de chaleur dans l'en-tête des trois tailles, lance ou arrête le préchauffage de l'habitacle (voir « Préchauffage »).
- Une vue dans la barre du haut, avec le menu des widgets de la barre et une entrée de préchauffage (voir « Dans la barre du haut »).
- Le dernier relevé est gardé sur disque : la tuile l'affiche avec son âge après un redémarrage, hors ligne, ou quand Mercedes ne répond pas.

## Hors périmètre

- Toute commande à la voiture autre que le préchauffage (démarrer ou arrêter une charge, changer la limite, verrouiller, sièges chauffants).
- L'image de la voiture. Mercedes me ne fournit qu'une vue de dessus générique ; la vue de 3/4 de l'app n'a pas pu être retrouvée par une route documentée. Le propriétaire a choisi une version sans voiture.
- La connexion permanente (mise à jour à la seconde) : voir Approches. On pourra y passer plus tard.
- Les régions hors Europe (Amérique, Asie-Pacifique, Chine), les comptes avec double authentification, les hybrides et thermiques (niveau de carburant).
- Les portes, vitres, pneus, kilométrage et autres attributs que le service envoie.

## À éviter absolument

- Que le mot de passe, le jeton d'accès ou le jeton de renouvellement apparaisse dans le journal, le snapshot, le cache disque, `settings.json` ou un message d'erreur. Le jeton de renouvellement permet de commander la voiture (déverrouiller les portes, par exemple) : il ne vit que dans le Gestionnaire d'identifiants.
- Que le VIN, le FIN, la plaque ou l'e-mail complet apparaisse dans le journal. Masquer comme mbapi2020 (`Mask_VIN` : 11 premiers caractères, puis `XXXXXX`).
- Lire, garder ou publier la position de la voiture (champs 164, 165, 166 et toute adresse). Le décodeur ne déclare pas ces champs.
- Envoyer à la voiture autre chose que le démarrage ou l'arrêt du préchauffage, et l'envoyer sans un clic du propriétaire sur le bouton (jamais d'office, jamais en répétant seul un envoi échoué). Les autres messages envoyés sur la connexion sont les accusés de réception (voir « Relevé »).
- Accepter à la place du propriétaire des conditions d'utilisation que Mercedes présenterait à la connexion (`GOTO_LOGIN_LEGAL_TEXTS`). mbapi2020 les accepte d'office ; Berth s'arrête et le dit.
- Insister quand Mercedes refuse : pas de nouvelle tentative de connexion avec mot de passe en boucle, pas de relevé plus fréquent que toutes les 5 minutes.

## Contraintes

- Le chemin n'est pas officiel : c'est celui de l'app, imité. Mercedes peut le changer sans prévenir (mbapi2020 a dû s'adapter plusieurs fois, la dernière en décembre 2026), ou restreindre un compte trop bavard. Le widget doit échouer proprement (dernier relevé et son âge) et ne pas faire de bruit.
- L'API officielle (« Electric Vehicle Status ») est réservée aux entreprises sous contrat : pas une option.
- Berth est public. Les constantes de l'app (identifiant client OAuth `62778dc4-1de3-44f4-af95-115f06a3a008`, nom et version d'application, agents utilisateur) sont déjà publiques dans mbapi2020 ; elles peuvent figurer dans le code. Aucune donnée du compte du propriétaire (VIN, FIN, plaque, e-mail, relevés réels) n'entre dans le dépôt, fixtures comprises.
- Windows seulement pour l'application ; `berth-core` reste testable sous Linux. La vérification de bout en bout se fait sur la machine du propriétaire, par une version publiée.
- `cargo deny` (`deny.toml`) contrôle les licences des nouvelles dépendances.

## Approches

1. **Relevé périodique sur la connexion de l'app (retenue).** Toutes les 5 minutes, ouvrir la connexion WebSocket, attendre l'état complet de la voiture, accuser réception, fermer. Simple, discret vis-à-vis de Mercedes ; les valeurs ont au plus 5 minutes de retard, ce qui suffit pour une heure de fin de charge.
2. **Connexion permanente, comme l'app ouverte.** Valeurs à la seconde, mais reconnexions, chien de garde, et plus de risques d'être bridé (mbapi2020 a du code dédié aux comptes bloqués et aux réponses 429). Écartée pour ce lot.
3. **Point d'accès REST du widget de l'app** (`vehicleattributes`). Écarté : vide pour cette voiture.
4. **Un programme Python à côté de Berth** (mbapi2020 ou son équivalent). Écarté : il faudrait installer Python sous Windows et piloter un second processus.
5. **API officielle Mercedes ou Home Assistant.** Écartés : contrat d'entreprise pour l'une, le propriétaire n'a pas l'autre.

Pour la tuile, deux dessins ont été montrés : A (jauge horizontale, retenu) et B (anneau, écarté). Les variantes avec l'image de la voiture (vue de dessus de Mercedes, vue de 3/4 trouvée sur Wikimedia Commons) ont été écartées faute d'image fidèle de la voiture.

## Design

### Découpage

- `crates/berth-core/src/mercedes/` : pur, testé sous Linux à partir de fixtures synthétiques.
  - le décodage protobuf des messages reçus (seulement les champs listés plus bas) et l'encodage de l'accusé de réception ;
  - le passage de l'état décodé à la vue publiée (libellés, limite de charge, heure de fin) ;
  - l'analyse des réponses de connexion (`result` de `/ciam/auth/login/pass`, paramètre `resume`, `code` du 302, réponse de `/as/token.oauth2`), PKCE (vérificateur et défi), le masquage des identifiants ;
  - le choix du délai avant le prochain relevé (succès, échec, 429).
- `crates/berth-shell` : un petit module sûr pour lire, écrire et effacer un secret générique dans le Gestionnaire d'identifiants de Windows (`CredReadW`, `CredWriteW`, `CredDeleteW`, type `CRED_TYPE_GENERIC`, persistance `CRED_PERSIST_LOCAL_MACHINE` : la valeur ne suit pas un profil itinérant). Nom de la cible : `Berth/mercedes`. Tout l'`unsafe` est ici.
- `apps/berth/src-tauri/src/mercedes_http.rs` : le client. La connexion (`reqwest` avec cookies, sans suivre la redirection finale vers `rismycar://`), le renouvellement du jeton, `/v2/vehicles`, et le relevé sur la WebSocket.
- `apps/berth/src-tauri/src/sources/mercedes.rs` : la source, mince. Boucle de relevé, cache disque, publication.
- `apps/berth/src-tauri/src/commands/mercedes.rs` : les commandes de la page de réglages (se connecter, se déconnecter, choisir la voiture), réservées à la fenêtre des réglages (`capabilities/settings.json`).
- `apps/berth/src/views/settings/pages/Mercedes.tsx` : la section « Mercedes » de la page Widgets.
- `packages/widgets/src/mercedes/` : `manifest.ts`, `parse.ts`, le composant, un sous-composant par taille, les tests.

### Connexion

La section « Mercedes » de la page Widgets montre l'un de deux groupes (maquette, « Réglages, page Widgets ») :

- **Pas connecté :** « Compte Mercedes me » / « Le même que dans l'app Mercedes. », un champ e-mail, un champ mot de passe, le bouton « Se connecter ». Sous le groupe : « Le mot de passe n'est pas gardé. Seule une clé de connexion reste, dans le Gestionnaire d'identifiants de Windows. Rien n'est envoyé à la voiture. »
- **Connecté :** une ligne « Compte Mercedes me » avec l'e-mail et le nom de la voiture, et un bouton « Se déconnecter » ; une ligne « Relevé » (« Toutes les 5 minutes, tant qu'une tuile est affichée. Pause de 0 h à 6 h 05. ») avec l'âge du dernier relevé, ou « En attente du premier relevé » (« Mercedes ne répond pas » en ambre après un relevé échoué) tant qu'aucun relevé n'a donné de valeurs. Avec plusieurs voitures sur le compte, une ligne « Voiture » pour choisir celle de la tuile.

« Se connecter » appelle une commande avec l'e-mail et le mot de passe. Elle déroule le flux de la table ci-dessus, en tant qu'appareil `mercedes.deviceId` : un UUID créé à la première tentative et gardé dans les réglages (pas un secret, absent du snapshot), envoyé comme cookie `CIAM.DEVICE` de la connexion et comme en-tête `X-Device-Id` de chaque renouvellement, comme le `device_guid` que mbapi2020 garde. Puis elle :

- garde le jeton de renouvellement dans le Gestionnaire d'identifiants ; le jeton d'accès et son heure d'expiration restent en mémoire et passent au relevé, qui s'en sert jusqu'à ce qu'il expire (le premier renouvellement vient donc environ 4 h après la connexion) ;
- lit `/v2/vehicles` et retient les voitures du compte ; une seule : elle est choisie d'office ;
- déclenche un relevé immédiat si une tuile existe ;
- oublie le mot de passe (il ne quitte pas la pile de la commande).

Échecs, affichés en rouge sous les champs (texte de la maquette pour le premier) :

| Cas | Message |
| --- | --- |
| e-mail inconnu, mot de passe refusé (4xx sur `login/user` ou `login/pass`) | « E-mail ou mot de passe refusé. » |
| `result` = `GOTO_LOGIN_OTP` | « Ce compte a la double authentification, que Berth ne gère pas. » |
| `result` = `GOTO_LOGIN_LEGAL_TEXTS` | « Mercedes demande d'accepter de nouvelles conditions : ouvre l'app Mercedes, accepte-les, puis réessaie. » |
| `passkeyDemoEnabled` vrai | pas une erreur : décliner comme mbapi2020 (`POST /ciam/auth/disablePasskeyDemo`) et continuer |
| aucune voiture dans `assignedVehicles` | « Aucune voiture sur ce compte. » |
| 429, réseau, réponse inattendue | « Mercedes ne répond pas, réessaie plus tard. » (le détail, masqué, va au journal) |

« Se déconnecter » efface le secret, oublie la voiture choisie et l'identifiant d'appareil (un autre compte aura un autre appareil), vide le cache disque et repasse la tuile en « Pas connecté ». Si le Gestionnaire d'identifiants refuse d'effacer le secret, le reste est fait quand même et la commande répond « La clé de connexion n'a pas pu être effacée du Gestionnaire d'identifiants. »

Le choix de la voiture (son FIN, pour le relevé, et son VIN, pour les commandes) est un réglage de `berth-core` (`mercedes.car`, schéma et migration sur le modèle de `lol.queue`), pas un secret. L'e-mail affiché dans les réglages vient de la même source que l'état connecté ; il n'est pas un secret non plus mais ne va pas au journal.

### Relevé

Tant qu'une tuile `mercedes` existe et qu'un jeton est gardé :

1. Si le jeton d'accès expire dans moins d'une minute, le renouveler (`POST /as/token.oauth2`, `grant_type=refresh_token`, en-têtes de mbapi2020 `async_refresh_access_token`). Garder le nouveau jeton de renouvellement s'il en vient un.
2. Ouvrir la WebSocket avec les en-têtes de mbapi2020 (`_websocket_connection_headers` et `apply_websocket_headers`). Elle suit le même proxy que les requêtes HTTPS de l'app : quand `HTTPS_PROXY` (ou `ALL_PROXY`) nomme un proxy `http://` et que `NO_PROXY` ne couvre pas l'hôte, la connexion passe par un tunnel `CONNECT`. Sur un réseau d'entreprise, la sortie directe est souvent fermée (constaté le 2026-12-19 : la connexion aboutissait, la WebSocket non).
3. Lire les messages jusqu'au premier `PushMessage.vehicle_status_updates` (champ 24) qui contient la voiture choisie, sous son VIN ou son FIN : quand les deux diffèrent, les messages d'état portent le VIN (clé et champ 1), constaté sur le compte du propriétaire le 2026-12-19 ; 30 s au plus. Ignorer les autres types de messages.
4. Envoyer l'accusé de réception de ce message, comme mbapi2020 (`ClientMessage` avec `acknowledge_vehicle_status_updates.sequence_number`), puis fermer.
5. Construire la vue, l'écrire dans le cache, la publier.
6. Attendre 5 minutes (en sortant tôt si la dernière tuile disparaît ou si les réglages demandent un relevé).

Un relevé est aussi lancé dès qu'une tuile apparaît, si le dernier date de plus de 5 minutes.

Pause de nuit : aucun relevé de 0 h à 6 h 05, heure locale, pour que Mercedes remette son compte d'heures à zéro chaque jour (voir « Échecs », 429). La tuile garde le dernier relevé et son âge. Seuls passent le premier relevé après une nouvelle connexion au compte et un clic sur le préchauffage.

Échecs :

- renouvellement refusé (401, 403, ou 400 dont l'erreur OAuth `error` vaut `invalid_grant`) : effacer le secret, publier l'état `reauth` et l'écrire dans le cache avec les dernières valeurs, pour qu'après un redémarrage la tuile montre toujours « Reconnecte-toi » et non « Pas connecté » ; plus de relevé jusqu'à une nouvelle connexion. La page des réglages montre alors le formulaire de connexion, l'e-mail déjà rempli, avec au-dessus, en ambre : « Mercedes a refusé la connexion enregistrée. Reconnecte-toi. » (choix du rédacteur) ;
- autre 400 du renouvellement (`invalid_request`, `invalid_client`, corps illisible) : ce n'est pas le jeton qui est refusé ; garder le secret et traiter comme une panne passagère (ci-dessous). Pour toute réponse 4xx du renouvellement, le journal note le code `error`, filtré (lettres minuscules et `_` seulement, 40 caractères au plus, sinon « unreadable »), jamais `error_description` ;
- 429 sur la WebSocket : aucun relevé pendant 6 h 05. Mercedes refuse une connexion de compte qui a ouvert la WebSocket pendant 18 heures d'horloge différentes, et n'oublie qu'après 6 h sans connexion (README de mbapi2020 ; constaté deux fois dans le journal du propriétaire, du 19 au 27 décembre 2026). Réessayer plus tôt entretient le refus. Un clic sur le préchauffage passe quand même ; refusé, il relance les 6 h 05. Une nouvelle connexion au compte lève l'attente ;
- 429 sur une autre requête (renouvellement du jeton) : doubler l'attente, jusqu'à 60 minutes, puis revenir à 5 minutes après un succès ;
- réseau (le journal dit `timeout`, `connect` ou `network`), délai dépassé, message illisible : garder le dernier relevé, réessayer au tour suivant sans changer l'attente en cours (5 minutes, ou celle qu'un 429 a doublée : seul un succès la ramène à 5 minutes) ; journal masqué.

La version de l'app envoyée dans les en-têtes est 1.73.0 par défaut. Au premier relevé de chaque démarrage, lire `/v1/config` : si `forceUpdate.status` vaut `FORCE` ou `INFORM_ALWAYS`, prendre la version publiée sur l'App Store comme le fait mbapi2020 (`AppVersionManager`). Sans cela, Mercedes peut refuser une version trop ancienne. Seule une réponse fixe la version pour le reste du démarrage : tant que `/v1/config` (ou l'App Store, quand il le faut) ne répond pas, Berth envoie 1.73.0 et redemande au relevé suivant, une fois par minute au plus.

### Décodage

Écrire à la main les structures protobuf (par exemple `prost` avec `#[derive(Message)]`, sans fichier `.proto` ni `protoc` au build), avec seulement :

- `PushMessage` : le champ 24 ;
- `VehicleStatusUpdates` : 1 `sequence_number`, 2 la table `fin_or_vin` → `VehicleStatusUpdate` ;
- `VehicleStatusUpdate` : 1 `fin_or_vin`, 2 `full_update`, et les attributs 27, 37, 49, 50, 96, 95, 138, 141, 183, 190, 196, 248, plus 171 et 179 pour le préchauffage ;
- `PushMessage` 17 et 18, et les messages de commande (voir « Préchauffage »), d'après `client.proto`, `vehicle-commands.proto`, `vehicleapi.proto` et `acp.proto` de mbapi2020 ;
- leurs types d'attribut (valeur, horodatage, statut), d'après le schéma de mbapi2020 ;
- le message d'accusé de réception.

Indiquer dans un commentaire que les numéros de champs viennent du schéma de mbapi2020 (licence MIT, auteur ReneNulschDE). Les champs non déclarés sont ignorés par le décodeur, la position comprise.

### La vue publiée

Une valeur JSON, un état d'affichage :

- `state` : `unset` (pas connecté) | `waiting` (connecté, aucun relevé n'a encore donné de valeurs) | `ready` | `reauth` (connexion à refaire) ;
- `unreachable` : en `waiting`, le dernier relevé a échoué ; absent d'une vue mise en cache avant lui (lu `false`) ;
- `car` : le nom court ;
- `soc` : pourcentage entier ;
- `charge` : `charging` | `done` | `paused` | `plugged` | `unplugged` | `error` | `null` ;
- `powerKw` : nombre, seulement en charge ;
- `endTime` : « HH:MM », seulement en charge et pour 0 à 1439 minutes (au-delà, ni `endTime` ni `endDay`) ; `endDay` si la fin tombe un autre jour (champ 95), affiché « Pleine demain à HH:MM » (choix du rédacteur) ;
- `rangeKm` : entier ;
- `limit` : pourcentage, la limite du programme choisi (champ 27, entrée dont le programme vaut le champ 190), à défaut `max_soc` (138), à défaut `null` ;
- `program` : `standard` | `home` | `work` | `instant` | `null` ;
- `measuredAt` : horodatage (ms) de l'attribut `soc` ;
- `updatedAt` : la date la plus récente parmi tous les attributs du message, quel que soit leur statut, la position exceptée (ms) : le dernier envoi de la voiture, ce que l'app Mercedes affiche comme « mise à jour » ; absent d'une vue mise en cache avant lui ;
- `fetchedAt` : horodatage (ms) du relevé.

`chargingstatus` → `charge` : 0, 5, 6, 9, 10, 11, 13, 14 → `charging` ; 1 → `done` ; 2 → `paused` ; 3 → `unplugged` (pas de libellé dans la tuile) ; 4 → `error` ; 8, 12 → `plugged` ; 7, 15, 16, ou absent → `null` (pas de ligne d'état). En repli, `chargingactive` vrai donne `charging`.

Nom court de la voiture : les deux premiers mots de `baumusterDescription` (« EQA 250+ »), à défaut « Mercedes ».

### Cache disque

`berth_shell::cache_dir("mercedes")/last.json` : la vue publiée et rien d'autre (pas d'identifiant, pas d'e-mail, pas de jeton). Lu au démarrage de la source, publié tel quel dès qu'une tuile existe. Écrit après chaque relevé réussi. Effacé à la déconnexion.

### La tuile

Section « Les tuiles » de la maquette, `Tile` de `packages/widgets`, couleurs des jetons de Berth :

- **Petite :** en tête, le nom de la voiture, l'éclair quand elle est branchée et le bouton de préchauffage ; le pourcentage (34 px) ; la jauge (6 px) ; l'état et « Pleine à HH:MM » en charge, l'état et l'autonomie quand la charge est terminée, sinon l'autonomie seule, puis « Relevé il y a … » quand le relevé est ancien.
- **Large :** en tête, le nom, l'éclair et l'âge du relevé ; le pourcentage (40 px) à gauche, l'état et le détail (puissance, ou « Branchée ») à droite ; la jauge (8 px) ; l'autonomie à gauche, « Pleine à HH:MM » à droite.
- **Grande :** en tête, le nom, l'éclair et l'âge ; le pourcentage (56 px) ; l'état et la puissance ; la jauge (10 px) ; puis l'autonomie, la fin de charge, la limite de charge et le programme (« — » quand une valeur manque). La puissance n'est pas répétée dans le bas (demande du propriétaire). Le bas reprend la composition de la tuile large (demande du propriétaire) : deux colonnes, valeur en gras et libellé dessous, alignées à gauche (Autonomie, Limite de charge) et à droite (Pleine à / Fin de charge, Programme).

Couleurs (demande du propriétaire) :

- hors charge, la jauge est dans la couleur principale de Berth (`--primary`, le corail), ambre (`--warning`) sous 20 % ;
- en charge, la jauge, l'éclair et le libellé « En charge » sont corail ;
- charge terminée, la jauge, l'éclair et le libellé « Charge terminée » sont verts (`--success`) ;
- débranchée, c'est le mode normal : aucun libellé d'état. La petite tuile montre alors l'autonomie (et l'âge quand le relevé est ancien), la large et la grande laissent la place à droite du pourcentage vide ;
- le trait vertical sur la jauge marque la limite quand elle est sous 100 %.

À 100 %, le pourcentage de la grande tuile descend à 50 px pour tenir sur une ligne à côté du libellé ; le libellé peut passer sur deux lignes, le pourcentage jamais.

États :

- **Relevé ancien :** l'âge est calculé à partir de `updatedAt` (à défaut `measuredAt`) et de `now`. Un attribut garde la date de son dernier changement : le 2026-12-19, la batterie d'une voiture garée datait de la veille à 19:19 alors que la voiture avait envoyé d'autres valeurs à 07:32, l'heure que l'app Mercedes affichait. L'âge suit donc le dernier envoi de la voiture, comme l'app (« il y a 12 min », puis « il y a 3 h », puis à partir de 24 h « il y a 2 j »). Au-delà de 60 minutes, il devient « Relevé il y a … », en ambre.
- **Relevé en attente** (`waiting`, ajouté le 2026-12-19, maquette validée) : le compte est connecté mais aucun relevé n'a encore donné de valeurs (premier relevé en cours, ou Mercedes injoignable). Le nom de la voiture en en-tête, « — % » en encre secondaire, une jauge vide, « — km » (large) ou quatre tirets (grande), pas de bouton de préchauffage. Large et grande : « Relevé en attente… » / « Premier relevé en cours » en encre secondaire, ou après un relevé échoué (`unreachable`) « Pas de réponse » en ambre / « Nouvel essai dans 5 min ». Petite : « En attente… » / « Premier relevé », ou « Pas de réponse » / « Essai dans 5 min ». Une fois des valeurs reçues, un relevé échoué ne change rien à la tuile.
- **Pas connecté** (`unset`, ou aucune donnée) : « Mercedes », « Pas connecté », « Connecte ton compte Mercedes me. » et un bouton « Se connecter… » qui ouvre la page des réglages (`WidgetActions`, comme les autres widgets).
- **Connexion à refaire** (`reauth`) : la tuile garde les dernières valeurs et remplace la ligne d'âge par « Reconnecte-toi », en ambre ; le bouton « Se connecter… » apparaît en petite taille à la place de la dernière ligne.

Manifest : `kind` `mercedes`, `name` « Mercedes », `description` « La batterie et la charge de ta voiture électrique Mercedes. », `source` « Service Mercedes me », `sizes` les trois, `settingsPage` vers la section Mercedes.

### Préchauffage

Un bouton icône de 24 px (rayon 8, sans fond au repos), à droite de l'en-tête des trois tailles, après l'âge du relevé dans la large et la grande. L'icône : trois ondes de chaleur, tracées. Le libellé (`title` et `aria-label`) suit l'état :

| État | Aspect | Libellé | Clic |
| --- | --- | --- | --- |
| arrêté | icône à l'encre secondaire, fond `--at-raise` au survol | « Préchauffer » | démarre |
| envoi | icône qui pulse (fixe et estompée avec `prefers-reduced-motion`) | « Envoi à la voiture… » | rien |
| en cours | icône corail sur fond `--at-wash`, `aria-pressed` | « Préchauffage en cours. Cliquer pour l'arrêter » | arrête |
| pas de réponse | icône ambre | « La voiture n'a pas répondu. Cliquer pour réessayer » | redémarre |

Pas de bouton dans l'état « Pas connecté » ni en « Connexion à refaire ». Un clic sur le bouton ne déplace pas la tuile (vrai `<button>`).

L'état du préchauffage est publié par la source, pas gardé dans le composant : les tuiles, la barre et son menu sont des vues séparées et montrent le même état (choix du rédacteur, d'après la maquette). La source publie `preheat` : `off` | `sending` | `on` | `failed` | `null`. `sending` dure de l'envoi à la réponse finale. Après un succès, la source garde `sending` jusqu'à ce que le relevé montre le nouvel état (60 s au plus), pour que l'icône ne revienne pas un instant à l'état précédent. `failed` reste jusqu'au clic suivant ou 5 minutes au plus, puis la valeur lue dans le relevé reprend.

Envoi : le bouton appelle l'action `preheat` de la source avec `{ on: true }` ou `{ on: false }`. La source ouvre la WebSocket, répond à la demande de commandes en attente si elle arrive (voir plus bas), envoie la commande, suit son statut jusqu'à `FINISHED` ou `FAILED` (60 s au plus), accuse réception de chaque statut, ferme, puis fait un relevé pour publier le nouvel état. L'action répond quand la commande est finie ou a échoué ; le composant montre l'état « envoi » en attendant.

Messages (vérifiés, voir ci-dessous) :

- démarrage : `ClientMessage { 3: CommandRequest { 1: <VIN>, 7: <request_id, UUID neuf>, 21: ZEVPreconditioningStart { 2: 3 (now) } } }` ;
- arrêt : `ClientMessage { 3: CommandRequest { 1: <VIN>, 7: <request_id>, 22: ZEVPreconditioningStop { 2: 3 (now) } } }` ;
- statut : `PushMessage.17` (`AppTwinCommandStatusUpdatesByVIN` → par VIN → par processus → `AppTwinCommandStatus` : 2 `request_id`, 4 `errors` (code, message), 7 `type` (400 = démarrage, 410 = arrêt), 8 `state` (`VehicleAPI.CommandState` : 5 `FINISHED`, 6 `FAILED`)) ; accusé `ClientMessage.19 { 1: sequence_number }` ;
- demande de commandes en attente : `PushMessage.18`, à laquelle l'app répond par une liste vide, `ClientMessage.21 {}` (octets `aa 01 00`, comme mbapi2020).

**Le `vin` de la commande est le VIN, pas le FIN.** Les voitures récentes ont deux identifiants différents (`/v2/vehicles` donne `fin` et `vin`) ; le relevé (`VehicleStatusUpdates`) et `/capabilities/commands` acceptent le FIN, mais une commande envoyée avec le FIN est refusée par le serveur (`RIS_COULD_NOT_SEND_COMMAND`, en moins d'une seconde). Le réglage de la voiture garde donc les deux.

Valeur lue dans le relevé (`off` | `on` | `null` quand inconnue) : `precond_now` (171, 1 = actif) et, en repli, `precond_state.activation_state` (179, champ 1 du message, 1 = actif). `precond_active` (167) ne bouge pas pendant un préchauffage immédiat : ne pas s'en servir. `preheatAvailable` : la commande `ZEV_PRECONDITIONING_START` est déclarée disponible dans `/v1/vehicle/<FIN>/capabilities/commands`. Sans elle, pas de bouton. Seule une réponse 2xx est gardée (pour la voiture, jusqu'au redémarrage) ; sans réponse, pas de bouton, et la question est reposée au relevé suivant.

Vérifié le 2026-12-18 sur la voiture du propriétaire (EQA 250+, garée au travail), par un script jetable lancé par lui, préchauffage confirmé dans l'app :

| Étape | Résultat |
| --- | --- |
| commandes déclarées | `ZEV_PRECONDITIONING_START` (paramètres `DEPARTURE_TIME`, `TYPE`), `ZEV_PRECONDITIONING_STOP` (`TYPE`), `ZEV_PRECONDITION_CONFIGURE`, `ZEV_PRECONDITION_CONFIGURE_SEATS`, toutes disponibles |
| démarrage `now` avec le FIN, circuit par défaut ou `backend` VehicleAPI, et `departure` | `ACKED_BY_APPTWIN` puis `FAILED`, `RIS_COULD_NOT_SEND_COMMAND`, rien ne bouge |
| démarrage `now` avec le VIN, circuit par défaut | `ACKED_BY_APPTWIN`, `INITIATION`, `ENQUEUED`, `WAITING`, `PROCESSING`, `FINISHED` en 4 s ; `precond_now` 0 → 1 et `precond_state` 0 → 1 au bout de 3 s |
| arrêt `now` avec le VIN | `FINISHED` en 1 s ; `precond_now` et `precond_state` reviennent à 0 dans les 3 s |

Le mode « départ dans 15 minutes » (repli de mbapi2020 pour certaines unités multimédia) n'est pas nécessaire sur cette voiture ; le constructeur n'a pas à le prévoir.

### Dans la barre du haut

Une vue `Bar` (maquette, « Dans la barre du haut ») : l'éclair corail quand la voiture est branchée, l'icône de chaleur corail pendant un préchauffage, « EQA 250+ 72 % » puis, en encre secondaire, « · pleine à 10:49 » en charge, « · charge terminée » (en vert) branchée et chargée, sinon « · 298 km ». Non connecté : « Mercedes · pas connecté ». En attente du premier relevé : « EQA 250+ · relevé en attente… », ou « · Mercedes ne répond pas » en ambre ; le menu n'a pas d'entrée de préchauffage. La source continue ses relevés quand le widget n'est que dans la barre (`Core::wants` compte déjà les widgets de la barre). `barHint` : « Batterie et charge de la voiture ».

Un clic ouvre le menu commun des widgets de la barre (`BarWidgetMenu`) : l'en-tête (icône, « Mercedes », le `barHint`), puis une entrée de préchauffage (« Préchauffer », « Arrêter le préchauffage », « Réessayer le préchauffage », ou « Envoi à la voiture… » grisée), un trait, « Réglages du widget… », « Modifier la barre… », un trait, « Retirer de la barre ». Pas d'entrée de préchauffage quand Berth n'est pas connecté.

Ce menu n'affiche aujourd'hui aucune entrée propre au widget, et un widget de la barre ne peut pas joindre sa source (`send` est refusé, faute de tuile). Il faut donc l'étendre : un moyen générique pour qu'un widget déclare des entrées de son menu de barre qui appellent une action de sa source sans identifiant de tuile. Comment, c'est au constructeur ; la forme doit servir à d'autres widgets que Mercedes.

### Tests et recette

- `berth-core` : décodage d'une fixture binaire synthétique (VIN inventé, sans position) construite à partir de la structure observée ; correspondance `chargingstatus` → `charge` ; limite du programme choisi ; heure de fin ; analyse de chaque `result` de connexion ; extraction du `code` ; délais après succès, échec et 429 ; masquage.
- `berth-shell` : écrire, lire puis effacer un secret de test (Windows, CI Windows).
- `packages/widgets` : rendu des trois tailles dans les cinq états de la maquette et les quatre états du préchauffage, avec `now` fixé ; la vue de barre ; `parse` refuse une forme invalide.
- Barre : le menu d'un widget de barre montre ses entrées propres et les envoie à la source.
- Réglages : les deux groupes, les messages d'erreur, rien du mot de passe ne reste dans l'état du composant après l'appel.
- Comparaison avec la maquette, avant la PR : rendus réels (`tools/render/shot.cjs`, avec des états ajoutés pour `mercedes`) des trois tailles dans les cinq états, des quatre états du préchauffage, de la vue de barre et de son menu, et de la section des réglages (pas connecté, refus, connecté, connexion à refaire), en clair et en sombre, mis côte à côte avec les mêmes états de la maquette. Chaque écart de disposition, de taille de texte, de couleur ou de libellé est corrigé ou signalé dans la PR. Les rendus sont joints à la PR.
- Recette par le propriétaire sur une version publiée : connexion, tuile en charge au bureau, débranchée le soir, redémarrage de Berth hors ligne, déconnexion (le secret disparaît du Gestionnaire d'identifiants).

### En-têtes

Ceux des scripts d'essai, qui ont marché sur le compte du propriétaire (reprise de mbapi2020) :

- API de l'app (`bff.…`, `/v1/config` sans `Authorization`) : `Authorization: Bearer <jeton>`, `X-SessionId` (UUID de la session de Berth), `X-TrackingId` (UUID neuf en majuscules), `ris-os-name: ios`, `ris-os-version: 26.3`, `ris-sdk-version: 4.20.1`, `ris-application-version: <version de l'app>`, `X-ApplicationName: mycar-store-ece`, `X-Locale: fr-BE`, `Content-Type: application/json; charset=UTF-8`, `User-Agent: Mercedes-Benz/3044 CFNetwork/3860.400.22 Darwin/25.3.0` ;
- WebSocket : `Authorization: <jeton sans « Bearer »>`, `APP-SESSION-ID` et `X-SessionId` (le même UUID), `OUTPUT-FORMAT: PROTO`, `X-TrackingId`, `ris-os-name`, `ris-os-version`, `ris-sdk-version`, `X-Locale: de-DE`, `X-ApplicationName`, `ris-application-version`, `User-Agent` comme ci-dessus ;
- connexion sur `id.mercedes-benz.com` : agent utilisateur de Safari mobile (`Mozilla/5.0 (iPhone; CPU iPhone OS 15_8_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/15.6.6 Mobile/15E148 Safari/604.1`), `origin` et `referer` sur `https://id.mercedes-benz.com`, corps JSON ; cookie `CIAM.DEVICE=<mercedes.deviceId>` ; le corps de `/ciam/auth/ua` est `{"browserName": "Mobile Safari", "browserVersion": "15.6.6", "osName": "iOS"}`.

Vérification : une seule version publiée, recettée par le propriétaire. Pas de script d'essai supplémentaire : les en-têtes ci-dessus ont été vérifiés pour chaque appel. Pour que la recette dise ce qui casse, le journal de Berth note chaque étape de la connexion, du relevé et des commandes avec son statut HTTP ou son état, masqué (choix du rédacteur).

## Laissé au constructeur

- Les crates : WebSocket synchrone (`tungstenite` avec rustls, cohérent avec le thread bloquant de la source) ou `tokio-tungstenite` ; `prost` ou un décodeur écrit à la main ; `sha2` et `rand` (ou `getrandom`) pour PKCE ; les fonctions `windows` à activer dans `berth-shell`. Sous réserve de `cargo deny`.
- Comment la commande de connexion joint la source (référence partagée, canal) : la connexion doit marcher même sans tuile, quand le thread de la source dort dans `wait_wanted`.
- D'où la page de réglages tire l'état connecté, l'e-mail et la liste des voitures, sans que le jeton ne passe dans le snapshot.
- Les en-têtes exacts de chaque requête, à reprendre de mbapi2020 (`oauth.py`, `webapi.py`, `websocket.py`, `app_version.py`) et à vérifier sur le compte du propriétaire avant la recette.
- Les libellés de programme (`standard` → « Standard », `home` → « Domicile », `work` → « Travail », `instant` → « Immédiat ») et de `paused` (« Charge en pause ») et `error` (« Erreur de charge »), absents de la maquette.
