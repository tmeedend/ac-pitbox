# Les pièges déjà payés

Les conventions de `CLAUDE.md` et de `.claude/rules/` tiennent chacune en une
ou deux phrases. Ce document garde **le bug réel qui a fait naître chacune** :
le symptôme, souvent très loin de la cause, et pourquoi il ne se voyait pas en
développement. On le lit quand une règle paraît arbitraire, avant de la
contourner.

## Persistance (règle d'or n°6)

**`localStorage` perdait des réglages.** `localStorage` n'est pas garanti
synchrone sur disque côté WebView2 : l'écriture part dans le buffer du
navigateur, et une fermeture de l'app juste après peut la perdre. Constaté
plusieurs fois avant que la règle ne soit écrite (duo voiture/circuit, colonnes
de bibliothèque, vue galerie/tableau…) : le réglage survivait tant que l'app
restait ouverte, jamais à un vrai redémarrage. Le genre de bug qui se reproduit
à l'identique tant que le remède n'est pas systématique.

**Une écriture ratée en silence.** `invokeSafe` (délai de 5 s puis valeur par
défaut) protège une *lecture* ; appliqué à une *écriture*, il rend
« enregistré » une commande qui n'a rien écrit. Constaté : `ui_prefs.json`
inchangé pendant six heures d'utilisation, corps et tenues de pilote adoptés
puis disparus au redémarrage, sans un mot nulle part. Et une promesse rejetée
dans la file d'écritures gelait toutes les suivantes jusqu'au démarrage
suivant.

## Import (règle d'or n°3)

**Des assets du jeu sortis de leur voiture.** `body_shadow.png`,
`tyre_*_shadow.png` et `logo.png` — de vrais assets AC vivant à la racine du
dossier voiture — ont été déplacés en `resources/` sur 23 mods, parce que le
classement se fondait sur l'extension et la profondeur au lieu de
l'appartenance au mod. `scripts/audit-resources.ps1` audite et répare
l'existant.

## Réactivité Svelte

**Un curseur qui rechargeait toute la fiche.** Bouger un curseur de l'aperçu 3D
relançait le chargement complet de la fiche détail — skins rechargés, skin
sélectionné réinitialisé, aperçu remonté et retour à la photo — parce que
l'effet de chargement lisait une préférence (`peekUiPref`), donc s'abonnait à
toutes. Côté écriture, `setUiPref` non `untrack`é a produit une boucle infinie
de 285 000 appels.

**Un aperçu vide à la première ouverture.** L'aperçu de l'écran des vignettes
n'affichait que son fond à la première ouverture, et il fallait changer de
preset — donc toucher la seule dépendance qui avait été lue avant la garde —
pour que les voitures apparaissent. Ce qui était lu *sous* la garde n'avait
jamais été enregistré.

**Une `Map` qui ne retrouvait rien.** La carte Ressources fusionnée demandait
la notice d'une livraison voisine au mod de la fiche, d'où « dossier ressources
introuvable » sur une voiture qui n'en a pas : la table était clée par l'objet,
et l'objet relu dans le `{#each}` était le proxy du `$state`. Comme ce genre de
table a presque toujours un repli raisonnable, l'échec est muet et le symptôme
sort ailleurs.

## Zoom et défilement

**Trois fois le même bug de zoom.** Le menu contextuel décalé ; puis les listes
déroulantes (skin de la colonne de session, tenue par défaut) ouvertes très en
dessous de leur bouton jusqu'à sortir de l'écran ; puis les colonnes de
bibliothèque élargies de 10 % à la première prise de poignée. À chaque fois une
mesure en pixels réels reportée dans un `style` en pixels CSS : le facteur
appliqué deux fois, un écart qui grandit avec la distance au coin haut-gauche,
invisible à 100 % donc en développement. Même famille : une modale en `85vh`
montait à 106 % de l'écran à 125 %, boutons hors champ.

**Une coquille coincée hors champ.** `scrollTo()` et `scrollTop = …`
fonctionnent sur un élément en `overflow: hidden`, alors que la molette ne peut
plus le ramener : bande noire sous la fenêtre, barre de titre hors champ, seul
un redémarrage efface. Vécu deux fois sur le sommaire de l'onglet Wikipédia :
par `scrollIntoView()`, qui fait défiler *tous* les ancêtres jusqu'à la
fenêtre, et par un chercheur d'ancêtre scrollable qui remontait trop haut
(l'`overflow-y` calculé de l'élément racine vaut « auto », pas « visible »). La
règle était écrite et commentée dans deux fichiers ; elle était quand même
violée dans deux autres — d'où la porte de `check-conventions`.

## i18n

**Une clé brute à l'écran.** `detail.showroom` s'est affichée telle quelle :
`t()` rend la clé quand elle manque, sans rien casser. De même
`library.filterModel`, des semaines en libellé de filtre, avant que
`check-conventions` ne vérifie les clés littérales.

## Base SQLite

**Un mod qui ne s'activait plus, sans un mot.** Une colonne lue par un `SELECT`
mais oubliée dans `migrate()` : le SELECT rate, les appelants *best-effort*
(`let _ = …`) avalent l'erreur, et le mod s'importe normalement mais ne
s'active plus. Rien dans le typage ne relie la liste de colonnes d'un SELECT à
celle des `ALTER` ; `overlay::tests::every_listing_runs_on_a_fresh_database`
vient de là.

**Une table livrée figée chez l'utilisateur.** Tout `tag-rules.json` a été semé
une fois chez l'utilisateur puis figé : recopié, il était devenu sa vérité et
plus aucune mise à jour ne l'atteignait. Il est désormais migré et mis de côté.

## Backend

**La fenêtre figée au premier démarrage.** `list_library` prenait 0,37 s à
chaud et 2,4 s au premier démarrage, sur le fil de la fenêtre ; l'écart ne se
voit jamais en développement, où tout est en cache. Et ces chiffres viennent
d'une machine haut de gamme (Ryzen 7800X3D, NVMe).

**« Zéro droit admin », sauf pour les apps.** Un circuit plantait derrière une
junction : `create_junction` est passé de `mklink /J` à `mklink /D` pour tout le
monde, en gardant son nom. Les voitures et circuits sont ensuite passés aux
hardlinks, mais apps, livrées et autres mods sont restés sur un symlink, qui
échoue sans le mode développeur — en mode hardlinks, personne ne le vérifiait.
Invisible sur une machine de développeur, où ce mode est actif : les tests de
liens se jouent aussi **mode développeur coupé**.

**Une dérive dont le fautif est la bibliothèque.** Le Dossier du jeu signalait
`data.acd` « modifié depuis la pose » sur 17 voitures : le fichier du jeu était
celui de l'auteur, et c'est la bibliothèque qui avait changé. Content Manager
écrit dans le fichier sur place, donc à travers le hardlink, puis remet une
sauvegarde neuve dans le jeu. **Un hardlink ne protège pas la bibliothèque d'un
programme qui écrit sur place**, et redéployer aurait effacé le bon exemplaire.

**Un binaire de test qui ne démarre plus.** Importer `tauri::{AppHandle,
Emitter}` dans un module métier rend le binaire de test de la lib inexécutable
(`STATUS_ENTRYPOINT_NOT_FOUND`, 0xc0000139, avant le premier test). Trouvé par
bissection sur `bulk.rs` : 253 tests passent sans l'import, zéro avec.

**Des milliers de dossiers dans `%TEMP%`.** Des tests créaient leur dossier par
`std::env::temp_dir()` et le nettoyaient par `remove_dir_all` en fin de test —
jamais atteinte quand le test échouait. D'où `crate::testutil::temp_dir`, qui
nettoie sur `Drop`.

## Front, tests

**Une table d'alias inatteignable.** Le premier test de `displayName.ts` (ses
règles de coupe se contredisent) a trouvé une table d'alias qu'aucun chemin
n'atteignait : c'est le genre de fonction que Vitest sert à vérifier.

## Documentation et méthode

**Des règles qui n'existaient que dans le journal.** Sur Story Mode L1, une
dizaine de règles du moteur (frais payés au lancement, tirage conservé dans la
sauvegarde…) n'étaient écrites que dans `docs/CHANTIERS.md`, pas dans la spec :
elles ne pouvaient plus être relues ni contestées. D'où l'étape 1 de « Fin de
tâche » dans `CLAUDE.md`.
