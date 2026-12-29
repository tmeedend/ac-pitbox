# Maquettes

**Une maquette est la trace d'une décision à une date, pas une cible qui se met
à jour.** Elle ne se maintient donc pas : quand l'écran évolue, c'est la spec
qui suit, et la maquette passe dans `archive/` en gardant le *pourquoi* qu'elle
porte. C'est la raison pour laquelle chaque ligne ci-dessous est datée — sans la
date, on ne sait pas si on regarde la cible ou un souvenir.

**Elles apportent l'UX, jamais l'UI.** On en reprend la disposition, l'ordre de
lecture, ce qui est groupé avec quoi, quel geste fait quoi. Les couleurs, les
polices et les hauteurs de contrôle viennent de l'application — voir
`CLAUDE.md`, « Le design system fait foi, pas la maquette ». Une maquette qui
écrit `--text-secondary` ou un cinquième gris se trompe sur ce point précis :
c'est elle qui s'aligne sur l'app.

En cas d'écart entre une maquette et sa spec, **la spec fait foi**.

## À jour

| Maquette | Date | Ce qu'elle a servi à décider |
| --- | --- | --- |
| `pitbox-championnats-resultats.html` | 2026-12-29 | La seconde revue des championnats : la saison, le retour de course, le classement et les réglages, à construire aux lots 8 et 9 (`docs/CHANTIERS.md`). Ses textes et ses couleurs sont des exemples. Spec : `SPEC-championnats.md` §14. |
| `pitbox-championnats-revue.html` | 2026-12-29 | La revue des championnats, en trois écrans : la manche (une colonne par jour, Q1 à Q3 en un bloc, règles de course repliées), l'étape Plateau de l'assistant (la grille qu'elle va créer, une carte par écurie, les voitures écartées et pourquoi) et l'onglet Plateau. Ses textes et ses couleurs sont des exemples. À construire en six lots : `docs/CHANTIERS.md`. Spec : `SPEC-championnats.md` §7, §14. |
| `pitbox-championnats-refonte.html` | 2026-12-11 | La refonte des écrans de championnat, en quatre écrans interactifs : l'assistant de création (discipline en tuiles à silhouette, saison sur une frise, part de la durée réelle avec ce qui la suit, forme du plateau, calendrier), la manche (frise du week-end sous le ciel du jour, une seule barre d'action et ses états à venir, en piste, interrompue, en partie courue ; résultats en haut ; météo réelle qui se charge sans faire bouger la page), le championnat en brouillon (Préparation) et lancé (Saison), le plateau groupé par écurie avec les écuries enregistrées. **UX seulement** : couleurs recopiées des jetons, contrôles en HTML nu, météo en dessin fixe — à l'écran, `WeatherAmbience` et les composants de l'app. Les écrans sont des gabarits que lit un petit moteur en bas du fichier. Spec : `LOT-refonte-championnats.md`. Complétée le 2026-12-13 de trois écrans de l'assistant (§3.8) : la frise des époques et des saisons réelles, le plateau expliqué, les manches et la météo. Revue le 2026-12-14 : l'écran 5 montre la frise en temps compressé et la bande « Aujourd'hui » des règlements sans année. |
| `pitbox-app-en-jeu.html` | 2026-12-10 | **L'identité de Pit Box retenue** le jour même, plutôt que la fenêtre native de CSP ; le découpage par mécanisme et l'ouverture pendant la phase sont écrits dans la spec (DISC§6.5). Les fenêtres de l'app Pit Box en jeu au-delà du texte : une fenêtre « allure » pour le départ lancé (vitesse et écart en barres autour de 90 km/h et 15 m, distance à la ligne, feu vert et faux départ plein cadre), reprise par la voiture de sécurité ; une fenêtre « qualification » pour la séance sur un tour (règle en tête, ordre de passage, écart en direct, « les tours suivants ne comptent pas »), et son état d'aujourd'hui où le meilleur tour compte. Chaque état dans deux apparences, la fenêtre native de CSP (mesurée sur une capture du jeu) et l'identité de Pit Box, sur un écran 1920 × 1080 dont le fond peut être une capture du jeu. Reste à vérifier que CSP laisse le script ouvrir une fenêtre. Spec : `SPEC-disciplines.md` DISC§6.3, DISC§6.5, DISC§13.2. |
| `pitbox-manche-meteo.html` | 2026-12-01 | Retenue et construite le jour même. La météo d'une manche de championnat : les bannières des lancements deviennent le sélecteur de ce qu'on règle (le menu « Whole round » disparaît), un bloc Météo repris de l'écran de session (Simple / Plan / Réelle, lieu lu, plan caché derrière « Voir le plan ») vient sous elles, la date de l'événement devient un calendrier qui n'efface jamais une date importée en texte libre. Pas de « Maintenant » en championnat (CHAMP§13.1). Écart à la construction : le plan déplié se dessine dans les bannières, déjà sous les yeux, pas une seconde fois dans le bloc Météo. Spec : `SPEC-championnats.md` CHAMP§5.3, CHAMP§5.5, CHAMP§14.3. |
| `pitbox-meteo-ecran.html` | 2026-11-21 | Le bloc Conditions à deux niveaux : les tuiles de condition restent le défaut (compactées sur une ligne chacune, ce qui rend près de 200 px au rail droit), le plan vient en second sur une bascule. Porte la **bande à deux étages** — les sessions du lancement dessinées sous les créneaux, à la même échelle, la course en pointillés parce qu'estimée — seule réponse possible à « essais au sec, course sous la pluie », qu'aucun contrôleur météo ne sait faire autrement. Montre aussi l'éditeur de plans comme écran de bibliothèque séparé. Son bandeau des durées inégales a été corrigé le 2026-11-22 : il renvoyait vers Pure, qui ne joue pas les créneaux de Pit Box. L'onglet Live du METEO§9 n'y figure pas. Spec : `SPEC-meteo.md`. |
| `pitbox-session-refonte.html` | 2026-11-21 | L'écran de session après la refonte du lot 5, en deux états : les réglages, puis la page adversaires. Le type de session **est** la navigation (liste à gauche, `Opponents` en sous-entrée de Race et Track day), le repli `Performance` dans la carte voiture, le bloc `CONDITIONS` unique dans le rail droit. Fil de fer de structure : proportions indicatives, valeurs d'exemple. Spec : `SPEC-session.md`, instruction : `LOT5-refonte-ecran-session.md`. |
| `pitbox-etat-dossier.html` | 2026-09-26 | L'écran Dossier du jeu, en lecture seule : un seul arbre élagué par les puces État et Provenance, l'« à personne » replié en une ligne par dossier, la recherche qui répond aussi pour les mods désactivés, le panneau de détail qui suit la sélection. Montre aussi le rail sans Atelier, partagé en Classement et Fichiers. Spec : `SPEC-etat-dossier.md`. |
| `pitbox-index-pays.html` | 2026-09-23 | L'index par pays de l'écran Circuits : la tuile pose une puce, la croix ramène à l'index. Sa bascule vers des voitures « groupées par marque » est une piste **non retenue** — c'est un index de marques qui a été construit. Spec : `SPEC-index-bibliotheque.md`. |
| `pitbox-index-voitures.html` | 2026-09-23 | L'index des voitures, familles puis marques, et le croisement ET d'une seconde famille. **Sa section « Parcourir par pays » est à ne pas construire** (INDEX§6.3) : elle n'existe que pour juger de l'effet de mur. Spec : `SPEC-index-bibliotheque.md`. |
| `pitbox-maquettes.html` | 2026-09-11 | Les dix écrans de la refonte de navigation : rail à deux rangs, inventaire unique des compléments, anatomie de fiche commune. **Ses fiches voiture et circuit (écrans 5 et 7) sont dépassées** depuis le 2026-12-28 : l'aperçu est une scène (REFONTE§7.2). Sélecteurs de livrée et de tracé interactifs. Spec : `SPEC-refonte-navigation-et-fiches.md`. |
| `pitbox-ecran-pilote.html` | 2026-09-01 | L'écran Pilote et son geste central : survol = essai, clic = adoption. Montre les trois modes (corps d'origine, corps substitué, corps sans casque applicable). Spec : `SPEC-ecran-pilote.md`. |
| `pitbox-onglet-medias_1.html` | 2026-08-09 | L'onglet Médias d'une fiche voiture — captures, replays, backgrounds. |
| `pitbox-a-propos.html` | 2026-07-11 | L'écran « À propos » : identité, outils tiers, soutien, licences open source, mentions légales. Citée par `About.svelte`. |

## `archive/` — périmées, gardées pour le *pourquoi*

Elles montrent une navigation ou des écrans qui n'existent plus. On ne les
consulte pas pour savoir à quoi ressemble l'app, mais pour retrouver l'intention
d'origine d'un choix — et parfois pour comprendre *pourquoi* il a été défait.

| Maquette | Date | Ce qu'elle montrait, et ce qui l'a remplacée |
| --- | --- | --- |
| `pitbox-fiche-technique.html` | 2026-09-27 | La fiche technique d'une voiture en colonne à droite de l'aperçu : chiffres clés, mécanique en phrases, électronique en puces, courbe sous l'aperçu, mode édition avec la source de chaque champ. Remplacée le 2026-12-28 par le **bandeau sous la scène** (FICHE§7.1) ; du mode édition, seul l'emplacement a changé (une fenêtre). Gardée pour ses trois voitures d'origine aux données réelles et pour la provenance visible de chaque valeur. |
| `pitbox-navigation-options.html` | 2026-11-21 | Les deux structures possibles du panneau gauche, côte à côte dans leurs deux états : le type de session comme **valeur** (segments + deux entrées de page) contre le type comme **navigation** (quatre pages, `Opponents` indenté sous Race). La seconde a été retenue — une entrée et un concept en moins, au prix de types qui ne se comparent plus d'un coup d'œil. Gardée pour cet arbitrage. |
| `filtre-tags-mockup.html` | 2026-08-22 | Les filtres de bibliothèque en barre de contrôles permanente. Remplacée par les **puces** (`SPEC.md` §7.1) : onze contrôles sur ~200 px de hauteur pour quelqu'un qui en emploie un ou deux. Reste utile pour le *vocabulaire* des filtres. |
| `pitbox-biblio-session2.html` | 2026-07-03 | Barre latérale unifiée, bloc Session en haut, Add-ons et Atelier en deux colonnes. Antérieure au rail à deux rangs. |
| `pitbox-reglages-session.html` | 2026-07-04 | Réglages de session : adversaires en quatre modes, météo SVG, fourchette IA. Antérieure à la refonte du plateau et du bloc Conditions. |
| `pitbox-source-pack.html` | 2026-06-30 | L'affichage du pack d'origine : voitures sœurs, filtrer et désinstaller par pack. |
| `pitbox-fiche-B-revisee.html` | 2026-06-29 | Fiche voiture, image héros à gauche et données à droite. Antérieure à l'anatomie de fiche commune de la refonte. Encore citée par `DetailPage.svelte`, qui a depuis été réécrit. |
| `pitbox-vues-transversales.html` | 2026-06-29 | Les trois écrans transversaux Skins / Sons / Apps. **Supprimés** : ils classaient par mécanique d'installation, et leur contenu est dans l'inventaire des compléments. |
| `pitbox-mockup.html` | 2026-06-29 | La toute première maquette interactive. C'est d'elle que `styles/global.css` a tiré les jetons du design system — le fichier le dit en tête. À ce titre elle est la source d'origine de l'UI, même si aucun de ses écrans ne ressemble encore à l'app. |
