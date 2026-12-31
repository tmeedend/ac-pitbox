# Disciplines et règlements

Ce que Pit Box sait des règles d'une discipline sur une période : barèmes,
résultats retenus, réglages conseillés, arbitrage, et l'app Pit Box qui juge en
jeu. Le règlement est l'entité du `CHAMP§9` ; cette spec dit ce qu'il porte et
ce que Pit Box en fait.

**Dix disciplines : Grand Prix** (§9), **Coupe de marque** (§10), **GT**
(§11), **Prototypes d'endurance** (§12), **Tourisme** (§13), **Formules de
promotion** (§14), **Monoplaces américaines** (§15), **Stock-car** (§16), **Sport-prototypes historiques** (§17) **et
Karting** (§18). Les autres viendront une à une, sur
leur modèle ; drift et rallye restent hors du cadre.

Les faits de chaque règlement (barème, résultats retenus, nombre de courses,
réglages conseillés, règles arbitrées) ne sont pas dans cette spec : ils sont
dans un fichier de données embarqué par discipline, à côté de
`src-tauri/crates/championship/data/grand-prix.json`, avec leurs sources. En
cas d'écart entre un chiffre écrit ici et ce fichier, le fichier fait foi.

## 1. Le principe

**Un règlement reproduit une compétition réelle**, et la discipline dit
comment les découper. Grand Prix : un règlement par saison, groupé par ère —
chaque saison réelle est un règlement exact ; l'ère regroupe les saisons où le
barème ne change pas, et porte la fiche d'explication commune. Le joueur
choisit « Grand Prix 1988 », pas « l'ère 1981–1990 ». Coupe de marque : un
règlement par format de coupe, saison actuelle seulement (§10). GT : un
règlement par championnat réel actuel, sprint et endurance (§11).
Prototypes d'endurance : un règlement par championnat réel actuel, et une
saison par règlement pour le Groupe C, comme Grand Prix (§12). Tourisme : une
saison par règlement, comme Grand Prix, plus les muscle cars américaines actuelles (§13).
Formules de promotion : un règlement
par échelon actuel, et un par période de règlement pour l'historique (§14).
Monoplaces américaines : la saison actuelle et les 500 miles d'Indianapolis
seuls (§15). Stock-car : l'ovale court, puis un règlement par période du
championnat américain, de 1975 à 2026 (§16). Sport-prototypes historiques :
un règlement par période de règlement du championnat du monde de 1962 à
1981, et un pour la série nord-américaine de 1966 à 1974 (§17). Karting : un règlement par format et
par type de départ (§18).

**Chaque règle a sa solution**, parmi cinq :

| Solution | Sens |
| --- | --- |
| AC | le jeu le gère, Pit Box le règle au lancement |
| Réglage Pit Box | Pit Box l'applique hors du jeu : calcul des points, construction de la grille |
| App Pit Box | l'app Lua CSP de Pit Box observe la course et juge ce qui se mesure sans ambiguïté (§6) |
| Mod prérequis | un mod existant le fait ; le règlement le déclare et Pit Box dit s'il manque |
| Ignoré | pas géré, et la fiche le dit |

**Pit Box écrit lui-même ce qu'il peut écrire.** Un mod n'est prérequis que
quand Pit Box ne sait pas faire la même chose dans sa propre app.

## 2. Le règlement

| Partie | Contenu | Lien avec la saison |
| --- | --- | --- |
| Fait foi | barème par position et de sprint, pole, meilleur tour, participation, résultats retenus, écuries, coefficient de la dernière manche du calendrier ; classes et classement général (§4.4), barèmes par épreuve et points intermédiaires (§4.5), bonus de victoire et barème au-delà de ses places (§4.2), étapes (§4.8), phase finale (§4.9) | lu à chaque calcul : changer de règlement change le classement |
| Réglages conseillés | format de week-end, règle de grille, règle des 107 %, couvertures, longueur de course de référence ; les séances et les horaires de la saison réelle quand une source les donne (`CHAMP§6.3`), jamais l'étalement | copiés à l'application, jamais liés (§3) |
| Règles arbitrées | ce que l'app Pit Box juge pendant la course, ou Pit Box au retour (§5), et le type de départ, arrêté ou lancé (§6.3) | lues au lancement et au retour |
| Fiche d'explication | le texte de l'ère, la ligne propre à la saison, ce qui n'est pas arbitré, les sources | affichée au choix, au jugement d'un incident, renvoyée au connecteur |
| Prérequis | apps ou mods nécessaires, familles de voitures conseillées | dits avant le lancement, jamais bloquants (§7.4) |
| Identité | discipline, puis saison et ère, ou format | affichée dans la liste |

**Les règlements livrés sont relus depuis l'embarqué à chaque chargement** et
ne se modifient pas : on les copie (« Copier pour modifier »). Une copie est un
règlement de l'utilisateur, qui garde sa discipline et sa saison d'origine.

**Les noms sont neutres** : « Grand Prix 1988 », « Coupe de marque — deux
sprints ». Aucune marque déposée, aucun nom de compétition ni de constructeur,
aucun nom de mod, aucun logo ; ces noms ne vivent que dans les sources du
fichier de données. Les barèmes, eux, sont exacts. **Les textes d'époque font exception** (`CHAMP§14.1bis`,
décision du 2026-12-13, `LOT-refonte-championnats.md` §11) : ils peuvent nommer
des voitures, des marques et des championnats réels, comme les voitures
conseillées nomment des voitures. Un nom de règlement, jamais.

**Une saison datée hérite du règlement de sa période** (`seasons` des données
livrées de stock-car et de monoplaces américaines ; le monde des Groupe C fait
de même par son code) : elle en reprend le barème, les étapes, la phase
finale et les réglages conseillés, et ne porte que ce qui change cette
année-là — un barème d'épreuve, un calendrier réel, un plateau (`CHAMP§7`).
Une saison qui change le barème d'une épreuve en donne la liste entière, qui
remplace celle de la période. Ni l'une ni l'autre ne modifie la période : qui
ne choisit pas la saison retrouve le règlement de la période tel quel.

**Les quatre anciens règlements livrés** (*F1 moderne*, *Historique*,
*Points de participation*, *Sans points*) sont retirés, sans migration :
aucune version avec les championnats n'a été diffusée.

## 3. Appliquer un règlement

**Choisir un règlement propose d'appliquer aussi ses réglages conseillés.**
Accepté, Pit Box les copie dans la saison ; refusé, la saison garde les siens.
Dans les deux cas, ils restent modifiables, et rien n'est imposé. Un
championnat neuf part de la dernière saison Grand Prix, réglages conseillés
appliqués.

**L'écart se voit réglage par réglage.** Sous chaque champ couvert par le
règlement, la ligne d'origine qui existe déjà (`CHAMP§5.3`) dit d'où vient la
valeur : *selon le règlement 1988*, ou *changé · 1988 : valeur*, avec
« rétablir ». L'en-tête de la carte compte les réglages changés et offre de
tout rétablir. L'écart ne se juge qu'au niveau de la saison : une manche qui
surcharge un réglage garde sa ligne de surcharge habituelle.

**Le format conseillé s'applique tel que la saison le court** : ses sessions,
enchaînées le jour de la course tant que la saison n'étale pas son week-end
(`CHAMP§6.3`), avec les jours et heures de la saison réelle ou du modèle sinon. Une saison
réelle y met ses propres séances (`CHAMP§6.3`). L'écart compare les
qualifications et les courses — leur nombre, leur ordre, leur règle de
grille. Ni une durée, ni le choix des essais (réels, courts, aucun), ni les
jours et les heures ne sont un écart : ils sont au joueur.

**La longueur de course.** Le règlement porte la longueur de référence quand
le règlement réel la fixe (une distance, une durée maximale) ; quand c'est
l'épreuve qui la fixe, c'est la manche. Le joueur choisit une fraction, et le
temps accéléré et l'usure suivent ce facteur (`SESSION§3.3`).

## 4. Les points

Tout se calcule au classement, jamais stocké (`CHAMP§9.3`).

### 4.1 Les résultats retenus

Trois formes : tous, les N meilleurs, ou les N meilleurs de chaque moitié de
saison (Grand Prix 1967–1980).

**Un calendrier de la même longueur que la saison réelle** applique la règle
telle quelle. **Un calendrier différent garde la même proportion**, arrondie
au plus proche, à la demie vers le haut, et jamais moins d'un résultat : 11
sur 16 devient 6 sur 8. Une saison coupée en deux garde aussi la proportion de
ses moitiés : la première moitié d'un calendrier de N manches compte la même
part de manches que celle de la saison réelle. L'écran dit la transposition
(« 6 meilleurs sur 8, transposé des 11 sur 16 de 1988 ») dans la carte des
points, parce qu'elle change quand le calendrier change. La valeur se modifie
après application, comme tout réglage conseillé.

Les résultats retenus portent sur les **pilotes** ; le classement des écuries
retient tout, sauf quand le titre est celui des marques (§17.2) : leur
classement retient alors comme celui des pilotes. **Un classement par catégorie peut retenir autrement** que le
général (muscle cars américaines : les 9 meilleurs sur 12 au classement Pro/Am, tous au
général) ; la transposition s'y applique de même.

### 4.2 Ce que le modèle ajoute

- **Le meilleur tour sous condition** : il ne marque que si son auteur est
  classé dans les N premiers (Grand Prix 2019–2024 : 10).
- **Les écuries « meilleure voiture »** : seule la mieux placée des voitures
  d'une écurie marque à chaque course (Grand Prix 1958–1978). Une saison sans
  titre des écuries (avant 1958) n'a pas de classement des écuries. Le point
  du meilleur tour compte pour l'écurie de son auteur, comme en 2019–2024.
- **Les écuries « deux meilleures voitures »** : la même règle, avec les deux
  mieux placées (Tourisme 1999, §13).
- **Le point du tour mené** : un point à chaque voiture qui a mené au moins
  un tour d'une course, au plus un par course ; le sprint d'un week-end qui
  en a un n'en donne pas (Tourisme 1998–1999, §13). Il se lit dans le
  fichier de résultat du jeu, comme les tours menés (§10.2).
- **Le bonus de victoire** : des points au vainqueur d'une course principale,
  en plus du barème (Stock-car 2004–2016, §16) ; un sprint ou une manche
  qualificative n'en donne pas.
- **Le barème au-delà de ses places** : par défaut, une place au-delà de la
  liste ne marque rien. Un règlement peut aussi **répéter le dernier palier**
  — chaque place suivante marque comme la dernière listée (monoplaces américaines : 5 à
  partir du 25e) — ou **suivre la taille du plateau** : le premier marque
  autant que de partants, puis un de moins par place, le dernier 1
  (Stock-car 2011–2016). Un abandonné marque sa place, comme dans le barème.
- **Le barème des voitures classées** : chaque voiture classée au-delà de la
  liste marque son dernier palier, un abandon rien (championnat du monde
  2014–2016 : un demi-point, §12).
- **Le multiplicateur d'une manche** multiplie les points de ses courses,
  jamais ceux marqués en qualification : la pole des 24 heures doublées de
  2014–2016 vaut 1. Un point de pole que le règlement verse à la course se
  multiplie avec elle. Il peut être décimal (×1,3, ×0,5). Il vient, dans
  l'ordre, de la manche elle-même (§14.2), de son épreuve (§4.5 : les
  24 heures doublées, une course trop courte à moitié, §17), du coefficient
  de la dernière manche du règlement (Grand Prix 2014 : 2 — il suit le
  calendrier, c'est toujours la dernière manche qui compte double), sinon 1.

**Un import `.champ` ne reprend jamais un règlement livré**, même de barème
identique : une saison apporterait des règles que le fichier ne dit pas,
les résultats retenus d'abord. Il reprend un règlement de l'utilisateur
identique, ou en crée un.

Ignoré : les points partagés d'une voiture partagée (Grand Prix 1950–1957),
puisque AC ne fait pas changer de pilote hors ligne. Une course AC va à son
terme : les points réduits d'une course arrêtée tôt ne se déclenchent pas
d'eux-mêmes, et le joueur qui veut les reproduire met sa manche à ×0,5.

### 4.3 Le classement d'une voiture qui n'a pas fini

Pit Box suit le classement d'AC. Le seuil réel (une part de la distance du
vainqueur) reste à sourcer avant d'en faire une règle.

### 4.4 Les classes

**Le règlement déclare ses classes**, et la saison les donne à ses engagés
(`CHAMP§7.3`) : ses classes de voiture, chacune avec les tags et familles qui
y mènent ; ses catégories de pilote, chacune avec sa plage de niveau d'IA et
son explication ; et s'il a un classement général. Points, pole et meilleur
tour se jugent dans chaque classe, avec le même barème. Un règlement sans
classes est à classe unique, comme aujourd'hui.

### 4.5 Le barème selon l'épreuve

- **Plusieurs barèmes nommés par la durée de l'épreuve** (3 h, 6 h, 24 h) :
  chaque manche choisit le sien parmi ceux du règlement ; sans choix, elle
  prend le barème du règlement. Un barème d'épreuve peut aussi porter des
  points de Superpole par place (24 h : 3-2-1, au général, §11.3).
- **Une épreuve peut multiplier les points** de la manche qui la court
  (§4.2) : ×2 pour les 24 heures de 2014–2016, ×1,3 ou ×1,6 selon la
  longueur en 1962–1965, ×0,5 pour une course trop courte en 1968–1969.
- **Une épreuve a aussi ses règles** : ses paramètres d'arrêt obligatoire et
  de temps de conduite (§6.1, §6.2) passent devant ceux du règlement, et elle
  peut n'avoir aucun arrêt obligatoire. Une manche sans épreuve suit le
  règlement.
- **Les points intermédiaires** : un barème d'épreuve peut donner des points
  en cours de course, à une part de la course (24 h : après 6 h et après
  12 h, soit au quart et à la moitié). Ils tombent **à la même part de la
  course jouée** : une course de 24 h jouée en 6 h en donne après 1 h 30 et
  après 3 h. Le classement intermédiaire se lit dans le fichier de résultat
  du jeu, comme les tours menés (§10.2) : c'est l'ordre des voitures la
  première fois que le premier passe la ligne après cette part du temps de
  course, par tours bouclés puis par temps. Une voiture n'a pas besoin de
  finir pour les garder.
- **Les points de qualification d'une épreuve** : un barème d'épreuve peut
  donner des points à chaque place de sa qualification (Indianapolis : 12 au
  premier, un de moins par place jusqu'au 12e). Ils remplacent alors la pole
  du règlement pour cette manche, et un règlement sans barème de
  qualification ne marque la sienne qu'à ces manches-là (§15).
- **Les demi-points** : un barème peut donner des demis (16,5 ; 9,5 ; 0,5),
  et le classement les affiche tels quels.

### 4.6 Le lest au succès

Un règlement peut ajouter du poids aux voitures selon leurs résultats : des
kilos par place d'arrivée, des kilos retirés pour une course finie hors des
points, un plafond. Pit Box le calcule depuis les résultats enregistrés et le
pose à chaque voiture au lancement, en plus du ballast de son engagé.

- Il vaut **pour la manche suivante**, jamais entre deux courses d'une même
  manche.
- Seules les courses qui rapportent des points comptent — un sprint aussi,
  mais pas la course qualificative d'un week-end à deux étages (§13.3) — et
  seules les voitures classées à l'arrivée : un abandon ne change rien.
- Il ne descend jamais sous zéro ; un nouvel engagé part à zéro.
- Si le règlement le dit, un invité (§4.7) porte le lest du mieux classé de son
  écurie.
- Il est arrondi au kilo, et le jeu ne donne pas plus de 100 kg à une IA.

Le classement des pilotes montre les kilos de la prochaine manche.

### 4.7 Les invités

**Un engagé peut être « invité »**, dans toutes les disciplines : il court,
compte sur la grille et à l'arrivée, mais ne marque rien — ni points de place
ni points de bonus. Les points, les victoires et le lest passent aux voitures
suivantes, comme s'il n'était pas là. Il ne marque pas pour son écurie, et ferme le classement, sans
rang.

### 4.8 Les étapes

**Une course peut se couper en étapes** (Stock-car depuis 2017, §16) : à une
part de la course, l'ordre du moment marque son propre barème (10 au premier,
un de moins par place jusqu'au 10e), puis la course est neutralisée derrière
la voiture de sécurité (§6.4) et repart. La fin d'une étape se compte en tours : le premier tour que le
premier boucle après cette part des tours de la course, le tour de
formation d'un départ lancé mis à part ; une étape qui tomberait sur le
dernier tour ou au-delà n'a pas lieu. L'ordre se lit dans le fichier de
résultat du jeu, comme les points intermédiaires (§4.5) : une voiture n'a pas
besoin de finir pour garder ses points d'étape. Seule la course principale a
des étapes ; le vainqueur d'une étape est compté pour la phase finale (§4.9).

**Pit Box place les étapes à une part de la course**, 30 % et 60 % : la série
réelle les fixe tour par tour, circuit par circuit, et une part suit une
course raccourcie.

**Une étape que la neutralisation termine plus tôt** (§6.6, stock-car 2026)
compte à ce tour-là, pas au tour prévu ; dans le premier tour de course, encore
inachevé, elle compte à la fin de celui-ci.

### 4.9 La phase finale

**Après une saison régulière, une phase finale décide du titre** (Stock-car
depuis 2004, §16). Elle est écrite pour le calendrier réel (36 manches, dont
26 de saison régulière) ; **un calendrier d'une autre longueur en garde la
même part**, arrondie, au moins une manche par partie et la finale à une
manche. Un calendrier trop court pour la tenir se classe sans phase finale.

- **Qui se qualifie**, au terme de la saison régulière, classée par points
  puis par victoires : les N premiers ; si le règlement le dit, les
  vainqueurs d'une course d'abord, dans la limite des N places ; ceux à moins
  d'un écart de points du premier (l'écart réel ramené à la part de saison
  régulière jouée) ; des **jokers**, les plus victorieux d'une bande du
  classement (11e à 20e).
- **Le recalage** : chaque qualifié repart d'une base, plus un bonus par
  victoire, par étape gagnée et selon sa place en saison régulière. Un
  joker ne prend que la base.
- **Les tours éliminatoires** : après chaque partie, seuls les premiers
  continuent, recalés à nouveau ; les autres sont éliminés. Si le règlement
  le dit, une victoire dans une partie qualifie d'office pour la suivante.
- **La finale** : à la dernière course, chaque finaliste repart de la
  dernière base, sans bonus, et marque sa seule place parmi les finalistes ;
  le premier d'entre eux à l'arrivée est champion.

Le classement range les qualifiés en tête (les finalistes dans l'ordre de
la finale), puis les éliminés, les plus tard sortis d'abord, puis les
autres, qui gardent leurs points ordinaires. Une pénalité de points compte
partout. La phase commence dès que la saison régulière est courue, ou dès
qu'une de ses manches l'est ; d'ici là, le classement est ordinaire. Le
classement des pilotes dit, sur la ligne de chacun, s'il est en phase
finale, éliminé (et à quelle partie) ou finaliste.

## 5. L'arbitrage

Il suit la réalité : certaines infractions se sanctionnent pendant la course,
d'autres après. **Les trois moments aboutissent à la pénalité du `CHAMP§10.2`**
(temps, places, points, places de grille, disqualification) : aucune autre
mécanique.

| Moment | Pour quoi | Qui juge | Exemples |
| --- | --- | --- | --- |
| Pendant la course | ce qui se mesure sans ambiguïté | l'app Pit Box, affiché tout de suite | faux départ, ravitaillement interdit, vitesse dans la voie des stands |
| Après la course, automatique | ce qui demande toute la course | Pit Box, au retour, d'après le journal de l'app | limites de piste cumulées, composés obligatoires |
| Après la course, par le joueur | ce qui demande un jugement | le joueur, sur l'écran de résultat (§7.3) | accrochage, défense trop agressive |

**Une sanction en course ne s'impose directement qu'à la voiture du joueur.**
Pour une IA, l'app passe par ses arrêts aux stands quand la sanction en est un
(drive-through), sinon la sanction devient un temps ajouté au retour.

**Les pénalités d'AC ne servent pas en championnat.** Elles ne couvrent que les
coupes de piste (ralentissement imposé) et le faux départ, et l'app Pit Box juge
les deux selon la discipline. **Une manche part toujours avec les pénalités et
la sanction du faux départ désactivées**, quoi que dise l'écran de session : la
même faute serait punie deux fois. Une session isolée, que rien n'arbitre,
garde les deux réglages du jeu (`SESSION§3`).

**Une règle dont le prérequis manque n'est pas arbitrée**, et la fiche le dit.
Sans l'app Pit Box en état de marche (CSP trop ancien, accès à la physique
refusé), aucune règle de l'app n'est arbitrée : la course se court, le retour
le dit.

## 6. L'app Pit Box en jeu

Une app Lua CSP, livrée dans Pit Box et **reliée au jeu le temps d'une
session** : une jonction `apps/lua/pitbox_referee` vers les données de Pit
Box, comme l'app des vignettes (`GRILLE§7.1`), posée avant le lancement d'une
manche dont le règlement arbitre quelque chose, retirée à la fermeture du jeu
et par un balayage au démarrage. Rien du jeu n'est écrit (règle d'or n° 5).
**Elle n'est jamais un prérequis** : Pit Box la relie lui-même, et un échec
laisse la manche se lancer sans elle. Elle lit les règles arbitrées de la
session dans `DocumentsAssetto Corsapitbox_refereejob.json`, et y écrit
un journal que Pit Box range à la fermeture du jeu dans ses données
(`referee/journals/<championnat>/`), avant de le lire au retour.

| Fonction | Ce que l'app fait | Moment |
| --- | --- | --- |
| Limites de piste | compte les sorties en course (quatre roues hors piste), avertit le joueur des trois premières, puis annonce 5 s par sortie au-delà ; sans ralentissement imposé. Une place gagnée pendant une sortie est à rendre dans le tour, sinon 10 s (§6.6) | pendant, temps ajouté au retour |
| Faux départ | mesure l'avance prise avant le départ : drive-through appelé jusqu'en 2019 ; dès 2020, 5 s sous 2 m d'avance, 10 s au-delà, un drive-through appelé dès 5 m ; une saison d'époque, sa propre sanction (§6.6) | pendant, ou temps ajouté au retour |
| DRS | ne l'ouvre qu'à moins d'une seconde de la voiture devant, mesurée quand il s'ouvre dans la zone, à partir du troisième tour, sur piste sèche, pour le joueur et les IA ; refusé, il reste fermé jusqu'à la fin de la zone | pendant |
| Ravitaillement interdit | remet l'essence d'avant l'arrêt ; un ajout qui n'a pas pu être remis disqualifie | pendant, ou au retour |
| Essence du départ sans ravitaillement | si un plein ne permet pas de courir la course, 10 % de marge comprise, Pit Box avertit dans l'assistant puis sur la manche, pour la voiture la plus gourmande ; il ne change ni la consommation ni la durée. Une saison à allocation a son propre avis (§12.3). L'app complète chaque IA jusqu'à de quoi finir, 10 % de marge comprise, au plus son réservoir et, là où la saison en a une, son allocation (§12.3), jamais moins que ce que le jeu lui a donné, et empêche le jeu de l'appeler au stand pour de l'essence ; le joueur à court est averti sur la grille — le jeu ne montre aucune app dans son menu — et remplit lui-même. La consommation est celle que la voiture annonce (`fuel_cons.ini`), au taux de la course : une voiture qui n'en annonce pas garde l'essence et les arrêts du jeu, comme toute course au temps | avant le départ, et au départ |
| Changement de pneus interdit | avertit le joueur à l'entrée des stands ; relève le changement de gomme au stand, annonce les 20 s (un drive-through en temps) et les compte dans la direction de course, une fois par course | pendant, temps ajouté au retour |
| Deux gommes sèches | appelle chaque IA une fois à son stand, entre 30 et 70 % de la course, réparties pour ne pas rentrer ensemble, et lui met la gomme sèche suivante de sa voiture ; rappelée à chaque tour si elle n'est pas rentrée, jamais dans le dernier tour, ni quand l'entrée des stands est fermée ; tout autre arrêt, celui d'un arrêt obligatoire compris, sert aussi à en changer. Elle rentre plus tôt dès qu'un pneu a perdu 5 % de son adhérence, et une fois la règle tenue, s'arrête encore si des pneus neufs lui feraient gagner plus que les 30 s d'un arrêt ; l'usure est celle que la voiture annonce (`tyres.ini`), une voiture qui n'en annonce pas garde le seul arrêt prévu. Une voiture qui n'a qu'une gomme sèche ne s'arrête pas. Relève les gommes du joueur, seul puni s'il n'en court qu'une ; tant qu'il n'en a couru qu'une sur piste sèche, le lui rappelle à chaque entrée aux stands et dans la direction de course, qui le montre aussi pour l'IA que la caméra suit, puis dit la règle tenue ; une seule gomme, sur piste restée sèche, disqualifie | pendant, disqualification au retour |
| La voiture du joueur en autopilote | menée comme une IA tant que l'autopilote conduit : appelée au stand pour ses gommes, un arrêt obligatoire ou une pénalité, tenue à l'allure des neutralisations. Le joueur reste jugé sur le reste, disqualification comprise, et son essence reste la sienne | pendant |
| Vitesse dans la voie des stands | au-dessus de la limite de la session, drive-through appelé ; une saison d'époque, sa propre sanction, et une amende hors course (§6.6). Le joueur au volant seulement : une IA, ou l'autopilote, entre à la vitesse que le jeu lui donne, souvent trop haute | pendant |
| Arrêt obligatoire | à l'ouverture de la fenêtre, avertit le joueur et appelle les IA au stand, où le jeu les retient la durée minimale ; relève chaque arrêt, son moment et sa durée à l'arrêt | pendant, temps ajouté au retour |
| Départ lancé | tient les IA en files derrière le premier pendant le tour de formation, et relève qui part avant le feu vert (§6.3) | pendant |
| Voiture de sécurité | sort après une voiture arrêtée en piste, à l'appel du joueur ou à chaque fin d'étape, tient les IA en file derrière le premier, relance comme un départ lancé (§6.4) | pendant |
| Journal des incidents | note contacts et sorties avec leur moment (tour, temps de course) | au retour (§7.3) |

**Un règlement de l'utilisateur règle les paramètres de ses règles** : les
avertissements et les secondes des limites de piste, la sanction du faux
départ (temps ou drive-through), l'écart et le premier tour du DRS. Un
paramètre qu'il ne fixe pas garde la valeur du tableau ci-dessus, celle de sa
saison ; un paramètre fixé sur une règle éteinte n'arbitre rien.

**Un drive-through** se purge au passage suivant dans la voie des stands — un
drive-through appelé alors qu'on y est déjà ne s'y purge pas — : une IA est
appelée à s'arrêter, et **Pit Box juge seul que le joueur l'a purgé**. L'app
ne demande jamais de pénalité au jeu, dont la bannière n'a ni notre aspect ni
celui de l'époque ; l'annonce dit
lequel est purgé, un passage pouvant en purger un et en valoir un autre. Non
purgé à la fin de la course, il devient 20 s ajoutées. **Seule la course est jugée** ; une
qualification seule et sa course d'un tour ne le sont pas. **Les sanctions
jugées au retour sont des pénalités automatiques** de la manche, remplacées si
le lancement est recouru ; celles du joueur restent.

**L'accès à la physique se vérifie au démarrage de l'app** (`physics.allowed()`),
et l'app dit à l'écran quand il est refusé. Un jeu sans CSP, sous un règlement
qui arbitre quelque chose, est signalé en avertissement sur la saison et ses
manches. **Une version minimale de CSP** est fixée ; une version plus ancienne
est signalée avant le lancement (§7.4).

**Revoir un incident** ouvre le replay de la session dans le jeu, et l'app se
place à l'instant de l'incident.

**Une version de développement de Pit Box lance l'app en mode test**, jamais
une version livrée : une seconde fenêtre de l'app montre les derniers messages
au joueur et les derniers faits du journal, et confie la voiture du joueur au
pilote automatique à la demande ; la fenêtre principale ne change pas
(`docs/essais-championnats/`).

### 6.1 L'arrêt obligatoire

Une seule règle sert à toutes les disciplines (Coupe de marque §10.2, GT
§11) ; ses paramètres viennent du règlement :

- **combien d'arrêts** (un à trois), **dans quelle fenêtre** : en minutes
  depuis le départ, ou en part de la distance (Tourisme : entre 15 et 70 %) ;
  un arrêt compte s'il commence dedans ;
- **les pneus changés** : un arrêt ne compte que s'il change au moins le
  nombre de pneus voulu (Tourisme : deux) ;
- **ce qui se mesure** : le temps à l'arrêt, ou le temps de l'entrée à la
  sortie de la voie des stands ; **le temps minimal**, pour toutes les voitures
  ou pour une catégorie seulement (GT : Bronze) ;
- **le changement de pilote**, pour un équipage (`CHAMP§7.4`) ;
- **les sanctions** : celles du règlement réel, servies comme lui les sert.
  **Un stop-and-go se sert en course** : le joueur en est averti et doit
  s'arrêter à son stand au moins sa durée au passage suivant ; une IA est
  appelée au stand et retenue le temps voulu. Il ne devient du temps ajouté
  que s'il n'est pas servi avant la fin : le temps d'un drive-through non
  servi (20 s) plus sa durée. Une sanction que le règlement réel donne en
  temps ajouté reste du temps ajouté. Un arrêt qui sert un stop-and-go ne
  compte pas comme arrêt obligatoire. **Aucun arrêt disqualifie**, partout :
  le règlement réel ne le dit pas, et c'est la seule sanction qui ne laisse
  aucun avantage.

**Les arrêts qui comptent** sont les premiers commencés dans la fenêtre,
puis, s'il en manque, les plus tôt commencés hors d'elle ; ils se jugent dans
cet ordre, et la sanction d'un arrêt court d'une seconde au plus ne sert
qu'une fois par course — les suivants prennent celle d'un arrêt court.

Une fenêtre en part de la distance se mesure aux tours que la voiture a
bouclés sur ceux de la course, et se ferme quand la voiture de tête passe sa
fin ; toute fenêtre se ferme au plus tard à l'arrivée de la voiture de tête,
après laquelle aucun arrêt ne peut plus se faire ; elle n'a rien à ramener à la course jouée (une manche se court
toujours en tours). Les pneus changés se comptent à la sortie du stand, roue
par roue. **L'arrêt obligatoire est celui de la course principale** : une
course sprint n'en a jamais, quel que soit le règlement.

Les fenêtres en minutes et les durées suivent **la part de la course jouée**, comme les
points intermédiaires : les minutes d'un règlement sont celles d'une course de
la durée de son épreuve (ou de celle qu'il conseille), et une course plus
courte en garde la proportion — la fenêtre des 24 h, de la 11e à la 22e
heure, s'ouvre à la 27e minute et demie d'une course d'une heure. La durée
de la course est estimée au lancement, depuis ses tours et le temps au tour
(`METEO§2.2`) ; quand elle ne peut pas l'être, les minutes restent celles du
règlement. Les temps de conduite (§6.2) suivent la même règle ; le temps
minimal d'un arrêt, un temps passé au stand, ne change pas. Une IA est appelée au stand pour chaque arrêt à sa part de la
fenêtre (le premier à son ouverture) et retenue le temps minimal ; le joueur
est averti. Un équipage d'un
seul pilote fait, à la place du changement de pilote, un arrêt d'une durée
minimale, comme le pilote seul du règlement réel.

### 6.2 Les équipages et les relais

**AC ne change pas de pilote hors ligne ; l'app le simule.** À chaque arrêt,
une IA prend le niveau du pilote suivant de son équipage : un relais Bronze
roule plus lentement qu'un relais Pro. Son nom à l'écran reste celui de la
voiture ; le journal sait qui conduit. Le
pilote suivant est celui qui a le moins conduit jusque-là.

**Le joueur** se voit proposer « Passer le relais » à un arrêt, par une touche
(Ctrl+H, réglable dans les commandes de CSP) : sa voiture repart sous le nom
d'un coéquipier, conduite par l'IA (pilote automatique), et il reprend le
volant, par la même touche, à un arrêt suivant. Avant la fin d'un relais,
l'app annonce l'arrêt ; une IA ou le pilote automatique est appelé au stand
un tour et demi avant la limite — sauf une limite trop courte pour rouler un
tour et rentrer (un relais de 24 h ramené à une course courte) : personne
n'est appelé, sans quoi la voiture rentrerait à chaque tour, et le
dépassement se juge à l'arrivée. La direction de course montre en permanence
le temps de relais qui reste et qui prend le volant au prochain arrêt ; un
relais qui dépasse la limite se dit au moment où il la passe, et son coût à
la fin du relais, compté avec ce qui reste dû. Un arrêt obligatoire dont le
règlement veut un changement de pilote ne compte pas sans lui, et le joueur
le sait à la sortie des stands.

**Les temps de conduite** du règlement — relais le plus long (d'un arrêt à
l'autre, le premier depuis le départ de la course : le tour de formation ne
compte pas), temps au volant d'affilée (arrêts sans changement compris), temps
total minimal et maximal par pilote — suivent la part de la course jouée. Au
retour, un dépassement reçoit la sanction du règlement réel en temps ajouté :
le temps d'un drive-through (20 s) jusqu'à cinq minutes de trop, celui d'un
stop-and-go de 10 s au-delà ; un pilote sous le minimum, le temps qui lui
manque. Un pilote seul n'a pas de temps de conduite. En course, l'app annonce
le coût d'un relais trop long et d'un temps total dépassé dès le relais qui
le dépasse ; le temps total, jugé à l'arrivée, peut coûter davantage si le
pilote roule encore.

À vérifier au premier essai : la conduite de l'IA à la place du joueur, et
l'effet du pilote automatique sur les temps au tour (il invalide le tour en
cours).

### 6.3 Le départ lancé

**Chaque règlement dit son type de départ**, arrêté ou lancé, fidèle à la
série : lancé en GT, en prototypes (Groupe C compris), en coupe « tout le
monde marque » et « arrêt obligatoire », en muscle cars, en monoplaces
américaines et en stock-car ; arrêté ailleurs. Un règlement de
l'utilisateur le choisit. Pit Box écrit lui-même le départ lancé, sans
dépendre d'une app ou d'un mod.

**Le départ lancé** : le jeu donne son départ habituel, puis le premier tour
est un tour de formation. L'app tient les IA à vitesse limitée (90 km/h),
en deux files dans l'ordre de la grille, chacune à distance de la voiture
qu'elle suit, et les relâche ensemble quand la première IA repasse la ligne :
c'est le feu vert, que le joueur en tête ne se donne pas en s'échappant.
**Le joueur est averti, pas tenu** : passé devant la voiture qu'il suit au feu
vert, ou échappé loin devant la voiture qui le suit s'il mène sa file, il
prend la sanction du faux départ du règlement ; passer une voiture arrêtée ou
dans la voie des stands est libre. Les IA, tenues, ne sont pas jugées, et ne
poursuivent pas un joueur parti de sa place. Le faux départ arrêté ne se juge
plus. Pit
Box ajoute ce tour à la course ; il ne compte ni comme tour mené, ni pour
les étapes (§4.8), ni dans les fenêtres d'arrêt (§6.1), qui partent du feu
vert : le résultat le retire, et le temps de course part du feu vert. Sans
accès à la physique, personne n'est tenu ni jugé : le tour de formation se
court comme un tour de course. Quand l'app ne peut pas tourner (pas de CSP,
ou elle n'a pas pu être posée), le départ reste arrêté et la course garde sa
longueur.

Ce que le jeu fait de ces consignes reste à essayer en jeu (`CHANTIERS.md`).

### 6.4 La voiture de sécurité

**Chaque règlement dit si la voiture de sécurité existe à son époque**, et
quelle variante il suit, fidèle à la série (tableau ci-dessous) ; un
règlement de l'utilisateur la choisit, avec sa variante. AC n'en a pas :
c'est une neutralisation virtuelle, une voiture de tête fantôme à vitesse
imposée, sans modèle 3D. Elle tient les IA avec la mécanique du départ lancé
(§6.3), en une seule file.

| Moment | Comportement |
| --- | --- |
| Sortie | une voiture arrêtée en piste — sous 10 km/h hors de la voie des stands pendant 10 s, après un choc ou une panne —, une fin d'étape (§4.8), ou l'appel du joueur, depuis la fenêtre de l'app en jeu ; jamais pendant le tour de formation ni pendant une neutralisation. « En piste » veut dire sur la piste elle-même : une voiture arrêtée hors de la piste n'y change rien. Une voiture encore à sa place de grille dans les 30 premières secondes est lente à partir, pas un incident : elle n'en devient un que 10 s plus tard |
| Vitesse | un tour derrière elle dure 35 % de plus qu'au rythme de course mesuré des voitures (réglable dans les données) : une vitesse de pointe plafonnée, un virage pris moins vite ne ralentit pas. En stock-car, la vitesse que NASCAR publie pour le circuit ; un circuit absent de la liste en reçoit une selon sa longueur\*. Trop tôt pour avoir mesuré un rythme : 90 km/h |
| Durée | tant que la piste n'est pas dégagée, puis la fin du tour du premier et un tour entier, annoncé « Safety car in this lap » ; deux tours après une fin d'étape. Une IA arrêtée sur la piste depuis une minute de neutralisation est retirée par les commissaires (retour au stand, abandon) ; la voiture du joueur, jamais |
| Neutralisation | faute de voiture réelle, **le premier roule lui-même à cette vitesse**, et les autres IA derrière lui, chacune à distance de la voiture qui roule juste devant elle. Une voiture arrêtée ou dans la voie des stands n'est pas attendue |
| File | menée par la première voiture qui roule (un premier arrêté ne la mène pas), puis les voitures dans l'ordre où elles roulent derrière elle ; un retardé devant elle sur la piste fait le tour pour rejoindre la fin de la file. Une voiture mieux placée en course, arrêtée ou aux stands à la sortie, garde son avance : si elle repart devant, elle mène la file à la même vitesse |
| Stands | ouverts, ou fermés jusqu'au premier passage du premier sur la ligne : le joueur qui y entre est averti et prend un drive-through, que ce passage ne purge pas ; les IA, que l'app appelle elle-même au stand, ne sont pas jugées |
| Retardés | ils gardent leur place ; ou tous reprennent leur tour ; ou seul le premier d'entre eux. Celui qui reprend son tour fait le tour pour rejoindre la fin de la file |
| Relance | lancée : **toutes** les IA relâchées ensemble, sans limite, quand le premier qui roule passe la ligne ; dépasser y est permis, et la relance ne juge pas de faux départ. Le joueur qui mène la file tient lui-même l'allure : plus loin que la vitesse imposée ne le permet depuis la sortie (un dixième et 50 m de marge), il prend un drive-through à la relance |
| Dépassement | le joueur qui passe la voiture qu'il suit prend la sanction de la période (un drive-through ; un stop-go de 10 s au Grand Prix jusqu'en 2001, §6.6), une seule fois par neutralisation, quel que soit le nombre de voitures passées ; passer une voiture arrêtée ou dans la voie des stands est libre. Les IA, tenues, ne sont pas jugées |

\* Valeur non sourcée. Les 35 % sont ceux du Grand Prix (30 à 40 % dans les
sources) : les autres séries les empruntent, faute de source.
Les vitesses NASCAR sont celles d'aujourd'hui, pour toutes les saisons.

**La voiture de sécurité virtuelle** (Grand Prix dès 2015, F2 depuis 2015, F3
de l'époque 2016–2018, de 2021 et d'aujourd'hui) sort à la place de
la vraie pour un incident : chacun ralentit où il est, à la même vitesse, sans
regroupement ni file. Sa fin est annoncée, le feu vert tombe 12 s après, où que
soit le premier : le règlement sportif de la FIA dit entre 10 et 15 s (2015,
art. 41.7 ; 2022, art. 56.7 ; 2026, section B). Un incident qui dure plus de
30 s\* fait sortir la vraie, et l'appel du joueur aussi. Le joueur allé plus
loin que la vitesse imposée ne le permet (même marge que le premier derrière la
vraie, comptée après cinq secondes pour freiner, et plus après son arrivée)
prend un drive-through ; les dépassements ne sont pas jugés un à un.

\* Non sourcé : le règlement ne fixe aucun délai, la direction de course juge.

**En endurance et en GT, la même neutralisation se fait à 80 km/h**, la vitesse
que le règlement fixe : l'app l'appelle alors « Full course yellow ». Tout le
reste est celui de la virtuelle ci-dessus, fin annoncée et sanction comprises,
et la vraie voiture de sécurité qui la suit reprend sa propre allure. La
vitesse se dit comme le règlement l'écrit, avec les miles entre parenthèses
pour qui joue en miles : « 80 km/h (50 mph) ».

**L'entrée des stands est ouverte ou fermée** selon la série. Fermée, elle l'est
cinq secondes après l'annonce\* et jusqu'au vert : le joueur qui y entre est
averti et prend un drive-through, comme derrière la vraie.

| Série et années | Vitesse | Entrée des stands | Suite si l'incident dure |
| --- | --- | --- | --- |
| Championnat du monde 2014 | 80 km/h (art. 82 A) | ouverte (art. 82 A) | la voiture de sécurité peut suivre (art. 82 A.4) |
| Championnat du monde 2015–2016 | 80 km/h\* | ouverte : la fermeture date de 2023 (championnat du monde, 13 février 2023) | comme en 2014\* |
| Championnat du monde 2024 | 80 km/h (art. 14.5, par la presse) | fermée depuis 2023 | comme en 2026\* |
| Championnat du monde actuel (2026) | 80 km/h (art. 14.5.1) | fermée, sauf urgence (art. 14.5.2) | la voiture de sécurité peut suivre (art. 14.5.4) |
| Série européenne (2026) | 80 km/h (art. 14.5) | fermée, sauf urgence | la voiture de sécurité peut suivre (art. 14.5.4) |
| GT actuel (2018, 2025, 2026) | 80 km/h (2018, art. 199 ; notes de course 2025 ; 2026, art. 39.4) | ouverte ; fermée pour la seule neutralisation courte, exceptionnelle, que Pit Box ne court pas | la voiture de sécurité (2018, art. 201 ; 2026, art. 40.1) |

\* Non sourcé pour l'année : pris de la plus proche. Les 30 s et les cinq
secondes sont de Pit Box.

| Écart assumé | Dans la réalité |
| --- | --- |
| Voie des stands ouverte sous la virtuelle | F2 et F3 n'y laissent entrer que pour changer de pneus ou réparer |
| Entrée fermée à 80 km/h : le joueur en urgence est puni comme un autre, d'un drive-through | un arrêt d'urgence est permis (carburant, pneu, dégât) ; l'entrée sans motif vaut un stop-go de trois minutes |
| F2 2017 à l'allure des saisons suivantes | 80 km/h sur toute la piste, cette seule année (art. 40.5) ; l'époque 2017–2020 n'a qu'une règle |
| GT 2016 : voiture de sécurité seule | une neutralisation existait, sa vitesse cette année-là n'est pas sourcée |
| F2 2015–2016 et F3 2016–2018 à l'allure du Grand Prix | elle existait, son fonctionnement ces années-là n'est pas sourcé |

Les saisons de promotion qui l'ont, et la source de chacune :

| Saisons | Source |
| --- | --- |
| F2 2015 | sortie à Monaco (Formula Scout et Autosport, 22 mai 2015) |
| F2 2016 | sortie à Hockenheim (The Checkered Flag, 30 juillet 2016) |
| F2 2017 | règlement sportif, art. 40 |
| F2 2018, 2019, 2020 et actuelle | règlement sportif de l'année (2019, art. 40 ; 2021, 2024 et 2026 lus pour l'actuelle) |
| F3 2016 | sortie à Hockenheim (Motorsport, 6 août 2016) |
| F3 2017 | sortie à Spa et en Hongrie (Autosport, 26 août et 29 juillet 2017) |
| F3 2018 | sortie à Silverstone (Autosport, 7 juillet 2018) |
| F3 2021 et actuelle | règlement sportif de l'année (2021, 2026) |

**Une IA coincée hors de la piste abandonne** : moins de 15 m en 20 s, et elle
rentre à son stand comme au drapeau noir, sans disqualification ni voiture de
sécurité.

Sans accès à la physique, un incident ou un appel ne la fait pas sortir, et
personne n'est tenu ni jugé à une fin d'étape. Une étape trop proche de
l'arrivée n'est pas neutralisée ; un incident l'est, et la course peut finir
derrière elle. Une étape qui finit derrière la voiture de sécurité finit
sous elle, comme dans la série réelle : la relance n'est pas suivie d'une
neutralisation de plus. Les tours courus derrière elle comptent comme les autres.

| Règlements livrés | Stands | Retardés |
| --- | --- | --- |
| Grand Prix 1993–2006, 2010–2011 | ouverts | gardent leur place |
| Grand Prix 2007–2008 | fermés | reprennent leur tour |
| Grand Prix 2009, 2012– | ouverts | reprennent leur tour |
| Stock-car 1975–2003 | fermés | gardent leur place |
| Stock-car 2004–2026 | fermés | le premier reprend son tour |
| Monoplaces américaines, prototypes nord-américains | fermés | gardent leur place |
| Endurance (prototypes et GT actuels, championnat du monde 2014–2016), Formules de promotion, muscle cars | ouverts | gardent leur place |

Aucune voiture de sécurité avant 1993 en Grand Prix, en Groupe C, en
sport-prototypes historiques, en Tourisme d'avant les muscle cars, en coupe
de marque ni en karting : des drapeaux jaunes à la place, partout (§6.6).

### 6.5 Les fenêtres en jeu

**En partie construit** : les fenêtres d'un week-end de Super Touring
(direction de course, qualification, championnat, panneau, arrêt obligatoire)
l'allure, l'alerte et les réglages ; l'alerte pas encore vue dans le jeu. La
maquette `docs/maquettes/pitbox-app-en-jeu.html` montre l'allure et la
qualification sur un tour.

**Le joueur n'a besoin d'aucune autre app pour suivre le règlement de sa
course.** Chaque règle que l'app arbitre en jeu a sa fenêtre, ou sa place dans
une fenêtre, qui dit ce qu'il faut savoir pour la tenir : la règle elle-même,
où en est le joueur, ce qu'il risque. Ce qu'une discipline change à un
élément habituel du jeu (les classes d'une course multiclasse, les points
d'une étape, le temps qui fait la grille) se montre dans les fenêtres de
Pit Box, pas dans celles d'AC qui l'ignorent.

**Une fenêtre par mécanisme, pas par règle** : la même fenêtre d'allure sert
au départ lancé, à la voiture de sécurité et aux fins d'étape, qui tiennent la
même allure, et dit la limite de la voie des stands ; elle se tient à droite,
pour ne pas cacher la route. Une fenêtre de qualification s'adapte au format de la séance.
L'inventaire est dans `CHANTIERS.md`.

**Une course recommencée depuis le jeu repart de zéro** : ni voiture de
sécurité, ni pénalité, ni fait noté de la course abandonnée.

**Une fenêtre liée à une phase de la course s'ouvre pendant cette phase**
(l'allure pendant le tour de formation, la qualification sur un tour pendant
sa séance) et disparaît après. **L'apparence est celle de Pit Box** : l'app
dessine elle-même ses fenêtres, sans la barre de titre ni le fond de CSP ;
la fenêtre du mode test, outil de développement, garde celle de CSP.

**La taille se règle par une échelle, pas en étirant** : une fenêtre garde
ses proportions ; une échelle commune agrandit ou réduit toutes les fenêtres de
Pit Box d'un geste, et chaque fenêtre a en plus la sienne (de 50 à 200 %),
**100 % par défaut** : le joueur règle la sienne, comme pour toute app (et
Content Manager a sa propre échelle de l'interface).
**Une disposition par défaut**, posée d'elle-même la première fois et
rechargée d'un geste depuis la fenêtre de réglages — qui garde les échelles
choisies par le joueur —, ouvre et place toutes les fenêtres dont la course a
besoin, pour un écran 16:9 ramené à celui du joueur : il n'en ouvre aucune
lui-même. À 100 %, aucune fenêtre n'y en recouvre une autre qui s'affiche en
même temps, Result compris. Il peut ensuite les déplacer et garder
sa propre disposition. Une fenêtre que le joueur ferme reste fermée jusqu'à la
phase suivante ; une case des réglages rend l'ouverture et la fermeture à la
main.

**Un message a l'un de quatre niveaux**, chacun sa couleur et sa durée
d'alerte : *information* (bleu, 3 s : un mot des commissaires, le feu vert,
une fin de course sans pénalité), *avertissement* (ambre, 4 s : une
obligation, un avertissement de limites de piste), *pénalité* (rouge, 6 s)
et *levée* (vert, 3 s : une pénalité purgée, une obligation remplie). Un
message dit sans niveau est une information.

**Une fenêtre a la hauteur de ce qu'elle montre** (l'alerte, aussi la
largeur de ses mots). **Une fenêtre que le joueur n'a pas déplacée garde sa
place de la disposition par défaut** à toute taille ; déplacée, **elle garde le
bord d'écran le plus proche** quand elle grandit — à droite vers la gauche, au
milieu depuis son centre, en bas vers le haut. Elle reste entière à l'écran à
toute échelle. Un nouveau style repose une fois la disposition par défaut.

**Les fenêtres parlent de la voiture que la caméra suit**, celle du joueur
quand elle n'en suit aucune : bandeau de course, qualification, arrêt
obligatoire, panneau, allure, limites de piste et sanctions à purger de la
direction de course, ligne mise en avant du championnat. Une autre voiture que
celle du joueur est nommée. **Les messages et l'alerte restent ceux du
joueur**, comme le moment où chaque fenêtre s'ouvre ; en qualification sur un
tour, courue seul, tout reste au joueur. Pendant un moment spectateur
(ci-dessous), elles s'effacent comme les autres.

**Le style des fenêtres suit l'époque de la saison** : couleurs, polices,
tailles, marges et cadre viennent d'un thème unique, choisi d'après la
discipline et l'année du règlement, comme les fenêtres le sont d'après ses
règles. Les ruptures suivent le référentiel des HUD d'époque : en Grand Prix,
jusqu'à 1993 (aucun écart affiché dans le cockpit), puis de 1994 à 2003 ; les
autres saisons et disciplines prennent le thème par défaut. Un règlement sans
année prend le thème par défaut. **Le thème par défaut laisse voir la route**
(fond noir à demi opaque) ; celui d'une époque garde son fond. Les réglages en jeu disent le thème en
place et offrent l'**immersion** : *Pilote* (ce que voyait le pilote, par
défaut) ou *TV d'époque* (les moments de télévision de l'époque en plus :
celles du Grand Prix jusqu'en 2003, et la TV moderne de toute discipline
à partir de 2004 ou d'un règlement sans année ; aucune pour les autres).

**Les moments TV d'époque** (immersion *TV d'époque*, en course) se posent
sur toute l'image, et **seulement quand le joueur regarde** — un replay, une
caméra de piste, une autre voiture suivie —, jamais quand il conduit depuis
sa voiture. **La caméra de piste compte comme un moment spectateur même si le
joueur conduit** : un parti pris, sans exception. Ce sont des pièces à nous, dans les codes de la télévision de
l'époque : jamais un logo, une marque ni la copie d'une incrustation réelle.

- *Grand Prix 1994–2003* : au passage de la ligne de la voiture suivie, un
  **duel** quand la voiture de devant ou de derrière est à moins de 2 s (deux
  carrés jaunes à la place de chacun, les noms, l'écart au centre), six
  secondes ; à chaque nouveau tour du leader, l'**ordre de course** des six
  premiers (le tour, le dernier tour du leader, l'écart de chacun au leader),
  huit secondes — jamais en même temps que le duel : il attend sa fin.
- *Grand Prix jusqu'à 1993* : aucun écart en direct. À chaque nouveau tour du
  leader, le tour et l'ordre des six premiers, les noms seuls ; le **meilleur
  tour** quand il tombe ; le **pilote filmé** (sa place, son nom, son numéro)
  quand la caméra vient à lui.
- *TV moderne* : une **tour de classement** permanente — les onze premiers, la
  ligne du joueur prenant la dernière place s'il est plus loin, puis le nombre
  des autres —, chacun avec sa place, la couleur de son écurie, trois lettres
  de son nom, son écart à la voiture de devant (ou « IN PIT », « OUT », ses
  tours de retard) et l'initiale de son pneu ; l'en-tête, le tour du leader,
  passe au **jaune sous voiture de sécurité**, réelle ou virtuelle. Le **duel**
  de la voiture suivie quand une autre est à moins de 1 s, tant que l'écart
  ne dépasse pas 1,2 s, avec ce qu'il perd par tour ; jamais au premier tour ni
  sous neutralisation. Le **meilleur tour** quand il tombe. Les mots de la
  direction de course en bandeau, en haut. La couleur est celle de l'écurie
  du championnat ; sans elle, une des nôtres par écurie du jeu.
- *Résultat final*, dans le style de la période (la TV moderne : la feuille de sa
  tour, sans numéro ni nationalité), une fois le joueur passé sous le drapeau : les six
  premiers, et s'il est plus loin la ligne du joueur et celle de la voiture
  juste devant lui, le nombre de tours et le temps de course du
  vainqueur comptés du feu vert, sans le tour de formation, et l'écart des autres (ou leurs tours de retard) ; puis ce que
  Pit Box ajoute à la course du joueur et les points que paie sa place au
  barème de la saison. L'ordre est celui que Pit Box classera, pénalités
  comprises (§6.6).

- **La pénalité d'après l'arrivée** : un joueur à qui Pit Box ajoute du
  temps, ou qu'il disqualifie, voit d'abord quelques secondes son carton
  seul (« +1 MIN », « +20 S », « DISQUALIFIED », « NOT SCORED » dans les
  séries américaines, « -2 LAPS » pour des tours perdus, §6.6), puis le
  résultat corrigé,
  en TV comme dans la fenêtre Result. Le classement corrigé part de l'ordre
  du jeu : une voiture pénalisée passe derrière celles de son tour arrivées
  moins de ce temps après elle, une voiture à qui des tours sont retirés
  derrière celles qui en ont plus (le résultat attend alors que les autres
  aient fini), une voiture disqualifiée (« DQ ») ou plus
  comptée (« NS ») en dernier, hors des places payées.

**Pendant un moment spectateur** (une saison qui a une TV, immersion *TV
d'époque*, dans toute séance) :

- **Les fenêtres de Pit Box s'effacent** — direction de course, championnat,
  qualification, arrêt obligatoire, panneau, allure, bandeau de course ; l'alerte et le résultat
  laissent la place au bandeau et à la feuille de l'époque —, avant comme
  après le drapeau, et reviennent quand la caméra revient dans la
  voiture, à la place qu'elles avaient, dans un fondu de 0,3 s ; une fenêtre
  que le joueur avait fermée ne revient pas. Un réglage, *Hide my windows
  during TV* (activé par défaut), les laisse en place. Seules les fenêtres de
  Pit Box sont concernées : jamais les apps du jeu ni celles des autres mods.
- **Ce qui ne peut pas attendre** — une pénalité, un drapeau (feu vert, tour de
  formation, voiture de sécurité, neutralisation), un appel au stand — passe
  dans un **bandeau de régie** du style de l'époque plutôt que dans l'alerte :
  « YOU · 10 S STOP-GO » pour ce qui touche le joueur, le drapeau seul pour ce
  qui touche tout le monde ; le dernier tour pour commencer l'arrêt
  obligatoire y reste affiché (« YOU · BOX THIS LAP ») tant qu'il dure. Les
  autres alertes attendent la fin du moment, dans leur ordre ; une alerte qui
  peut attendre, à l'écran quand le moment commence, reprend sa place en tête
  de file.

Une saison sans TV, ou l'immersion *Pilote*, ne connaît pas de moment
spectateur : rien de tout cela ne s'y applique.

Ce que montre chaque fenêtre :

- **Direction de course** (**fermée par défaut**, ouverte à la demande depuis la
  barre d'apps ou par une touche, Ctrl+Maj+R, que le joueur change dans les
  contrôles du jeu ; elle reste alors ouverte) : les derniers mots des commissaires, le
  plus récent en avant six secondes et en entier, sur deux lignes s'il le
  faut, les précédents sur une ; les limites de piste
  comptées contre les avertissements ; ce qui reste dû, tout ce qui l'est et
  jusqu'à ce qu'il ne le soit plus — drive-through, stop-and-go, temps d'un
  faux départ, secondes ajoutées à l'arrivée, arrêts obligatoires à faire ou
  manqués, seconde gomme —, sur plusieurs lignes s'il le faut. **Tout changement de ce qui est
  dû se dit au moment où il arrive** : une pénalité servie, un arrêt
  obligatoire manqué avec sa sanction ; et **la fin de la séance du joueur**
  — en course, sa place sur la route et ce que Pit Box ajoutera, une
  pénalité non purgée y devenant le temps qu'elle coûte (le pied de la
  direction de course la montre alors ainsi), ou sa disqualification ; en
  qualification, une fois le temps écoulé et son dernier tour fini, sa place
  et son temps ; sur un tour, son seul tour fini, et sans temps en fond de
  grille. **Aucun message ne passe par la bannière de CSP** : fermée,
  l'alerte dit aussi ceux qui n'ont pas de niveau, en information ; ouverte,
  elle les montre seule.
- **Alerte** (centrée sous la direction de course, le temps de son niveau) :
  toute pénalité, tout avertissement, toute levée et le feu vert, en grand —
  le niveau et le sujet au-dessus, le reste en grand —, la direction de
  course ouverte ou non. **Aucune alerte n'en
  remplace une autre avant d'avoir été montrée** : elles attendent leur tour,
  une pénalité d'abord, puis une obligation (un geste attendu du joueur,
  comme le passage de relais), puis une information (le feu vert), la plus
  ancienne d'abord à rang égal ; une alerte plus urgente qui attend écourte
  celle qui est montrée à deux secondes.
- **Allure** (tour de formation, voiture de sécurité, voie des stands en
  course ; au-dessus de l'horizon) : la vitesse en barre et celle à tenir en
  trait blanc — celle de la neutralisation (§6.4), ou la limite de la voie des stands, l'en-tête
  entier passant au rouge au-delà —, l'écart à la voiture suivie ou, en tête
  de file, à celle de derrière avec ce qui est permis, la ligne qui approche,
  et ce qu'il faut faire. **Un excès dans la voie des stands est dit au moment où il se
  produit**, avec la sanction qu'il coûte — dans le barème de 2025, celle du
  palier atteint, redite si l'excès en passe un autre —, appelée à la sortie. Elle se ferme
  quand le joueur passe sous le drapeau.
- **Qualification** (en qualification) : le temps restant de la séance, où
  en est le tour (lancement, lancé, valide ou non), ce qui compte — le
  meilleur tour, ou le seul tour lancé de la qualification sur un tour
  (§13.2) —, ce que paie la pole, le temps du joueur, sa place et son écart à
  la pole ; un tour perdu (une coupe comptée par le jeu) se dit dès la sortie
  de piste, pas à la ligne, et sur un tour la fenêtre le montre perdu aussitôt
  (un tour roulé après celui-là ne perd plus rien) ; sur un tour, ce temps est celui de son seul tour, aucun s'il est
  invalide, sans place ni écart — les temps des IA viennent après —, et une
  ligne dit où il en est (tour de lancement, tour lancé, fini). Quand la
  grille est le meilleur des qualifications (§9.2), le temps, la place et
  la pole sont ceux de toutes les séances de qualification du lancement, et un
  temps d'une séance précédente le dit (« Q1 »).
- **Bandeau de course** (en course, du départ au drapeau du joueur, au pied de
  l'écran ; ni pendant un tour de formation ni pendant un moment
  spectateur) : la place, le tour et ceux qui restent (ou le temps), l'écart à
  la voiture de devant et à celle de derrière, le dernier tour et le meilleur.
  **Un écart est le temps entre deux passages au même point**, et sa tendance
  ce qu'il a changé au dernier tour face à la même voiture : flèche vers le bas
  quand il fond, verte quand c'est bon pour le joueur, ambre sinon ; rien sous
  0,05 s ; à un tour ou plus, le nombre de tours. **Sous voiture de sécurité**, réelle ou virtuelle : la place, le tour
  ou « IN THIS LAP » au dernier, et ce qu'il faut tenir (15 m derrière qui, ou
  la vitesse). **Une pénalité à purger** se dit au bout du bandeau, à la place du
  dernier tour (sous voiture de sécurité, en plus du reste), avec les tours qui
  restent, celui en cours compris :
  « DRIVE-THROUGH · 2 LAPS », « PASS-THROUGH » en stock-car, « STOP-AND-GO
  10 S » aux saisons qui l'ont. Orange, puis rouge au dernier tour avant le
  drapeau noir (§6.6) ; jamais plus de tours que n'en a la course, et jamais
  rouge quand l'arrivée tombe avant le drapeau. De plusieurs, la première à
  purger. Sans pénalité, « BOX » au même endroit, dès que le joueur a demandé
  un arrêt et jusqu'à son entrée dans la voie. **Il suit l'époque** : rien en
  permanence avant que le pilote
  ait des écarts en direct, par la radio ou au volant — Grand Prix 1994,
  stock-car et monoplaces américaines 1975, Tourisme 2000, GT et prototypes
  2003, les autres 1994, jamais en karting. Pourquoi ces années (sources :
  `docs/essais-championnats/ux/referentiel-hud-par-epoque.md`) : en Grand
  Prix, la radio est courante et les écarts passent à la télévision en 1994 ;
  sur ovale, la radio est courante au milieu des années 70 ; en Tourisme, elle
  n'est que possible pendant le Super Touring, jusqu'en 2000 ; en GT et
  prototypes, elle est constante et l'écran numérique arrive avec la période
  2003–2016 ; le karting n'a ni l'une ni l'autre. **L'année exacte est notre
  choix** : les sources donnent des périodes, pas une date, et les disciplines
  sans source suivent le Grand Prix. Un réglage, *Race strip: Always /
  Period / Never* (*Period* par défaut), l'impose ou le retire.
- **Championnat** (en qualification si elle paie des points ; en course,
  seulement quand le joueur a le temps de le lire : sur la grille, dans la
  voie des stands, sous tour de formation ou voiture de sécurité, réelle ou
  virtuelle, après son arrivée ; un **rappel** de dix secondes tous les N
  tours, 5 par défaut, réglable, 0 pour jamais ; et à la demande, Ctrl+Maj+C
  ou la barre d'apps ; jamais en essais libres) : le classement des pilotes si la
  séance s'arrêtait là — les points d'avant le lancement, plus ce que paie la
  place de chacun, tour mené compris —, chaque pilote sous le nom que le jeu
  lui donne, les places gagnées ou perdues une fois des points marqués,
  **le joueur et ses deux voisins seulement**, avec les points qui les séparent,
  et sa place dans la table de sa catégorie quand le championnat en a
  plusieurs (les indépendants). Une projection : ni meilleur tour ni abandon ;
  une voiture que Pit Box disqualifiera (arrêt manqué, deux gommes non
  faites) ne marque rien et ne prend la place de personne.
- **Résultat** (en course, une fois le joueur passé sous le drapeau, toute
  saison) : le résultat final depuis la voiture — les six premiers, le
  joueur et la voiture juste devant lui, le temps du vainqueur et les écarts, ce que Pit Box ajoutera et les
  points de sa place. Pendant un moment spectateur, la feuille de l'époque le
  remplace : **jamais les deux à la fois**. Sa place par défaut, au pied du
  bord droit, ne chevauche aucune autre fenêtre de la disposition par défaut.
  Les écarts sont ceux des passages de la ligne d'arrivée, jamais des sommes
  de tours.
- **Panneau** (en course, jusqu'au drapeau du joueur, et **jamais avec le
  bandeau de course**, qui dit la même chose) : au passage de la ligne, la
  fenêtre s'ouvre dix secondes et se referme ; le tour,
  la place, l'écart à la voiture de devant et à celle de derrière pris au
  passage — celui de devant dit « closing » quand il a fondu depuis le
  passage précédent —, les tours restants,
  et « BOX » quand une pénalité attend, que le joueur a demandé un arrêt ou que
  la fenêtre d'arrêt est ouverte sans l'arrêt fait ; une pénalité dit sa raison
  et les tours qui restent, comme le bandeau. Fermée par le
  joueur, elle ne revient plus de la course.
- **Arrêt obligatoire** (en course, quand il y en a un) : la fenêtre, en part
  de la course ou en temps, les pneus à changer, où en est le joueur, et
  l'arrêt « pas encore » (dans combien de tours il ouvre, ou à quelle heure
  de course), « box » tant qu'il reste à faire dans la fenêtre ouverte, avec
  les tours qui restent pour le commencer — jamais plus que ceux de la
  course —, « dernier tour » quand il n'en reste qu'un, « fait », ou
  « manqué » une fois la fenêtre fermée sans lui — l'arrivée de la voiture de
  tête la ferme (§6.1).

**La disposition par défaut suit le règlement : elle donne au joueur ce que
son époque donnait au pilote.** Avant la radio, l'équipe tend un panneau au
passage devant les stands, une fois par tour : la place, l'écart, les tours
restants, l'appel au stand. Avec la radio, l'équipe parle : les mêmes
nouvelles, au moment où elles arrivent. L'écart au dixième en direct ne vient
que là où la série l'avait. Chaque règlement dit ce que son époque donnait,
sourcé comme le reste ; le joueur reste libre d'ouvrir toute autre fenêtre de
Pit Box. **Tant qu'aucun règlement ne le dit, c'est le panneau**, que toutes
les époques ont eu, et nulle part d'écart en direct.

### 6.6 Les sanctions d'époque

**Une saison sanctionne comme son époque**, par grandes périodes, avec des
exceptions par manche : avant 1991, un Grand Prix ne connaissait guère que
l'amende, la disqualification et la minute ajoutée au faux départ. Les
valeurs viennent d'une recherche sourcée (19 décembre 2026, sources dans les
données) ; une case encore « à confirmer » garde la valeur d'aujourd'hui, et
un règlement de l'utilisateur fixe toujours la sienne (§6). Une discipline
sans période sanctionne comme aujourd'hui. Le détail par saison marque d'un
astérisque chaque valeur non sourcée.

| Grand Prix | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course |
| --- | --- | --- | --- | --- |
| 1950–1990 | une minute ajoutée | aucune limite | aucune limite | place gagnée à rendre |
| 1991–1993 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre |
| 1994–2001 | stop-go de 10 s | stop-go de 10 s | amende | place gagnée à rendre |
| 2002–2007 | drive-through ou stop-go de 10 s | drive-through | amende | place gagnée à rendre |
| 2008 | drive-through ou stop-go de 10 s | drive-through | amende de 250 $ US par km/h, sans plafond | place gagnée à rendre |
| 2009–2013 | drive-through ou stop-go de 10 s | drive-through | amende de 200 € par km/h, sans plafond | place gagnée à rendre |
| 2014–2015 | drive-through ou stop-go de 10 s | selon l'excès | amende de 100 € par km/h, 1 000 € au plus | place gagnée à rendre |
| 2016–2019 | drive-through ou stop-go de 10 s | selon l'excès | idem | trois avertissements, puis 5 s (non sourcé) ; place gagnée à rendre, sinon 5 s |
| 2020–2023 | 5 s, 10 s ou drive-through | selon l'excès | idem | idem |
| 2024– | 5 s, 10 s ou drive-through | selon l'excès | idem | trois avertissements, puis 5 s (non sourcé) ; place gagnée à rendre, sinon 10 s |

- **En 1994, la limite arrive à Monaco**, quatrième manche : aucune avant.
  Les manches se comptent dans l'ordre du calendrier du championnat.
- **Le faux départ selon l'avance** : de 2002 à 2019, un drive-through, ou
  un stop-go de 10 s dès 5 m d'avance ; dès 2020, 5 s sous 2 m, 10 s
  jusqu'à 5 m, un drive-through au-delà. Les sanctions sont sourcées (de
  2020 : RaceFans, 11 novembre 2019 ; Autosport 2025, Piastri à Bakou), le
  seuil de 5 m est celui de Pit Box, réglable dans les données et marqué
  non sourcé.
- **Selon l'excès** (barème 2025) : moins de 6 km/h au-dessus, 5 s ajoutées ;
  jusqu'à 15, un drive-through ; au-delà, un stop-go de 10 s.
- **Une amende** n'a aucun effet sur le classement. Son montant n'est dit que
  là où il est sourcé, jamais inventé, et dans la monnaie du règlement : des
  dollars en 2008, des euros ensuite. La majoration en cas de récidive, que
  le règlement de 2008 laisse possible, n'est pas appliquée.
- **En qualification, le jeu juge seul les sorties de piste**, à toute
  époque : un tour est perdu là où il compte une coupe (§6.5), et Pit Box
  n'en annule ni n'en retire aucun autre.
- **Une place gagnée hors de la piste** est une infraction distincte du
  compte des sorties, partout où les limites de piste sont jugées : une
  voiture dépassée pendant la sortie (quatre roues dehors) doit être laissée
  repasser avant d'avoir bouclé un tour depuis le retour. Sinon :
  - sans limites de piste comptées (Grand Prix avant 2016), la sanction du
    faux départ de la période (une minute ajoutée, un stop-go de 10 s ou un
    drive-through) ;
  - là où elles sont comptées, du temps ajouté : 5 s de 2016 à 2023, 10 s
    dès 2024 (The Race, 2024 ; Hamilton, Mexico 2025), 10 s non sourcé dans
    les autres disciplines et sous « Penalties: modern ». La sortie compte
    aussi dans les avertissements : rendue, la place ne coûte rien de plus ;
    gardée, son temps s'ajoute à ce que coûte la sortie.

  Une voiture dépassée qui entrait dans la voie des stands, ou arrêtée,
  n'est pas une place gagnée ; une voiture dépassée qui y entre ensuite
  libère la place due.
- **Le délai pour purger une pénalité avant le drapeau noir est celui de la
  saison**, le tour de l'appel compris :

  | Séries | Délai | Source |
  | --- | --- | --- |
  | Grand Prix 1950–1990 | aucun : drapeau noir immédiat* | aucune ; aucune pénalité ne se purgeait en course |
  | Grand Prix 1991–1997 | 3 tours* | aucune : celui de 1998 |
  | Grand Prix 1998– | 3 tours | règlements sportifs de la FIA de 2008 (« trois tours complets » au plus) à 2026 (depuis 2010, deux passages sur la ligne au plus) ; avant 2008, la presse de 1998 |
  | Monoplaces américaines | 2 tours | règlements IndyCar 2015, 2016 et 2026, règle 7.2.3 : rentrer au tour suivant |
  | Stock-car 1975–2003 | 3 tours | Wikipédia, une course de 1991 ; le règlement n'est pas public |
  | Stock-car 2004–, ovale court, Tourisme, GT, et toute série sans source | 3 tours* | celui du Grand Prix ; NASCAR laisse le moment à ses officiels |

  « Trois tours complets » se lit comme trois tours, celui de l'appel compris :
  la même chose que la règle de 2010.

  **Les tours derrière la voiture de sécurité ne comptent pas dans ce délai**
  là où un règlement lu le dit : une voiture qui passe la ligne sous elle
  garde autant de tours pour purger.

  | Séries | Tours hors délai | Source |
  | --- | --- | --- |
  | Grand Prix avant 2008 | aucun | aucun règlement lu |
  | Grand Prix 2008–2015 | derrière la voiture de sécurité | règlements sportifs de la FIA de 2008 à 2015 |
  | Grand Prix 2016– | derrière elle ou sous la voiture de sécurité virtuelle | ceux de 2016, 2017, 2020, 2021, 2022, 2025 et 2026 |
  | Monoplaces américaines | derrière la voiture de sécurité | règlements IndyCar 2016 et 2026, règle 7.2.3 : une pénalité ne se purge que sous drapeau vert |
  | Stock-car, Tourisme et GT à règlement propre | aucun | aucune |

  Sous « Penalties: modern », la règle d'aujourd'hui vaut partout, sauf dans
  les séries américaines, qui gardent la leur.

  **Dans ces mêmes séries, une pénalité ne se purge pas sous la voiture de
  sécurité**, réelle, ou virtuelle là où le tableau la compte : les mêmes
  règlements l'interdisent. Un passage par les stands n'y purge rien ; le
  joueur est prévenu quand elle sort et à chaque entrée dans la voie (« No
  drive-through under the safety car »), puis les tours qu'il lui reste sont
  redits au vert, où les IA sont rappelées. Une voiture déjà dans la voie des
  stands quand la voiture de sécurité sort y purge sa pénalité. Ailleurs, sans
  règlement lu, elle se purge comme sous drapeau vert.

  Les séries de la FIA sans
  sanctions à elles suivent le Grand Prix de leur année, donc immédiat avant
  1991. Aucun règlement livré n'appelle de pénalité à purger là où le drapeau
  est immédiat : seul un règlement de l'utilisateur peut y mener. Sous
  « Penalties: modern », l'immédiat redevient trois tours ; un autre délai
  reste celui de la série.
- **Une pénalité tombée trop tard pour être purgée** — l'arrivée avant la fin
  de son délai, le drapeau noir n'ayant pas eu le temps de tomber, ou
  après — devient du temps : 20 s pour un drive-through, 30 s pour un
  stop-go de 10 s, comme celle de l'arrêt obligatoire (§6.1). Ce temps est
  dans les données de chaque saison : sourcé pour le Grand Prix
  depuis 2010, et **25 s pour l'une comme pour l'autre en 2008 et
  2009** (règlements sportifs de la FIA) ; ailleurs, 20 et 30 s avec un astérisque.
  Un stop-go d'une autre durée coûte la différence en plus ou en moins. Sous
  « Penalties: modern », 20 et 30 s partout. Les règlements ne l'appliquent
  qu'aux derniers tours (cinq jusqu'en 2012, trois ensuite) ; l'app, à toute
  pénalité dont le délai court encore à l'arrivée.
- **Un drapeau noir ignoré ne disqualifie pas dans les séries américaines** :
  il arrête le comptage de la voiture, qui continue de rouler et n'est pas
  retenue à son stand. **Purger la pénalité, même après le délai, fait
  reprendre le comptage** ; les tours bouclés entre-temps sont perdus : la
  voiture passe derrière celles qui en ont plus, et n'en a mené aucun (tours
  menés, étapes). Jamais purgée, elle n'est pas classée et ne marque rien.
  Si une autre pénalité reste due hors délai, le comptage attend celle-là
  aussi. Monoplaces américaines : règlement IndyCar, règle 7.2.4 (2015, 2016,
  2026), drapeau noir à croix blanche. Stock-car : carte des pénalités de la
  voie des stands de NASCAR (2025, faute 27) et Kenseth, Atlanta 2016 ;
  sourcé de 2014 à 2025, astérisque sur les autres saisons. Il en va de même
  sous « Penalties: modern ». Un arrêt obligatoire manqué ou une gomme non courue y
  disqualifient toujours.
- **Le Tourisme sanctionne comme ses vraies courses** (Super Touring et série
  allemande), relevées course par course : une règle connue d'une saison
  vaut pour elle et les suivantes de la série, jusqu'à ce qu'une source dise
  autre chose ; ce qui n'est pas connu garde la valeur d'aujourd'hui, la
  période marquée « non sourcée ».

  | Tourisme | Faux départ | Vitesse dans la voie | Limites de piste | Voiture de sécurité |
  | --- | --- | --- | --- | --- |
  | Super Touring 1994–1997 | stop-go de 10 s | stop-go de 10 s (celui de 1998, non sourcé) | trois avertissements, puis 5 s (aujourd'hui) | non trouvée : drapeaux jaunes |
  | Super Touring 1998–1999 | stop-go de 10 s | stop-go de 10 s | trois avertissements (non sourcé), puis 30 s | oui |
  | Série allemande 1984–1990 | une minute ajoutée | drive-through (aujourd'hui) | trois avertissements, puis 5 s (aujourd'hui) | aucune : drapeaux jaunes |
  | Série allemande 1991–1993 | une minute ajoutée (1992–1993 non sourcés) | idem | idem | oui |
  | Série allemande 1994–1996 | stop-go de 10 s | idem | idem, et dès 1995 une chicane coupée vaut un stop-go | oui |

  **Dans la série
  allemande à partir de 1991**, un départ anticipé à la relance derrière la
  voiture de sécurité, ou un dépassement dans son dernier tour, disqualifie :
  le drapeau noir ; un dépassement plus tôt sous elle reste un drive-through.
  **Une chicane coupée** (dès 1995) est celle que compte le jeu, en course :
  un stop-go de 10 s, et la sortie dont elle fait partie ne compte pas en plus
  dans les limites de piste. Les sorties répétées « au même virage » de 1998
  se comptent comme les autres, tous virages confondus.

Le détail saison par saison, généré depuis les données :
`docs/rules/sanctions-par-saison.md`.

**Une série de la FIA sans sanctions sourcées** (GT européen, prototypes
d'endurance, sport-prototypes historiques, formules de promotion) prend la
période du Grand Prix de son année, chaque valeur marquée d'un astérisque
(voiture de sécurité ou drapeaux jaunes exceptés : ils viennent du règlement
de la série). Une série qui a sa propre période la garde. Une série qui
couvre plusieurs années prend celle de la première.

**En jeu**, l'app applique la période de la saison :

- **Une pénalité à purger** se dit avec le délai de la saison : « Stop-go 10 s: box
  within 3 laps », « Drive-through: box within 3 laps » ; la fenêtre Pit
  lane dit, pour un excès dans la voie, la même sanction que l'alerte (celle
  de la période en course, l'amende hors course).
- **Un stop-go** se purge par un arrêt au stand d'au moins sa durée, dans
  toute course, arrêt obligatoire ou non (§6.1).
- **Le drapeau noir** : une pénalité à purger (drive-through ou stop-go)
  qui ne l'est pas dans le délai de la saison (ci-dessus) disqualifie la
  voiture sur le champ, ou arrête son comptage dans les séries américaines
  (« Black flag: no longer scored, pit road speed not served », « BLACK FLAG:
  NOT SCORED » dans la direction de course, puis « Scoring resumes: 2 laps
  lost » et « 2 LAPS LOST » ; « Not scored » ou « Laps lost −2 » dans les
  résultats du championnat). Là où il est immédiat, la faute qui appellerait une
  pénalité à purger montre le drapeau noir tout de suite, sans décompte
  (« Black flag: disqualified, jump start »). Une voiture disqualifiée est renvoyée à son stand et y reste ; le joueur est prévenu,
  et la direction de course l'affiche. Elle n'est plus jugée :
  ni pénalité ni message après, ni fenêtre Pace (voie des stands, voiture de
  sécurité). Si elle roule quand même (le jeu ne la retient pas toujours),
  ce n'est pas elle qui finit la course pour l'app : le résultat attend le
  premier classé sur la ligne, ses tours font la distance, et elle y figure
  en dernier, disqualifiée. Une voiture dont le comptage est arrêté reste
  jugée, elle, et passe de même en dernier tant qu'elle n'a pas purgé. Toutes les disciplines l'appliquent,
  sous la période comme aujourd'hui ; seule une pénalité tombée trop tard
  devient du temps à l'arrivée (ci-dessus).
- **Une IA qui abandonne** (coincée ou enlevée de la piste, §6.4) rentre au
  stand et n'est plus jugée, elle non plus, mais n'est pas disqualifiée.
- **L'amende** se dit en information, à la sortie de la voie des stands, en essais et en qualification. Là où la limite vaut hors
  course, la fenêtre Pit lane montre la limite dans ces séances aussi ;
  sans limite à l'époque, ni fenêtre, ni message, ni sanction.
- **Les drapeaux jaunes faute de voiture de sécurité** : là où la saison
  n'en a pas, toutes disciplines confondues et sous la période comme
  aujourd'hui (ils ont existé à toutes les époques), une voiture arrêtée en piste ou l'appel du joueur (« Show
  yellow flags », dans la fenêtre de l'app) sortent les drapeaux jaunes
  au lieu de la voiture de sécurité, jusqu'à ce que le premier ait couru un
  tour complet depuis leur sortie (pas jusqu'à son prochain passage sur la
  ligne). L'app le dit à tous (« no overtaking ») mais ne retient ni
  ne juge personne : un dépassement sous drapeau jaune n'est pas détecté de
  façon fiable. Pas de drapeau rouge, ni en option : avant l'époque de la
  voiture de sécurité, la neutralisation reste les drapeaux jaunes.
- **Le vocabulaire et les unités des séries américaines.** Le stock-car et
  les monoplaces américaines disent *Caution* et *Pace car* à la place de
  *Safety car*. **Les unités sont celles du joueur**, pas de la série : le
  réglage de vitesse d'Assetto Corsa (Options > General, MPH ou KM/H), lu par
  l'app CSP dans `ac.getUI().useImperialUnits` ; km/h si rien n'est lisible.
  Les fenêtres (Pit lane, Pace) y affichent limite, vitesse et distances
  (mètres ou pieds) ; les messages de la direction de course la disent dans
  cette unité, suivie de celle de la série entre parenthèses quand elle
  diffère (« Pit road: 80 km/h at most (50 mph) » ; km/h pour les séries
  hors États-Unis, mph pour les séries américaines). La limite est celle de la
  voie des stands du circuit (celle du jeu, 80 km/h sans elle). **Le stock-car
  seul** dit *Pass-through*, *Pit road closed / open*, *Speeding on pit road*,
  *Free pass* et *Stage 1 over* ; **les monoplaces américaines** gardent
  *Drive-through*, *Pit lane* et *Speeding in the pit lane*. Une fenêtre ne donne jamais plus qu'une ligne à Race control :
  un message plus long est un défaut, et le banc le vérifie.
- **La voie des stands sous neutralisation, à l'américaine** : fermée d'abord
  (au moins un tour, le temps de ranger le peloton), puis ouverte aux
  voitures du tour du premier, puis aux voitures à un tour ou plus. Elle
  s'ouvre dès que le peloton est regroupé derrière la voiture de sécurité, au
  plus tard au deuxième tour. Une fin d'étape l'ouvre tout de suite : on peut
  s'y arrêter. Sous le drapeau vert, elle ferme deux tours avant la fin d'une
  étape (stock-car 2017–2026). Y entrer fermée, comme y rouler trop vite, est
  une faute de la voie des stands : pass-through sous le drapeau vert ; sous
  le jaune, le départ en queue de peloton. L'app ne peut pas déplacer la
  voiture : elle dit au joueur combien de voitures laisser passer (« Go to the
  tail of the field: let 5 cars by », celles qui le suivent dans son tour, en
  piste, ni arrêtées ni dans la voie des stands), puis, au drapeau vert, s'il
  en reste une derrière lui, lui donne le pass-through. Un joueur déjà en
  queue, ou en retard d'un tour, n'a rien à rendre. **Les IA ne sont jamais
  sanctionnées** pour cette faute : l'app les appelle elle-même au stand.
- **Une étape qui finit tôt** (stock-car 2026) : une neutralisation à dix
  tours ou moins de la fin d'une étape la termine, et l'app l'annonce comme
  telle. Les points d'étape (§4.8) se prennent à ce tour-là, celui du premier
  quand la caution sort, que le journal de l'app donne ; sans journal, au tour
  prévu.
- **Le tableau de bord ne compte pas le tour de formation** d'un départ
  lancé : « LAP 2 / 12 » pour 12 tours de course. La pénalité à purger dit sa
  raison (« Pass-through: pit road speeding, within 3 laps »).
- **« Penalties: period / modern »**, dans les réglages de l'app,
  `period` par défaut, ne paraît que là où la période sanctionne autrement
  qu'aujourd'hui. Le choix vaut dès la séance suivante. L'app le note dans
  son journal, et Pit Box juge le retour selon le même choix.

## 7. Les écrans

### 7.1 Règlements

Une fiche pleine, empilée par-dessus le championnat (`CHAMP§14.2`), retour par
l'historique ; ouverte par la puce du règlement dans l'en-tête du championnat.
Elle remplace la boîte de choix des règlements.

À gauche, les disciplines, leurs ères dépliables et leurs saisons, plus les
règlements de l'utilisateur ; **la saison de l'année de la première manche est
présélectionnée**, dans la discipline du règlement en usage (Grand Prix à
défaut). À droite, la fiche : ce qu'est la discipline quand le nom peut tromper
(§16), le texte de l'ère, la ligne de la saison — et « Calendrier réel
<année> » en tête quand la saison livre son calendrier (`CHAMP§7`) —, le
barème et ses bonus, les
étapes, les résultats retenus, la phase finale, les réglages conseillés, le
type de départ, les règles arbitrées et celles qui ne le sont pas, les
prérequis, les sources.

Le règlement du championnat reste repérable dans la liste, quelle que soit la
sélection. Gestes : « Utiliser pour ce championnat » (qui propose d'appliquer
les réglages conseillés, §3), « Copier pour modifier » ; « Nouveau règlement »,
en tête des règlements de l'utilisateur, demande d'où partir : un règlement
vide ou une saison livrée — « Copier » en est le raccourci. Un règlement de
l'utilisateur se modifie sur place, toutes ses parties (points et leur portée,
bonus, étapes, épreuves, phase finale, classes avec la catégorie en fond de
grille et les résultats retenus de chaque classement, réglages conseillés,
type de départ, règles arbitrées et leurs paramètres), et se supprime, sauf celui
en cours. Les règlements livrés restent en lecture seule. Depuis un incident, la fiche s'ouvre
directement sur le règlement du championnat, sans le choix.

### 7.2 L'écart de la saison

Dans l'onglet Réglages, carte *Points et pénalités* et réglages couverts : la
ligne d'origine sous chaque champ et le compte des réglages changés (§3), la
transposition des résultats retenus (§4.1).

### 7.3 Les incidents

Sur l'écran de résultat d'une manche, sous le classement, un bloc
*Incidents* : les contacts entre deux voitures que l'app a notés, avec leur
moment (session, tour, temps) et les deux pilotes, puis les pénalités du
lancement, une automatique nommée par sa règle. Un contact noté par les deux
voitures n'en fait qu'un. Les contacts avec le décor n'y sont pas.

**Une ligne par paire de voitures et par séance**, au tour de leur premier
contact (le moment exact au survol), avec leur nombre quand elles se sont
touchées plusieurs fois. Ceux du
joueur d'abord ; ceux entre les autres pilotes sont repliés derrière leur
nombre.

Gestes : le menu « ··· » d'une ligne donne une pénalité à l'un des deux
pilotes, par la boîte de pénalité existante sur la session du contact ; retirer une pénalité, automatique ou non.
Partout ailleurs (manche, classement), une pénalité automatique porte le nom de
sa règle comme motif.

### 7.4 Ce qui manque

Les prérequis manquants rejoignent le bloc *Contenu manquant* du championnat,
dans un groupe *Apps et mods* à côté des circuits, avec les mêmes gestes. Une
version de CSP trop ancienne pour l'app Pit Box y est signalée de même. **Rien
de cela ne bloque** : la manche se lance, et la règle qui en dépend n'est pas
arbitrée.

### 7.5 Les règles d'une séance

**Le joueur n'a pas à connaître le règlement pour savoir ce qui compte dans la
séance qu'il lance.** Sur la page de la manche, sous chaque séance, la liste
de ses règles, en phrases courtes ; une course montre la première et déplie les
autres (`CHAMP§14.3`) :

- dans une qualification, ce qui fait l'ordre (le meilleur tour, ou le seul
  tour lancé de la qualification sur un tour, §13.2) et ce qu'elle paie (la
  pole, ou les points jusqu'à la dernière place payée) ;
- dans une course, jusqu'où elle paie et ce que vaut la victoire, le tour
  mené, le meilleur tour (et les places d'où il compte), les étapes ; puis ce
  que Pit Box y arbitre, avec les chiffres de l'épreuve : départ lancé, arrêt
  obligatoire et sa fenêtre, limites de piste, faux départ, DRS, vitesse dans
  la voie des stands, ravitaillement ou changement de pneus interdits, deux
  gommes, carburant alloué, temps de conduite, voiture de sécurité ;
- un essai libre n'en a pas.

Les minutes du règlement (fenêtre d'arrêt, temps de conduite) sont dites à la
longueur de course estimée du lancement, comme l'app en jeu les tient (§6.1) ;
sans estimation, telles qu'écrites. Les nombres s'écrivent à la façon de la
langue du joueur.

Ce que le sprint n'a pas (l'arrêt obligatoire, les deux gommes) n'est dit que
sous la course principale, comme l'app le tient en jeu. La règle de grille
d'une course a déjà son réglage sur la même ligne : la liste ne la répète
pas. **Ces phrases ont une seule source**, celle que l'app en jeu doit
reprendre pour annoncer les règles au début de la séance.

## 8. Le connecteur IA

Le détail est au `MCP§`. Ce que cette spec y change : les règlements livrés se
lisent avec leur fiche ; un brouillon choisit un règlement et dit s'il en
applique les réglages conseillés ; la validation signale ce qui s'écarte du
conseillé, les prérequis manquants, et **un règlement fait à la main là où un
règlement livré correspond** à la discipline et à l'année — en Grand Prix
et en Groupe C seulement, puisque les coupes, le GT, les prototypes actuels et
les formules de promotion n'ont pas d'année. Un brouillon peut
donner leur classe, leur catégorie et leur équipage aux engagés, et son
barème d'épreuve à chaque manche. Ce dernier n'est
qu'une information : un joueur peut vouloir son propre règlement.

## 9. La discipline Grand Prix

Le championnat du monde depuis 1950, une saison par règlement, onze ères là où
le barème change. Le nombre de courses de 1950 à 1960 compte les 500 miles
d'Indianapolis, qui comptaient pour le championnat ; c'est lui qui sert à la
transposition (§4.1).

**Saisons réelles livrées** (`CHAMP§7`) : 1962, 1967, 1970, 1975, 1979, 1986,
1990, 1991, 1994, 1997, 2000, 2004, 2005, 2010, 2013, 2021 et 2026. Les choix de lecture sont dans le `$comment` de
`grand-prix.json`, les règles qu'ils fixent sont ici :

- **Une qualification sur un tour** (2003–2005, §9.5) donne autant de séances
  que la saison en courait, chacune un tour par voiture.
- **Une qualification éliminatoire** (§9.4) donne **trois** qualifications,
  chacune à sa durée : 20, 15 et 10 minutes en 2010 et 2013, 18, 15 et 12 en 2021, 18,
  15 et 13 en 2026.
- **Un week-end qui change en cours de saison** (2005 : deux tours additionnés
  jusqu'à la sixième manche, un seul ensuite) porte le format des manches qui
  restent ; ses premières manches portent chacune le leur (§9.5).
- **Un week-end de sprint** (2021 : trois ; 2026 : six) est celui de sa manche,
  avec ses séances, ses horaires et ses grilles (`CHAMP§6.3`).
- **Les essais ne portent une durée que si elle est sourcée** (1997, 2000,
  2004, 2005 : deux d'une heure le vendredi, deux de 45 minutes le samedi).
  1994 a ses deux qualifications d'une heure, et des essais sans durée. 1962,
  1967, 1970, 1975, 1979 et 1986 n'ont ni week-end ni plateau, faute de source ;
  chacune de leurs manches porte sa propre distance et l'heure de sa course
  quand une source la donne. 1994, 1997 et 2010 ont leur
  week-end, sans plateau.
- **Une course arrêtée avant son terme garde la distance prévue** (1975 :
  Montjuïc, Monaco, Silverstone, Österreichring) ; une course raccourcie
  avant son départ a la distance du départ (Monza 1979 : 50 tours).
- **Un circuit refait sur un autre tracé porte `Old`** (Spa, Charade,
  Hockenheim, Interlagos) : l'édition d'aujourd'hui court « à la place de »
  lui. L'Österreichring est un circuit à part, comme la Nordschleife : le Red
  Bull Ring ne passe pas pour lui.
- **Les voitures conseillées** sont celles du contenu officiel qui ont couru la
  saison : 1962, 1967, 1970, 1975 et 1986 en ont. 1979 et 2010 conseillent
  un mod, la RSS Formula 1979 et la RSS Formula 2010. Les autres saisons n'en ont pas encore.
- **Les troisièmes pilotes du vendredi** (2004–2005) ne courent pas et ne
  comptent pas au plateau ; les Formule 2 du Grand Prix d'Allemagne 1967 ne
  sont pas modélisées.

### 9.1 Les règles et leurs solutions

| Règle | Saisons | Solution |
| --- | --- | --- |
| Barème, sprint, meilleur tour, résultats retenus, écuries | toutes | réglage Pit Box (§4) |
| Points doublés à la dernière course | 2014 | réglage Pit Box (§4.2) |
| Deux qualifications, le meilleur temps des deux fait la grille | 1950–1995 | réglage Pit Box : format et règle de grille (§9.2) |
| Qualification éliminatoire en trois parties | 2006– | réglage Pit Box : format et règle de grille (§9.4) |
| Règle des 107 % | 1996–2002, 2011– | réglage de la saison, appliqué à la grille que Pit Box construit (§9.3) |
| Longueur de course | 300 km et 2 h dès 1958, 305 km dès 1989, 290 km dès 2027 | longueur de référence (§3) |
| Ravitaillement interdit | 1984–1993, 2010– | app Pit Box |
| 195 L d'essence par voiture pour la course | 1986 | app Pit Box (§12.3) |
| Pas de changement de pneus en course | 2005 | app Pit Box |
| Deux composés secs en course, sauf pneus pluie ou intermédiaires | 2007– | app Pit Box, jugé au retour |
| DRS à moins d'une seconde | 2011–2025 | app Pit Box |
| Vitesse dans la voie des stands | 1994– | app Pit Box |
| Limites de piste, faux départ | toutes | app Pit Box |
| Voiture de sécurité | 1993–, virtuelle dès 2015 | app Pit Box (§6.4) |
| Couvertures chauffantes | 1985– | AC (oui ou non), sans réglage par type de pneu |
| Slicks, pneus rainurés, aéro active et mode dépassement | selon la saison | voitures conseillées : ils viennent du mod |
| Voiture partagée, course arrêtée tôt | 1950–1957, ponctuel | ignoré (§4.2) |

**Non arbitré en v1**, et dit comme tel dans la fiche de chaque saison
concernée : les pneus de départ imposés aux qualifiés de la dernière partie.

**En 2026, l'app ne juge ni le mode ligne droite ni le mode dépassement** : la
voiture les offre ou non, sans contrôle. Le règlement réel (FIA 2026, section
B, édition 9, B7.1 et B7.2) :

- **mode ligne droite** : ouvert à tous, sans écart à tenir ;
- **mode dépassement** : l'écart se mesure à une ligne de détection propre au
  circuit ; permis dès que le premier franchit cette ligne après le départ ;
  coupé sous voiture de sécurité jusqu'à ce que toutes les voitures aient
  repassé la ligne, et coupé sur piste glissante.

### 9.2 Le format à deux qualifications

Un modèle de week-end livré de plus (`CHAMP§6.1`) : la première
qualification le vendredi, la seconde le samedi, la course le dimanche quand la
saison étale son week-end ; enchaînées sinon, chacune démarrant tout de même
son lancement, puisque le jeu n'enchaîne pas deux qualifications (`CHAMP§6`). La grille de la course est construite (`CHAMP§8.3`) selon
une règle de grille nouvelle, **le meilleur temps des deux qualifications** ;
un pilote qui n'a de temps que dans l'une prend celui-là, un pilote sans temps
part derrière.

Le Quick Drive ne démarre pas une qualification seule (`CHAMP§6`) : elle se
lance comme une qualification suivie d'une course, pour garder le comportement
d'AC en qualification (les IA y font de vrais tours rapides, ce que le Track
day ne garantit pas). À la fin de la qualification, Pit Box demande au joueur
de quitter le jeu ; la course n'est pas courue et rien n'en est retenu. **En
jeu**, l'app le dit dès la qualification finie, puis en grand sur tout l'écran
pendant la course en trop, aussi longtemps que le joueur y reste et même
fenêtres fermées ; elle n'y juge rien et n'y ouvre aucune fenêtre. Elle est
liée pour un tel lancement même quand la saison n'a rien à arbitrer. Fermer
le jeu à la place du joueur reste à étudier : le résultat ne s'écrit qu'à une
sortie normale du jeu (`RESULTAT§3.1`).

### 9.3 La règle des 107 %

À la construction de la grille, un pilote dont le meilleur temps de
qualification dépasse 107 % du meilleur temps (celui de la première partie,
dès 2011) ne part pas. Un règlement peut dire une autre limite (105 % en
Tourisme allemand 1996, §13.3). La limite vaut aussi pour une course dont la
grille vient de la course précédente, d'une qualification à deux étages ou
de sa course qualificative (§13.3) : qui ne part pas de l'une ne part pas des
autres. Un tour unique (§13.2) ne juge personne :
la limite se lit sur la qualification ordinaire. C'est un réglage de la saison, éteint par défaut et
allumé par les réglages conseillés des saisons qui l'avaient. Le joueur part
toujours, même au-delà, et un pilote sans temps part derrière.

Elle ne vaut que pour une grille que Pit Box construit : sous elle, c'est donc
Pit Box qui construit toute grille, et la course part d'elle-même dans son
propre lancement, après celui de la qualification (`CHAMP§6`). Les saisons à
107 % conseillent le Grand Prix « course à part » (`CHAMP§6.1`), qui le dit
d'avance ; un autre format y est découpé de même, jamais refusé.

### 9.4 La qualification éliminatoire

Un modèle de week-end livré de plus (`CHAMP§6.1`) et une règle de grille : les
trois dernières qualifications de la manche avant la course en sont les
parties, Q1, Q2 et Q3, chacune dans son propre lancement — le jeu n'en enchaîne
pas deux (`CHAMP§6`) —, la course dans le sien, sur la grille que Pit Box
construit. Les saisons 2006 et suivantes le conseillent ; une saison créée
avant, sur une qualification unique, ne s'en écarte pas pour autant (§3).

- Q1 réunit tout le plateau ; chaque partie suivante, les plus rapides de la
  précédente, et seuls eux sont envoyés au jeu.
- La dernière partie réunit les N plus rapides (10 par défaut, le nombre est
  un paramètre de la règle) ; ceux qui ne vont pas jusque-là sont éliminés à
  parts égales entre les parties d'avant, le reste d'une division tombant tôt :
  20 voitures font 20, 15, 10 ; 22 font 22, 16, 10 ; 24 font 24, 17, 10, comme
  les vraies saisons.
- La grille : l'ordre de la dernière partie, puis les éliminés de chaque
  partie, de la plus tardive à la première, dans l'ordre de celle-ci. Une
  voiture qualifiée sans temps dans une partie part derrière les chronométrées
  de cette partie, dans l'ordre où elle s'y est qualifiée.
- Le joueur éliminé roule quand même les parties suivantes — le jeu a besoin
  de sa voiture —, mais rien n'en est retenu et il garde la place de son
  élimination.
- Sous la règle des 107 % (§9.3), seule Q1, que tous courent, juge.
- Une partie non courue : la grille se fait sur celles qui l'ont été.

### 9.5 La qualification sur un tour, 2003–2005

Chaque séance se court comme celle du Tourisme (§13.2) : le joueur seul en
piste, un tour lancé, les temps des IA tirés. L'ordre de passage n'a donc
aucun effet en piste : **il est dit au joueur**, avec sa place dans l'ordre,
sur la page de la manche et par l'app à l'ouverture de la séance. L'astérisque
marque ce qui n'est pas sourcé, ici comme dans la fiche de la saison.

| Saison | Séances | Ordre de passage | Grille |
| --- | --- | --- | --- |
| 2003 | vendredi 13 h\*, samedi 13 h\* | celui du championnat ; puis l'inverse du vendredi | le samedi seul |
| 2004 | samedi 14 h, deux parties à la suite | l'arrivée de la course précédente, vainqueur d'abord ; puis l'inverse de la première partie | la seconde partie seule |
| 2005, manches 1 à 6 | samedi 13 h, dimanche 10 h | l'arrivée de la course précédente inversée, vainqueur en dernier ; puis l'inverse du samedi | le cumul des deux tours |
| 2005, dès la 7e | samedi 13 h | l'arrivée de la course précédente inversée | ce tour |

- **À la première manche**, l'ordre vient de la saison d'avant, que Pit Box n'a
  pas : la règle est dite, sans place. De même tant que la séance dont l'ordre
  dépend n'est pas courue.
- **Une voiture sans temps** est comptée au fond de sa séance : elle part donc
  la première de la suivante. Au cumul de 2005, une voiture qui n'a qu'un
  temps part derrière celles qui en ont deux\*.
- **L'essence de la course** n'est qu'un rappel, sur la séance qui fait la
  grille : Pit Box ne la règle pas et ne la vérifie pas.
- Une saison créée avant, sur une qualification ordinaire, la garde et ne
  s'écarte pas du règlement pour autant (§3) ; l'ordre et l'essence ne se
  disent que d'une séance sur un tour.

## 10. La discipline Coupe de marque

Les coupes monomarques : une même voiture pour tous, des courses courtes, deux
par manche le plus souvent. Elles n'ont pas d'ères : chaque coupe réelle a son
propre format, et ces formats bougent peu. **Un règlement par format de coupe
réel, saison actuelle seulement**, nommé par ce qui le distingue :

| Règlement | Ce qui le distingue |
| --- | --- |
| Coupe de marque — lever de rideau | une qualification, une seule course |
| Coupe de marque — deux sprints | deux qualifications, une par course |
| Coupe de marque — grille inversée tirée au sort | deux courses, la seconde sur l'arrivée de la première, tête inversée |
| Coupe de marque — tout le monde marque | un barème qui descend jusqu'au fond de la grille, bonus de pole, de tours menés et de meilleur tour |
| Coupe de marque — arrêt obligatoire | deux courses longues, un arrêt au stand dans une fenêtre |

**Les voitures conseillées le sont par famille** de la taxonomie
(`TAXO§`), pas par modèle : la famille *cup* couvre les voitures de coupe
livrées par AC et celles des mods qui en portent le tag.

### 10.1 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Barème, résultats retenus | tous | réglage Pit Box (§4) |
| Une qualification par course de la manche | deux sprints, arrêt obligatoire | réglage Pit Box : format et règle de grille « résultat de la séance » (`CHAMP§8.3`) |
| Seconde course sur l'arrivée de la première, les N premiers inversés | grille inversée | réglage Pit Box : N tiré entre deux bornes (§10.2) |
| Un barème par course de la manche | grille inversée | réglage Pit Box (§10.2) |
| Points au meilleur temps de chaque qualification | grille inversée, arrêt obligatoire | réglage Pit Box (§10.2) |
| Point au meilleur tour de la manche | grille inversée | réglage Pit Box (§10.2) |
| Pole, meilleur tour de chaque course | tout le monde marque | réglage Pit Box (§4) |
| Points au plus de tours menés | tout le monde marque | réglage Pit Box, lu dans le fichier de résultat du jeu (§10.2) |
| Arrêt obligatoire dans une fenêtre, durée minimale | arrêt obligatoire | app Pit Box, avec les sanctions en temps du règlement réel (§10.2) |
| Départ lancé | tout le monde marque, arrêt obligatoire | app Pit Box (§6.3) |
| Classes Pro, Pro-Am, Am | toutes les coupes réelles | ignoré : le multiclasse le permet (`CHAMP§7.3`), les coupes livrées ne déclarent pas encore leurs catégories |

Les limites de piste, le faux départ et la vitesse dans la voie des stands
sont arbitrés comme en Grand Prix (§6), avec les paramètres du règlement.

### 10.2 Ce que le modèle ajoute

- **Chaque qualification juste avant sa course**, dans les formats à deux
  qualifications : une coupe réelle les court parfois toutes deux d'abord,
  l'écart ne change que l'ordre des séances.
- **Un barème par course** : la première et la seconde course d'une manche
  peuvent avoir chacune le leur ; une manche d'une seule course prend le
  barème de course seule.
- **Les points de qualification** : au meilleur temps de *chaque*
  qualification, quand la pole (§4) n'en récompense qu'une par manche.
- **Le meilleur tour de la manche** : un seul point pour le meilleur tour de
  toutes les courses de la manche, quand le meilleur tour habituel marque à
  chaque course.
- **La grille inversée tirée au sort** : comme « inverse des N premiers »
  (`CHAMP§8.3`), mais N tiré entre deux bornes sur la graine de la manche
  (`CHAMP§13.1`) ; le même lancement retire le même N, et l'écran de la
  manche le dit avant le départ de la course.
- **Les tours menés** : lus dans le fichier de résultat du jeu, qui garde
  chaque tour de chaque voiture ; mène un tour la voiture qui l'a bouclé la
  première. Ils ne demandent donc ni CSP ni l'app Pit Box. Les points vont au
  pilote qui a mené le plus de tours de la course ; à égalité, au mieux
  classé à l'arrivée.
- **L'arrêt obligatoire** (la règle commune du §6.1) : l'app Pit Box relève l'arrêt au stand, son moment
  et sa durée à l'arrêt ; un arrêt hors de la fenêtre, trop court ou absent
  reçoit la sanction en temps que le règlement réel prévoit, ajoutée au
  retour (1 s pour une seconde manquante ou moins, 20 s au-delà, 5 s pour un
  arrêt commencé hors fenêtre). **Aucun arrêt disqualifie** : le règlement
  réel ne le dit pas, et c'est la seule sanction qui ne laisse aucun
  avantage. Le premier arrêt dans la fenêtre compte ; sans arrêt dans la
  fenêtre, le premier arrêt fait. Le joueur comme les IA y sont tenus ; une IA qui ne s'arrête pas
  d'elle-même est appelée au stand dans la fenêtre.

## 11. La discipline GT

Des GT3 de plusieurs marques, équilibrées par le ballast et le restrictor, et
des équipages de pilotes de niveaux différents qui se relaient. **Un règlement
par championnat réel actuel**, sprint et endurance, **plus les saisons
passées livrées** (§11.4).

| Règlement | Ce qui le distingue |
| --- | --- |
| GT — sprint | deux courses d'une heure par manche, une qualification chacune, des demi-points, un arrêt obligatoire avec changement de pilote |
| GT — endurance | une course de 3 h, 6 h ou 24 h par manche, chacune avec son barème et ses règles, des points intermédiaires aux 24 h, des relais réglés par des temps de conduite, trois qualifications |

Le 3 h a deux arrêts avec changement de pilote, à faire quand on veut ; le
6 h n'a pas d'arrêt obligatoire à lui, ses relais limités font les arrêts ; le
24 h a un arrêt de 5 min entre la 11e et la 22e heure. Hors de ces épreuves,
une manche d'endurance se juge comme un 3 h.

**Les deux se courent en catégories** : Pro, Gold, Silver, Bronze (`CHAMP§7.3`),
une seule classe de voiture, GT3, et un classement général. Les points, la
pole et le meilleur tour se jugent au général et dans chaque catégorie. Les
voitures conseillées sont celles de la famille *gt* portant le tag *gt3*.

### 11.1 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Catégories, classement général et par catégorie | les deux | réglage Pit Box (`CHAMP§9.3`) |
| Un point au meilleur temps de chaque qualification, au général et par catégorie | les deux | réglage Pit Box (§10.2) |
| Barème selon la durée de l'épreuve, points intermédiaires des 24 h | endurance | réglage Pit Box (§4.5) |
| Superpole des 24 h et ses points (3-2-1) | endurance | app Pit Box, à étudier (§11.3) ; d'ici là, ni séance ni points, et la fiche le dit |
| Demi-points | sprint | réglage Pit Box (§4.5) |
| Arrêt obligatoire dans une fenêtre, avec changement de pilote ; arrêt minimal des Bronze | sprint | app Pit Box (§6.1) |
| Deux arrêts obligatoires avec changement de pilote (3 h), arrêt technique de 5 min (24 h) | endurance | app Pit Box (§6.1) |
| Relais et temps de conduite par pilote | les deux | app Pit Box (§6.2) |
| Tous les pilotes d'un équipage marquent | les deux | réglage Pit Box (`CHAMP§7.4`) |
| Équilibrage des performances | les deux | réglage Pit Box : ballast et restrictor par classe (`CHAMP§7.3`) |
| Course au temps | les deux | réglage Pit Box : la course se court en tours ; ses fenêtres et ses temps de conduite suivent sa durée estimée (§6.1) |
| Stop-and-go sans durée dans le règlement | les deux | choix Pit Box : 10 s à l'arrêt |
| Qualification en trois séances, une par pilote, grille à la moyenne | endurance | réglage Pit Box et app Pit Box (§11.3) |
| Fenêtre d'arrêt partagée en deux groupes de catégories | sprint | ignoré : décidée épreuve par épreuve ; une seule fenêtre |
| Catégorie Pro-Am des 24 h | endurance | ignoré |
| Départ lancé | les deux | app Pit Box (§6.3) |
| Voiture de sécurité, neutralisation à 80 km/h | les deux | app Pit Box (§6.4) |

### 11.2 Ce que le modèle ajoute

Tout ce que le GT demande est commun : les classes et les équipages
(`CHAMP§7.3`, `CHAMP§7.4`), les barèmes par épreuve, les points
intermédiaires et les demi-points (§4.5), l'arrêt obligatoire à plusieurs
arrêts et à temps minimal par catégorie (§6.1), les relais (§6.2), la
qualification par pilote et la Superpole (§11.3). Rien n'est propre au GT,
pour que les prototypes d'endurance le reprennent.

### 11.3 La qualification d'endurance

**Comme en réalité, trois séances, une par pilote**, et la grille au temps
moyen des pilotes de la voiture ; le point de qualification va au meilleur
temps moyen, au général et par catégorie. Dans chaque séance, une IA prend le
niveau du pilote de son équipage qui la roule (son nom reste celui de la
voiture, §6.2). La séance de rang k d'une manche revient au pilote k de chaque
équipage ; un équipage plus court que les séances recommence par son premier
pilote, et une voiture de quatre pilotes fait rouler les trois premiers. Une
voiture chronométrée dans moins de séances part derrière celles qui le sont
dans toutes.

**Dans la voiture du joueur**, chaque séance revient au pilote qui la roule :

- **un pilote humain** la roule lui-même. Plusieurs joueurs d'un même
  équipage se partagent ainsi les séances, chacun la sienne ;
- **un coéquipier IA**, au choix du joueur, une fois pour la saison et
  modifiable à chaque manche : **simulé**, son temps est celui de l'IA de la
  séance au niveau le plus proche du sien, sur une voiture de sa classe ; ou
  **roulé**, la voiture tourne sous son nom au pilote automatique. Simulé, à
  égalité de temps, il se classe derrière l'IA dont il prend le temps.

**La Superpole des 24 h** suit la qualification : les 20 premiers au temps
moyen y prennent part, **une voiture à la fois, un seul tour lancé**, et ce
tour fixe l'ordre des 20 premières places de la grille. Ses trois premiers
marquent 3, 2 et 1 points au général. AC ne sait pas courir une voiture à la
fois : la solution retenue (l'app tient les voitures au stand et les relâche
une à une) attend un essai en jeu (`CHANTIERS.md`).
D'ici là, la grille des 24 h est celle du temps moyen, sans points de
Superpole, et la fiche le dit.

### 11.4 Les saisons passées

Chaque saison est un règlement, avec son calendrier, son plateau et son
week-end réels, sous un nom neutre (§2) : **GT mondial 1997, GT mondial 1998,
GT mondial 2003, GT européen — sprint 2016 et GT européen — endurance 2016**.
Aucun règlement ne couvre une ère, le barème et les points de Spa ayant changé
presque chaque année de 2000 à 2004. 1997 et 1998 partagent une variante,
« GT mondial — GT1 1997–1998 », et sa fiche : celle de 2003 ne leur convient
pas. Une saison n'a qu'un format de week-end, d'où deux saisons pour 2016,
chacune avec son titre : le classement général qui additionnait les deux coupes
n'est pas calculé.

| Point | 1997 | 1998 |
| --- | --- | --- |
| Classes | GT1 (`gt1` du catalogue) et GT2 (`gt2`), chacune son titre pilotes et écuries, pas de général | les mêmes |
| Barème | 10-6-4-3-2-1 aux six premiers de chaque classe, rien pour la pole ; toutes les voitures d'une écurie marquent | le même ; une écurie marque avec deux voitures au plus (ses deux meilleures de chaque course) |
| Manches | onze : courses de 4 h, de 3 h à Helsinki, Sebring et Laguna Seca, les 1000 km de Suzuka | dix : 500 km, les 1000 km de Suzuka ; Homestead et Laguna Seca hors d'Europe |
| Week-end | une qualification, la course ; essais, durées et voiture de sécurité **non sourcés** ; départ lancé, la règle de la série, non sourcé pour 1997 | trois essais d'une heure, deux qualifications (45 min de piste par classe), la grille au meilleur temps de chaque voiture ; départ lancé, voiture de sécurité |
| Équipages | deux ou trois pilotes, lus aux résultats (aucune voiture à un seul pilote) | deux ou trois : trois au plus, et nul ne conduit plus de 55 % de la distance d'affilée |
| Plateau | 24 GT1 (7 écuries de deux, 10 seules), 18 GT2 (3 de deux, 12 seules) | 10 GT1 (4 de deux, 2 seules), 16 GT2 (5 de deux, 6 seules) : le GT1 maigre est livré tel quel |
| Non arbitré | rien d'écrit : aucune source sur les brides ni les temps de conduite de 1997 | les brides de chaque voiture (cylindrée, soupapes, poids) ; les temps de conduite, part d'une distance et d'une durée |

Le plateau de ces deux saisons compte les voitures engagées à au moins la
moitié des manches (liste des engagés), par numéro ; les voitures d'un engagé
vont par deux, une impaire seule.

| Point | 2003 |
| --- | --- |
| Classes | GT (`gt1` du catalogue) et N-GT (`gt2`), chacune son titre pilotes et écuries, pas de général ; les deux voitures d'une écurie marquent |
| Barème | 10-8-6-5-4-3-2-1 aux huit premiers de chaque classe, rien pour la pole |
| Manches | dix : neuf de 500 km et les 24 Heures de Spa, qui paient la moitié du barème après 6 h et 12 h |
| Week-end | deux qualifications, la grille au meilleur tour des deux ; départ lancé et voiture de sécurité |
| Équipages | de deux à quatre pilotes |
| Plateau | Barcelone : 18 GT (5 écuries de deux, 8 voitures seules), 19 N-GT (6 écuries de deux, 7 seules) |
| Non arbitré | le lest au succès (la règle de retrait n'est pas connue, et le modèle n'a qu'un barème de lest pour toutes les classes) ; la limite de trois heures d'affilée aux 24 h (une seule mention de presse) |

| Point | Sprint 2016 | Endurance 2016 |
| --- | --- | --- |
| Manches | cinq week-ends de deux courses d'une heure | trois courses de 3 h, une de 1000 km, les 24 Heures de Spa |
| Barème | course qualificative 8-6-4-3-2-1, course principale 25-18-15-12-10-8-6-4-2-1 | 3 h : 25-18-15-12-10-8-6-4-2-1 ; 1000 km : 33-24-19-15-12-9-6-4-2-1 ; 24 h : 12-9-7-6-5-4-3-2-1 après 6 h et 12 h, puis le barème des 3 h |
| Pole | un point, au poleman de la course qualificative | un point, à la voiture en pole |
| Essais | deux séances, 40 puis 80 min (30 puis 60 à Brands Hatch) | deux séances de 90 min : essais libres, puis pré-qualifications (60 min à Spa) |
| Grille | la course principale part sur l'arrivée de la qualificative | au meilleur tour des trois qualifications de 15 min, une par pilote |
| Équipages | deux pilotes | trois ou quatre |
| Catégories | Pro, Silver, Pro/Am, Am | Pro, Pro/Am, Am |
| Arrêts | un avec changement de pilote, de la 25e à la 35e minute, fenêtre **déduite** des 25 min que chacun doit conduire pour marquer et dite telle sur la fiche ; aucun temps minimum | aux 24 h seulement, un arrêt technique de 5 min au moins avant la 22e heure |
| Plateau | Misano, 39 voitures, les comptes par catégorie exacts, 13 écuries de deux et les autres voitures seules | Monza, 57 voitures, même règle |
| Non arbitré | la qualification à élimination en trois parties (une seule séance de 40 min) | la durée maximale d'un relais, les arrêts obligatoires des 3 h et des 1000 km, le temps minimum d'un arrêt complet (Pit Box ne chronomètre que l'arrêt obligatoire) |

## 12. La discipline Prototypes d'endurance

Des prototypes et des GT sur la même piste, chaque classe courant sa propre
course, des équipages qui se relaient. Elle reprend tout ce que le GT a
apporté (§11.2) : classes, catégories de pilote, équipages et relais, barème
selon l'épreuve, arrêt obligatoire. **Un règlement par championnat réel
actuel**, comme le GT, **plus le Groupe C (1982–1992), une saison par
règlement comme Grand Prix, et le championnat du monde de 2014–2016**,
parce qu'AC en livre des voitures. **Le championnat du monde se décline
aussi en saisons, à partir de 2024**, rangées comme le Groupe C (une par
année, dans une même bande).

| Règlement | Ce qui le distingue |
| --- | --- |
| Prototypes — championnat du monde | Hypercar et GT3 ; des courses de 6 h, de 8 h, de 10 h ou de 1 812 km et une de 24 h, chacune avec son barème |
| Prototypes — série européenne de 4 h | LMP2, LMP2 Pro/Am, LMP3 et GT3 ; une course de 4 h ; en LMP2 Pro/Am et en GT3, le Bronze de l'équipage qualifie la voiture |
| Prototypes — nord-américain | GTP, LMP2, GTD Pro et GTD ; des courses de 1 h 40 à 24 h, un barème qui descend jusqu'au fond de la grille, et des points à chaque place de qualification |
| Prototypes — championnat du monde 2014–2016 | LMP1, LMP2, GTE Pro et GTE Am ; un demi-point à chaque autre voiture classée ; les 24 heures doublées du premier au dernier, jamais la pole |
| Prototypes — Groupe C 1982 … 1992 | une saison par année : barème, résultats retenus, classes C1 et C2, et l'allocation de carburant de la saison |
| Prototypes — championnat du monde 2024 … | une saison par année : son barème et celui de chaque durée d'épreuve qu'elle a courue, son point de pole, et sa saison réelle ; tout le reste est celui du championnat du monde |

**Une saison du championnat du monde** ne porte que ce qui change d'une
année à l'autre : son barème (celui des 6 h), un barème par durée d'épreuve
courue cette année-là (6 h, 8 h, 10 h, 1 812 km, 24 h, §4.5), son point de
pole par classe et, une fois sourcée, sa saison réelle (`CHAMP§7`), dont
chaque manche porte sa propre longueur de course et prend ainsi l'épreuve de
cette longueur. Le reste vient du règlement *championnat du monde* : les
classes Hypercar et LMGT3, sans classement général, les équipages de deux ou
trois, le Bronze qui qualifie en LMGT3, la grille par classe, les règles
arbitrées, les voitures conseillées. Ce règlement-là reste livré, à côté des
saisons : des championnats l'utilisent. Les LMP2, qui ne courent plus que les
24 heures sans marquer au championnat, n'y sont pas.

**Chaque classe est classée à part, sans classement général** pour les trois
règlements actuels et celui de 2014–2016 : points, pole et meilleur tour se jugent dans la classe
(§4.4). **Le Groupe C classe au général**, comme à l'époque ; la C2 a aussi
son classement, au même barème, les saisons où elle avait sa coupe
(1985–1989, 1992), et la C1 n'en a jamais (§12.2). **C1 ou C2** se lit sur
les tags de la voiture : C2 si elle porte « c2 » ou « group c2 », sinon C1,
les fichiers des mods ne disant d'ordinaire que « Group C ». Le joueur
corrige en ajoutant le tag. La saison 1982 n'a que la C1. La saison 1989 porte
sa saison réelle : huit manches de 480 km, de Suzuka à Mexico, et un plateau
par classe : 24 C1 (cinq paires, quatorze voitures seules, la Mazda 767B
comprise) et 11 C2 (une paire, neuf seules).

**Les équipages** : deux ou trois pilotes au championnat du monde et dans
la série européenne, deux à quatre au nord-américain, un à trois en
Groupe C, où les sources ne donnent aucun temps de conduite.

**Les catégories de pilote sont celles de la FIA** : Platine, Or, Argent,
Bronze. Une classe peut exiger une catégorie dans l'équipage (un Bronze en
LMP2 Pro/Am et en GT3) : la saison le signale à la validation, sans
bloquer.

**Les voitures conseillées le sont par famille** (`TAXO§`), sans nom de mod :
la famille *prototype* et ses tags pour les classes de prototypes (les tags
d'une Hypercar sont ceux des prototypes, pas le tag *hypercar*, qui désigne
aussi des voitures de route), *gt* et *gt3* pour les GT3. AC livre des
Groupe C ; les prototypes actuels, les LMP2 et les LMP3 viennent de mods.
Le règlement 2014–2016 conseille aussi par leur nom les voitures que le jeu
livre de ces saisons : quatre LMP1 et une GTE. La *Lotus Evora GTE* du jeu
est la voiture de route, et la 911 RSR de 2017 n'est pas de la période :
aucune n'est conseillée.

### 12.1 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Classes, catégories, classement par classe | tous | réglage Pit Box (`CHAMP§9.3`) |
| Barème selon la durée de l'épreuve | championnat du monde | réglage Pit Box (§4.5) |
| Les 24 heures doublées, la pole non | championnat du monde 2014–2016 | réglage Pit Box : multiplicateur de l'épreuve (§4.2) |
| Un demi-point à chaque autre voiture classée | championnat du monde 2014–2016 | réglage Pit Box : barème des voitures classées (§4.2) |
| Un point de pole par classe | championnat du monde, série européenne | réglage Pit Box (§4) |
| Des points à chaque place de qualification | nord-américain | réglage Pit Box : barème de qualification complet (§12.2) |
| Grille par classe, chaque classe derrière la précédente | tous les actuels | réglage Pit Box : règle de grille « par classe » (§12.2) |
| Une qualification par classe | tous les actuels | approximation : une seule qualification, classée classe par classe |
| Le Bronze de l'équipage qualifie la voiture | série européenne (LMP2 Pro/Am, GT3), championnat du monde (GT3) | app Pit Box, avec les équipages du GT (§12.2) |
| Relais et temps de conduite par pilote | tous les actuels | app Pit Box (§6.2), avec les temps que les sources donnent |
| Tous les pilotes d'un équipage marquent | tous | réglage Pit Box (`CHAMP§7.4`) |
| Équilibrage des performances | tous les actuels | réglage Pit Box : ballast et restrictor par classe (`CHAMP§7.3`) |
| Course au temps | tous | réglage Pit Box : la course se court en tours, comme en GT (§11.1) |
| Allocation de carburant pour la course | Groupe C | app Pit Box (§12.3) |
| Nombre de ravitaillements limité | Groupe C 1982, 1983 | app Pit Box (§12.3) |
| Coupe de la C2, classée à part | Groupe C, selon la saison | réglage Pit Box (§12.2), au barème du général |
| Barème selon la longueur de la course | Groupe C 1988 | réglage Pit Box (§4.5) |
| Qualification éliminatoire (Hyperpole) et ses pilotes imposés | championnat du monde | hors v1 : une seule qualification |
| Points de la coupe des courses d'endurance (à des heures fixes de la course) | nord-américain | ignoré : un championnat à part |
| Course arrêtée tôt, demi-points | Groupe C, ponctuel | ignoré (§4.2) |
| Classes autres que C1 et C2 (Groupe B, IMSA, Groupe 6…) | Groupe C | ignoré : elles marquaient, mais AC n'en livre pas, et la fiche le dit |
| Départ lancé | tous | app Pit Box (§6.3) |
| Voiture de sécurité | tous sauf le Groupe C | app Pit Box (§6.4) |
| Neutralisation à 80 km/h | championnat du monde et série européenne | app Pit Box (§6.4) |

Les limites de piste, le faux départ et la vitesse dans la voie des stands
sont arbitrés comme ailleurs (§6).

### 12.2 Ce que le modèle ajoute

- **La classe d'une voiture** se déduit de ses tags (casse et `#` ignorés) :
  quand plusieurs classes l'acceptent, celle dont un tag propre — qu'aucune
  autre ne liste — correspond, sinon la première. Sans tag reconnu, la
  première classe de sa famille.
- **La grille par classe** : une règle de grille nouvelle (`CHAMP§8.3`).
  Les classes partent dans l'ordre du règlement (la plus rapide devant), et
  chacune dans l'ordre de sa qualification ; un pilote sans temps part en
  queue de sa classe, une voiture sans classe derrière toutes. Pit Box
  construit cette grille : la course part donc dans son propre lancement,
  après celui de la qualification, comme sous la règle des 107 % (§9.3).
- **Le barème de qualification complet** : la qualification marque à chaque
  place, comme une course (35-32-30…), dans chaque classe. Il étend les
  points de qualification de la coupe de marque (§10.2), qui n'en donnaient
  qu'au premier.
- **Le pilote imposé en qualification** : une classe peut exiger que sa
  qualification soit roulée par un pilote d'une catégorie donnée de
  l'équipage. C'est la qualification par pilote du GT (§11.3) réduite à une
  séance : une IA y prend le niveau de ce pilote, et dans la voiture du
  joueur elle revient à ce pilote — le joueur s'il l'est, sinon un
  coéquipier IA simulé ou roulé. Un équipage sans pilote de cette catégorie
  qualifie avec son pilote le moins bien classé, et la validation le dit.
  La catégorie du pilote de la voiture est celle de l'engagé ; celle d'un
  coéquipier, la bande où tombe son niveau d'IA.
- **Un classement pour certaines classes seulement** : un règlement qui a
  un classement général peut ne classer à part que les classes qu'il nomme
  (Groupe C : la C2 de la coupe, pas la C1). Sans cette liste, chaque classe
  a le sien, comme aujourd'hui.

### 12.3 L'allocation de carburant

Le Groupe C limite la consommation plutôt que la cylindrée : chaque voiture
dispose d'une quantité d'essence pour toute la course, fixée par la saison et
la classe (pour 1 000 km, et à part pour les 24 h). Le championnat
l'abandonne en 1989 ; les moteurs atmosphériques de 3,5 litres n'y ont jamais
été tenus, et aux 24 h de 1991 seules les voitures d'avant 1991 le sont.
**L'app Pit Box compte
l'essence ajoutée à chaque arrêt et refuse tout ajout au-delà de
l'allocation**, sans pénalité, comme en réalité où l'équipe n'avait plus
d'essence à mettre : une voiture à sec s'arrête en piste. L'essence du
départ compte dans l'allocation.

- **L'allocation suit la course jouée** : la quantité pour 1 000 km se
  ramène à la distance jouée (ses tours fois la longueur du circuit). Une
  manche courue comme l'épreuve « 24 h » de la saison — ajoutée à toute
  saison qui a une allocation pour les 24 h — prend celle-ci, ramenée à sa
  part jouée comme les fenêtres d'arrêt (§6.1) ; sans estimation de la
  durée de la course, elle n'est pas tenue.
- **Grand Prix 1986 : 195 L par voiture pour la course**, quelle que soit sa
  longueur et pour tout le plateau, toutes les voitures ayant alors un moteur
  turbo. La quantité se répartit sur la distance écrite de la manche (celle
  de la vraie course, 300 km pour une manche inventée) : une course à moitié
  distance en reçoit la moitié. Le ravitaillement étant interdit, il ne reste
  qu'à finir avec. Les autres saisons à limite de carburant (1984, 1985, 1987,
  1988) ne l'ont pas encore.
- **L'allocation suit la consommation réglée** : à consommation ×4 (une course
  raccourcie dont l'usure suit la vitesse du temps), elle est quatre fois plus
  grande, et le compte reste celui de la vraie course. À consommation nulle,
  elle n'est pas tenue.
- **Le joueur voit l'allocation restante** à l'écran, comme le compteur que
  les équipes avaient dès 1984.
- **Les IA y sont tenues aussi** : l'app leur fixe l'essence demandée à
  leur prochain arrêt (`physics.overrideAIRequestedFuel`), jamais au-delà de
  ce qui leur reste, et retire comme au joueur ce qu'elles auraient pris
  en trop.
- **Le nombre de ravitaillements** : en 1982 et 1983, cinq au plus pour
  1 000 km, ramenés de même à la course jouée (arrondis au plus proche, au
  moins un). Un ravitaillement au-delà est refusé comme un ajout au-delà de
  l'allocation.

**Une voiture qui ne peut pas finir est annoncée avant le départ.** À la
préparation de la manche, Pit Box compare la consommation que donnent les
fichiers de chaque voiture (`fuel_cons.ini`, kilomètres par litre) à son
allocation sur la distance prévue, et au réservoir là où le ravitaillement est
interdit : « Les IA en Lotus 98T tomberont en panne sèche vers le tour 59. »,
une ligne par modèle, et une à part pour la voiture du joueur. Rien n'est
corrigé et la course se lance. Le tour est une estimation : la consommation
du fichier est une moyenne, et plus d'un mod y a laissé celle de la voiture
dont il est parti. Une voiture dont les fichiers ne la donnent pas (une sur
neuf environ) est signalée, une fois par modèle, le joueur compris :
« Lotus 98T : consommation inconnue, à surveiller. »

Une course dont l'allocation n'est pas sourcée ne l'arbitre pas, et la
fiche de la saison le dit : de 1986 à 1988, seules les 24 h ont la leur.

## 13. La discipline Tourisme

Des voitures dérivées de berlines et de compactes de série, un championnat par
pays, chacun avec ses règles. **Un règlement par saison**, comme Grand Prix :
le Super Tourisme britannique de 1994 à 1999, et le championnat allemand de
1984 à 1996 (§13.3). À part, les muscle cars américaines actuelles, un seul règlement (§13.4). Le championnat allemand depuis 2021 court en GT3 : il
relève du GT (§11).

| Saison | Barème | En plus | Week-end conseillé | Résultats retenus |
| --- | --- | --- | --- | --- |
| 1994 | 24-18-12-10-8-6-4-3-2-1 | — | deux courses, la seconde sur l'arrivée de la première | tous |
| 1995 | 24-18-12-10-8-6-4-3-2-1 | — | deux courses, une qualification chacune | tous |
| 1996 | 15-12-10-8-6-5-4-3-2-1 | pole | deux courses, une qualification chacune | tous (non sourcé) |
| 1997 | 15-12-10-8-6-5-4-3-2-1 | pole | deux courses, une qualification chacune | les 10 meilleures manches sur 12 |
| 1998 | 15-12-10-8-6-5-4-3-2-1 | pole ; tour mené | sprint et course principale | tous (non sourcé) |
| 1999 | 15-12-10-8-6-5-4-3-2-1 | pole ; tour mené | sprint et course principale | les 11 meilleures manches sur 13 |

**Le point de pole se donne à chaque course** : au plus rapide de chaque
qualification, puisque chaque course a la sienne. **Les résultats retenus se
comptent en manches** : la saison réelle retenait des courses (20 sur 24 en
1997, 22 sur 26 en 1999), et Pit Box garde la même part en manches de deux
courses.

**Une qualification par course** (1995–1997) : la première qualification fait
la grille de la première course, la seconde celle de la seconde (règlement de
la décennie). 1997 à 1999 ont leur saison réelle (CHAMP§7) : le week-end, le
calendrier, chaque manche sur le layout que la source nomme, et le plateau
(les usines et leurs voitures par manche, puis les indépendants qui ont couru).
En 1997, deux qualifications de 30 minutes et deux courses d'égale longueur,
sans distance sourcée ; 12 manches, huit usines de deux voitures, sept
indépendants.

**Le sprint et la course principale** (1998–1999) : une qualification fait
la grille de la course principale ; une qualification sur un tour fait celle
du sprint (§13.2) ; le sprint court d'abord, puis la course principale, plus
longue, avec un **arrêt obligatoire pour changer au moins deux pneus entre 15
et 70 % de la distance** (§6.1). Le point du tour mené ne vaut que dans la
course principale.

**Les classements** : les écuries, et à part les **indépendants**, par les
catégories (§4.4) : chaque engagé est d'une équipe d'usine ou indépendant,
avec sa plage de niveau d'IA. En 1999, seules les deux meilleures voitures
d'une écurie marquent pour elle (§4.2).

**Les voitures conseillées** : la famille *touring* (`TAXO§`), et par leur
nom les voitures de VRC de l'époque, avec un lien vers leur boutique : une
saison conseille celles de son année et des deux précédentes. Le nom du
règlement n'en cite aucune.

### 13.1 Les règles et leurs solutions

| Règle | Saisons | Solution |
| --- | --- | --- |
| Grille de la course 2 sur l'arrivée de la course 1 | 1994 | réglage Pit Box : « ordre d'arrivée de la course précédente » (`CHAMP§8.2`) |
| Une qualification par course | 1995–1997 | réglage Pit Box : le week-end à deux courses de la coupe de marque (§10) |
| Point de pole à chaque course | 1996–1999 | réglage Pit Box (§10.2) |
| Point pour avoir mené un tour | 1998–1999 | réglage Pit Box (§4.2) |
| Qualification sur un tour pour la grille du sprint | 1998–1999 | app Pit Box (§13.2) ; d'ici là, une qualification ordinaire, et la validation le dit |
| Arrêt obligatoire pour changer des pneus | 1998–1999 | app Pit Box (§6.1) |
| Classement des indépendants | toutes | réglage Pit Box : les catégories (§4.4) |
| Écuries sur leurs deux meilleures voitures | 1999 | réglage Pit Box (§4.2) |
| Résultats retenus en courses | 1997, 1999 | approximation : la même part en manches |
| Lest imposé à une marque en cours de saison | — | ignoré : une décision ponctuelle, pas une règle |
| Course en lever de rideau du Grand Prix, à une seule course | 1995 | ignoré : la manche choisit son week-end |

Les limites de piste, le faux départ et la vitesse dans la voie des stands
sont arbitrés comme ailleurs (§6).

### 13.2 La qualification sur un tour

Une séance de qualification où **chaque voiture n'a qu'un tour chronométré**,
lancé, seule en piste. Elle a son type de session : elle fait la grille de la
course qui la suit, comme une qualification. **L'app Pit Box la conduit** ;
une saison qui en a une lie donc l'app, et sans CSP elle se court comme une
qualification ordinaire (l'avertissement de l'app sans CSP le dit).

1. **le joueur la court seul** : les IA restent au stand toute la séance,
   une séance recommencée depuis le menu du jeu comprise ;
2. il sort quand il veut, boucle un tour de lancement, puis **son seul tour
   lancé**, sans seconde chance : les tours suivants ne comptent pas, même
   après une séance recommencée. Un tour finit à la ligne, voie des stands
   comprise : le joueur peut finir le sien en rentrant au stand ;
3. **le joueur sait toujours quoi faire** : au début, qu'il a un tour de
   lancement puis un seul tour lancé ; ce tour fini, son temps — ou qu'il est
   invalide, sans temps — et qu'il peut quitter la séance ;
4. **de retour dans Pit Box, la séance est complétée** : le temps du joueur
   est son seul tour, lu dans le journal de l'app (aucun s'il est invalide ou
   pas fini), jamais le meilleur tour du jeu ; celui de chaque IA est **tiré**
   autour de son rythme — son temps de la qualification précédente de la
   manche, sinon son niveau d'IA rapporté au tour du joueur — et une fois sur
   vingt perdu, sans temps. La séance est classée sur ces temps, les voitures
   sans temps derrière, et marquée comme simulée. Le même championnat tire
   toujours les mêmes temps ;
5. sans journal de ce lancement (l'app n'a pas tourné ; celui d'un lancement
   précédent ne compte pas), ou sans résultat du jeu, la séance reste ce que
   le jeu en a écrit, comme une qualification ordinaire.
6. **la course qui suit part d'une grille que Pit Box construit**, dans son
   propre lancement : le jeu, qui n'a vu rouler que le joueur, l'aurait mis
   en pole devant des IA sans temps.

Faire rouler les IA une à une a été essayé en jeu et abandonné : l'attente
était longue pour le joueur et les appels du CSP qui retiennent une voiture
n'ont pas tenu (`essais-championnats/csp-en-jeu.md`). Le meilleur tour du jeu
ne sert pas non plus : quitter une séance avant la fin y ajoute des tours
d'IA inventés.

### 13.3 Le championnat allemand, 1984–1996

Treize règlements, nommés « Tourisme allemand *année* » sans marque ni nom de
série, en trois époques. Barème long : 20-18-16-15-14 puis un point de moins
par place jusqu'à 1 au 18e. Barème court : 20-15-12-10-8-6-4-3-2-1.

| Saison | Barème | Week-end conseillé | Résultats retenus (manches) | En plus |
| --- | --- | --- | --- | --- |
| **Groupe A modifié** | | | | |
| 1984 | long | une course | 10 sur 12 | épreuves en deux manches à demi-points |
| 1985 | long | une course | 8 sur 9 (à confirmer) | épreuves en deux manches à demi-points |
| 1986 | long (à sourcer) | une course | tous (à sourcer) | — |
| 1987 | long | une course | 9 sur 10 | — |
| 1988 | long | deux courses | 10 sur 12 | lest estimé |
| 1989 | long | deux étages | 9 sur 11 | lest estimé |
| **Atmosphériques** | | | | |
| 1990 | court | deux étages | tous (à sourcer) | lest estimé |
| 1991 | court | deux courses | tous | — |
| 1992 | court | deux courses | tous | constructeurs sur leur meilleure voiture |
| **Classe 1** | | | | |
| 1993–1994 | court | deux courses | tous (à sourcer) | constructeurs (non sourcé en 1994) |
| 1995 | court | deux courses | tous (à sourcer) | constructeurs ; lest déduit |
| 1996 | court | deux courses | tous (à sourcer) | constructeurs (déduit des totaux) ; lest déduit ; 105 % |

La fiche de chaque règlement dit ce qui est à sourcer, déduit ou estimé.

1991 et 1992 ont leur saison réelle (CHAMP§7) : une qualification, deux courses
d'environ 100 km, le calendrier et le plateau. 1991 compte 10 manches (Brno et
Donington ne valaient que pour la coupe ITR), 1992 en compte 12. Au plateau, une
voiture compte à partir de 7 manches courues ; deux d'une même équipe forment
une paire, une troisième ou une seule est indépendante.

| Règle | Saisons | Solution |
| --- | --- | --- |
| Épreuve en deux manches, chacune à moitié | 1984–1985 | réglage Pit Box (§10.2) : deux courses données à la manche, chacune à demi-barème ; une manche à une course garde le barème plein |
| Invités hors classement | 1984, 1987 et ailleurs | réglage Pit Box (§4.7) |
| Qualification à deux étages | 1989–1990 | les 16 premiers de la qualification font un tour lancé chacun (§13.2) pour les places 1 à 16 ; les autres sont classés par une course qualificative courte, sans points, que les 16 premiers ne courent pas. Elle part donc dans son propre lancement ; le joueur la court toujours, derrière, même s'il est dans les 16, et son arrivée n'y compte pas. Tout le monde fait le tour lancé, qui ne compte que pour les 16 premiers. Une grille sans IA au-delà des 16 le signale avant la manche |
| Constructeurs sur leur meilleure voiture | 1992–1996 | réglage Pit Box (§4.2) : la marque est l'écurie de l'engagé |
| Lest au succès estimé : +20, +15, +7,5 kg au podium, −5 hors des points, 100 au plus | 1988–1990 | réglage Pit Box (§4.6), modifiable dans une copie |
| Lest au succès déduit d'un relevé : 3 kg par place dans les six premiers (6e 3 … 1er 18) | 1995–1996 | réglage Pit Box (§4.6) |
| Lest par marque fixé par les commissaires | 1984–1987 | non arbitré |
| Course 2 sur l'arrivée de la course 1 | 1988–1996 | sourcé pour 1996 seulement, appliqué à toutes |
| Qualification en deux groupes | 1996 | réglage de la séance (§14.3), à poser soi-même : le week-end conseillé garde une séance d'un seul groupe |
| Limite de 105 % | 1996 | réglage de la saison (§9.3) |
| Classement des équipes | 1993– | ignoré |
| Courses d'invitation et de coupe | — | ignorées |
| 20 voitures au lieu de 16 au tour lancé de Zolder | 1989 | ignoré |

**Les voitures conseillées** sont des voitures de base du jeu ou des mods
nommés, sans lien : une saison sans voiture conseillée se court avec des mods.

### 13.4 Les muscle cars américaines

Des muscle cars américaines à châssis tubulaire, toutes au même V8, sur
circuits routiers ; **un seul règlement, saison actuelle**, rangé en
Tourisme parce que la série court sur les mêmes circuits que les berlines.

| Règle | Solution |
| --- | --- |
| Barème jusqu'au 24e (30-27-25-23-21-20, puis un de moins par place) | réglage Pit Box (§4) |
| Points aux trois premiers de la qualification (3-2-1) | réglage Pit Box : barème de qualification (§12.2) |
| Un point pour avoir mené un tour | réglage Pit Box (§4.2) |
| Classement Pro/Am sur les 9 meilleurs résultats de 12 | réglage Pit Box : catégorie et résultats retenus par classement (§4.1) |
| Départ lancé | app Pit Box (§6.3) |
| Qualification en deux groupes | ignoré : une seule séance |
| Voiture de sécurité | app Pit Box (§6.4) |

**Valeurs non sourcées, gardées les plus probables, et la fiche le dit** :
le point du tour mené, les 12 manches sur lesquelles se comptent les 9
meilleurs résultats, et le bas du barème. Les voitures conseillées : la
famille *muscle*, qui porte le tag *trans am* (`TAXO§`), et par leur nom les
TA2 de VRC, avec un lien vers leur boutique.

## 14. La discipline Formules de promotion

Les monoplaces des échelons sous le Grand Prix. **Un règlement par format** :
les quatre échelons actuels, puis l'historique, **un règlement par période
de règlement** — à l'intérieur d'une période, seul le calendrier change. Les
noms sont neutres : l'échelon et la période, jamais le nom d'une série ni
d'une marque.

| Règlement | Barème (course principale / sprint) | En plus | Week-end conseillé |
| --- | --- | --- | --- |
| Formule 2 | 25-18-15-12-10-8-6-4-2-1 / 10-8-6-5-4-3-2-1 | pole 2, en principale ; meilleur tour 1 par course, dans les 10 ; deux gommes sèches en principale | le sprint sur les 10 premiers de la qualification inversés, puis la principale sur la qualification |
| Formule 3 | 25-18-15-12-10-8-6-4-2-1 / 10-9-8-7-6-5-4-3-2-1 | pole 2, en principale ; meilleur tour 1 par course, dans les 10 | le même, sur les 12 premiers |
| Formule régionale | 25-18-15-12-10-8-6-4-2-1 à chaque course | débutants à part | deux qualifications en deux groupes, deux ou trois courses (§14.3) |
| Formule 4 | 25-18-15-12-10-8-6-4-2-1 à chaque course (non sourcé) | débutants à part | trois courses : sur la qualification, sur les 10 premiers de la course 1 inversés (non sourcé), sur le deuxième meilleur tour (§14.3) |
| Formule 2 — 2005 | 10-8-6-5-4-3-2-1 / 6-5-4-3-2-1 | pole 2 ; meilleur tour 2 par course, à 90 % des tours ; arrêt obligatoire en principale, deux pneus | la principale sur la qualification, le sprint sur ses 8 premiers inversés |
| Formule 2 — 2006–2011 | 10-8-6-5-4-3-2-1 / 6-5-4-3-2-1 | pole 2 ; meilleur tour 1 par course, à 90 % des tours ; arrêt obligatoire en principale, deux pneus | le même |
| Formule 2 — 2012–2014, 2015–2016 | 25-18-15-12-10-8-6-4-2-1 / 15-12-10-8-6-4-2-1 | pole 4 ; meilleur tour 2 par course, dans les 10 ; deux gommes sèches en principale | le même |
| Formule 2 — 2017–2020 | celui de 2012–2016 (à confirmer) | celui de 2012–2016 | le même |
| Formule 3 — 2016–2018 | 25-18-15-12-10-8-6-4-2-1 / 15-12-10-8-6-4-2-1 | pole 4 ; meilleur tour 2 par course, dans les 10 | course 1 sur la qualification, course 2 sur ses 8 premiers inversés |
| Formule 3 — 2021 | courses 1 et 2 : 15-12-10-8-6-5-4-3-2-1 ; course 3 : 25-18-15-12-10-8-6-4-2-1 | pole 4 en course 3 (non sourcé) ; meilleur tour 2 par course, dans les 10 | course 1 sur les 12 premiers de la qualification inversés, course 2 sur les 12 premiers de la course 1 inversés, course 3 sur la qualification |

**Une valeur non sourcée garde la plus probable, et la fiche le dit** : le
barème et la grille de la course 2 de la Formule 4, les règles de 2017–2020
reprises de 2012–2016, la pole de la Formule 3 de 2021, les bonus de la
Formule régionale en 2026 (aucun, comme en 2025). De 2008 à 2011, le meilleur
tour demandait aussi une arrivée dans les 10 : la période ne garde que les
90 % des tours, et la fiche le dit.

**Les débutants** ont leur propre classement en Formule régionale et en
Formule 4 : une catégorie par engagé (§4.4), sur le modèle des indépendants du
Super Tourisme, avec sa plage de niveau d'IA. Aucune couverture chauffante dans
ces échelons.

**Les voitures conseillées** : la famille *openwheel* (`TAXO§`), et par leur
nom les monoplaces de Race Sim Studio de chaque échelon et de chaque époque,
avec un lien vers leur boutique ; en Formule 4, aussi la Tatuus livrée avec le
jeu, plus ancienne. Aucune voiture de l'échelon régional n'existe encore : le
règlement n'en conseille aucune.

Plus tard, sans voiture pour eux aujourd'hui : la Formule 3000 (1985–2004),
les Formule 3 nationales et européennes d'avant 2016, le championnat féminin,
les championnats hors d'Europe.

### 14.1 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Grille sur les N premiers de la qualification, inversés | F2, F3, régionale à trois courses, F3 2021 | réglage Pit Box (§14.2) |
| Grille sur les N premiers de la course précédente, inversés | historiques, F4, F3 2021 | réglage Pit Box (`CHAMP§8.1`) |
| Pole et meilleur tour, course par course | tous sauf régionale et F4 | réglage Pit Box (§14.2) |
| Meilleur tour dans les 10 | F2, F3, 2012–2021 | réglage Pit Box (§4.2) |
| Meilleur tour à 90 % des tours du vainqueur | 2005–2011 | réglage Pit Box (§14.2) |
| Deux gommes sèches dans la course principale | F2, 2012–2020 | app Pit Box, comme en Grand Prix (§6) |
| Arrêt obligatoire pour changer deux pneus | 2005–2011 | app Pit Box (§6.1) |
| Qualification en deux groupes | régionale | réglage Pit Box (§14.3) |
| Une qualification par course | régionale | réglage Pit Box : « résultat de la séance X » (`CHAMP§8.1`) |
| Grille au deuxième meilleur tour de qualification | F4 | réglage Pit Box (§14.3) |
| Manches qualificatives et finale, pour un plateau trop nombreux | F4 | réglage Pit Box (§14.4) |
| Classement des débutants | régionale, F4 | réglage Pit Box : les catégories (§4.4) |
| Points doublés à une manche | au choix de la manche | réglage Pit Box (§14.2) |
| Voiture de sécurité | tous | app Pit Box (§6.4) |
| Voiture de sécurité virtuelle | F2 2015–, F3 2016–2018, 2021 et actuelle | app Pit Box (§6.4) |

Les limites de piste, le faux départ et la vitesse dans la voie des stands
sont arbitrés comme ailleurs (§6). L'arrêt obligatoire et les deux gommes
sèches ne valent que dans une course principale, jamais dans un sprint.

### 14.2 Ce que le modèle ajoute

**Les N premiers d'une séance, inversés** : la grille prend les N premiers
d'une séance antérieure de la manche, nommée par son rang — une qualification
comme une course —, inversés, le reste derrière dans l'ordre de cette séance.
Ajouter, déplacer ou retirer une séance laisse la règle sur la sienne ; sa
séance retirée, la course reprend la règle de la saison.

**Les bonus course par course** : la pole et le meilleur tour de chaque course
d'une manche, dans l'ordre des courses, à la place de la pole et du meilleur
tour du règlement ; une course au-delà de la liste n'en donne aucun. La pole
d'une course va au premier de la dernière qualification courue avant elle. Le
meilleur tour se compte en sprint comme en course principale.

**Le meilleur tour sous condition** : dans les N premiers (§4.2), ou après
une part des tours du vainqueur (90 % de 2005 à 2011). Un pilote qui ne la
remplit pas ne le prend pas, et personne ne le prend à sa place.

**Le multiplicateur d'une manche** : une manche peut compter les points de
ses courses plusieurs fois (×2 pour des points doublés), ou moins (×0,5). Il
passe, pour elle, devant celui de son épreuve et le facteur de dernière
manche du règlement (§4.2) ; sans lui, la manche suit le règlement.

### 14.3 Les qualifications

**Une qualification en groupes** : AC ne fait rouler qu'une séance pour tous.
Toutes les voitures roulent donc ensemble, et Pit Box classe la séance en
groupes : les engagés y sont répartis un sur deux d'après le classement avant
la manche (à défaut, l'ordre des engagés), les mêmes groupes pour toutes les
séances du week-end ; la grille prend chaque groupe à tour de rôle, le premier
du groupe le plus rapide en pole. Cette grille-là, c'est toujours Pit Box qui
la construit. C'est la seule qualification en groupes : le championnat allemand de 1996
(§13.3) peut s'en servir.

**Une qualification par course** : chaque course part sur « le résultat de la
séance X » (`CHAMP§8.1`), en Formule régionale la première qualification pour
la course 1, la seconde pour la dernière.

**Le deuxième meilleur tour** : la grille suit le deuxième meilleur tour valide
de chaque voiture dans la dernière qualification ; une voiture qui n'en a pas
part derrière. La règle des 107 % s'y applique comme à une qualification.

### 14.4 Les manches qualificatives et la finale

Pour un plateau trop nombreux pour une seule grille. **Chaque manche fait
rouler son groupe** : les engagés répartis un sur deux d'après la dernière
qualification de la manche (à défaut, le classement), les autres ne sont pas
envoyés au jeu. **La finale prend les meilleurs** : le premier de chaque
manche, puis le deuxième de chaque manche, et ainsi de suite jusqu'au nombre
de qualifiés. **Toutes les courses marquent.** Le karting y ajoute la rencontre des groupes, un barème
propre aux manches, les super manches, les préfinales et le repêchage (§18).

**Une manche qui n'est pas celle du joueur est tirée** (§18.4), comme une
finale qu'il n'a pas atteinte. S'il la court quand même — en la relançant —,
le jeu a besoin de sa voiture : il part en dernière position et sa course ne
compte pas, son résultat n'est pas gardé et les voitures derrière lui
remontent d'une place.

## 15. La discipline Monoplaces américaines

Les monoplaces du championnat américain : circuits routiers, circuits
urbains et ovales sur un même calendrier, départ lancé. **Deux règlements**,
saison actuelle, **et la saison 2021** (§15.2) :

| Règlement | Ce qui le distingue |
| --- | --- |
| Monoplaces américaines — saison | une course par manche ; tous les partants marquent ; pole, tour mené et plus de tours menés ; l'épreuve de 805 km au choix d'une manche |
| Monoplaces américaines — 500 miles | la seule course de 805 km, sa qualification qui marque à chaque place jusqu'au 12e |

**Tous les partants marquent** : 50-40-35-32-30-28-26-24-22-20, puis un de
moins par place jusqu'à 5 au 25e, et chaque place suivante marque encore 5
(§4.2). Personne ne repart sans rien : chaque place se défend jusqu'au bout.
En plus : 1 point pour la pole, 1 à chaque pilote qui a mené un tour, 2 de
plus à celui qui en a mené le plus.

**Les voitures conseillées** : la famille *openwheel* (`TAXO§`), et par leur
nom les monoplaces américaines de Race Sim Studio (version routière, et
version ovale pour Indianapolis), avec un lien vers leur boutique.

### 15.1 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Tous les partants marquent, le dernier palier répété | les deux | réglage Pit Box (§4.2) |
| Pole, tour mené, plus de tours menés | saison (pole), les deux (tours menés) | réglage Pit Box (§4, §10.2) |
| Points de qualification d'Indianapolis, 12 à 1 | les deux (l'épreuve de 805 km en saison) | réglage Pit Box : barème de qualification, de l'épreuve ou du règlement (§4.5, §15.2) |
| Départ lancé | les deux | app Pit Box (§6.3) |
| Deux gommes sèches en course | saison | app Pit Box, comme en Grand Prix (§6) |
| Qualification d'Indianapolis sur la moyenne de quatre tours | 500 miles | ignoré : une qualification ordinaire, et la fiche le dit |
| Push-to-pass | saison | ignoré, et la fiche le dit |
| Voiture de sécurité | les deux | app Pit Box (§6.4) |

Le faux départ et la vitesse dans la voie des stands sont arbitrés comme
ailleurs (§6), les limites de piste en saison seulement : un ovale n'en a
pas.

### 15.2 Les 500 miles

**Depuis 2023, les 500 miles comptent double par leur qualification, pas par
leur course** : la course marque le barème ordinaire, et la
qualification donne 12 points au plus rapide, un de moins par place jusqu'au
12e, sans point de pole ce jour-là. Dans la saison, c'est l'épreuve de
805 km d'une manche (§4.5) ; seule, c'est le barème de
qualification du règlement.

**En 2021 (« Monoplaces américaines — 2021 ») c'était l'inverse**, de 2014 à
2022 : la course marque le double — 100 au vainqueur, 80, 70, 64, 60…
jusqu'à 10 au 25e et au-delà —, **sans doubler les points de tours menés**
(vérifié sur les totaux de la saison), et la qualification ne marque que pour
les neuf de la Fast Nine, 9 au plus rapide jusqu'à 1 au neuvième, à la place
du point de pole. L'épreuve porte son barème (`points`, pas un coefficient,
qui doublerait aussi les bonus). La saison 2021 hérite du reste de la saison
(§15) et livre sa saison réelle (`CHAMP§7`) : les 16 courses courues
(Toronto est annulée), les deux doubles manches de Texas et de Detroit en
deux manches chacune, la longueur programmée de chaque course en km, 805 km
pour Indianapolis, qui lui donne son épreuve. À Texas, sans qualification,
pas de point de pole. Le week-end est la qualification et la course, sans
durée ni séances libres (non sourcées) ; le plateau, les 25 voitures qui ont
pris le départ de la moitié des courses au moins, en écuries de deux
voitures (la taille la plus fréquente) et le reste en indépendantes.

## 16. La discipline Stock-car

**Les courses américaines sur ovale**, pas le stock-car français où l'on se
percute : des voitures à l'allure de berlines de série, des pelotons de 40,
des courses longues, un départ lancé ; le contact s'y paie. **L'ovale court (les Legends),
puis un règlement par période** du championnat américain de 1975 à 2026 : le
barème et la phase finale changent d'une période à l'autre, pas d'une saison
à l'autre. Les noms sont neutres (« Stock-car — 2017–2025 », « Stock-car — ovale
court ») : aucune marque, aucun nom de série (§2), pas plus qu'en monoplaces
américaines (« Monoplaces américaines — saison », « — 500 miles ») ni pour les
muscle cars.

| Règlement | Barème | En plus | Phase finale (§4.9) |
| --- | --- | --- | --- |
| Ovale court | 20-15-12-10-8-6-4-3-2-1 à chaque course (non sourcé) | débutants en fond de grille | — |
| 1975–2003 | 175 au premier, puis -5, -4, -3 par place jusqu'à 34 au 43e, répété | tour mené 5, plus de tours menés 5 | — |
| 2004–2006 | celui de 1975–2003 | victoire 5 | 10 qualifiés et ceux à moins de 400 points, sur 10 courses ; recalés à 5 000 plus 50, 45… 5 selon la place (2005 et 2006 supposés comme 2004) |
| 2007–2010 | le même | victoire 10 | 12 qualifiés, recalés à 5 000 plus 10 par victoire |
| 2011–2013 | la taille du plateau : 43 au premier sur un plateau plein, un de moins par place | victoire 3, tour mené 1, plus de tours menés 1 | 10 qualifiés et 2 jokers (11e à 20e), recalés à 2 000 plus 3 par victoire |
| 2014–2016 | le même | les mêmes | 16 qualifiés, vainqueurs d'abord ; éliminations toutes les trois courses à 12, 8, 4 (recalés à 3 000, 4 000, 5 000), une victoire qualifie pour la partie suivante ; finale |
| 2017–2025 | 40-35-34… jusqu'à 1 au 36e, répété | étapes à 30 % et 60 %, 10 à 1 (§4.8) | comme 2014–2016, recalage à 2 000 plus 5 par victoire, 1 par étape gagnée et 15-10-8…1 selon la place, repris à chaque partie sauf la finale |
| 2026 | 55 au premier, puis 35-34… | étapes | 16 qualifiés aux points, sans élimination, recalés à 2 000 plus 100-75-65-60-55…5 selon la place (source de presse, à confirmer) |

**Une saison réelle compte 36 manches**, dont 26 de saison régulière ; un
calendrier plus court garde la même part (§4.9). Les longueurs de course
conseillées sont une référence (640 km), pas celles de chaque épreuve.

**La saison 2021** (« Stock-car — 2021 ») hérite de 2017–2025 sans rien y
changer, barème, étapes et phase finale compris, et livre sa saison réelle
(`CHAMP§7`) : les 36 courses qui marquent, 26 de saison régulière. Chaque
manche porte son layout (un seul mot : *Oval*, *Road*, *Roval*, *Dirt* — à
Daytona, Charlotte et Bristol qui en ont deux dans l'année) et **la longueur
programmée de sa course**, en km (miles ou tours programmés, convertis), pas
la distance courue : une course écourtée par la pluie ou prolongée garde la
sienne. Le week-end est la seule course : huit courses sur 36 avaient essais
et qualification, les autres étaient des programmes d'une journée dont la
grille se règle par une formule de compétition, que Pit Box ne reproduit
pas ; aucune durée de séance n'est donnée par la source. Le plateau compte
les voitures qui ont pris le départ de la moitié des courses au moins (38) :
des écuries de deux voitures, la taille la plus fréquente, et les autres en
indépendantes, quelle que soit leur écurie réelle. Les étapes de la vraie
saison tombent à des tours fixés circuit par circuit ; Pit Box les met à
30 % et 60 %, comme en 2017–2025.

**Les voitures conseillées** : la famille *stockcar* (`TAXO§`), et par leur
nom la voiture de stock-car de Race Sim Studio pour les périodes de 2011 à 2025,
et la Legends Car pour l'ovale court. Une période sans voiture dans la
bibliothèque reste un règlement normal.

### 16.1 L'ovale court

Des petites voitures aux formes des coupés américains des années 1930 et
1940, à moteur de moto, sur ovale court. **Chaque manifestation : deux
manches puis une finale**, toutes trois des courses qui marquent le même
barème. La première manche part sur une **grille tirée au sort**, la seconde
sur **la grille de la première, inversée**, et la finale dans **l'ordre
inverse des points marqués dans les manches** — le mieux placé part
derrière, pour que les plus rapides aient à remonter ; à égalité, l'ordre
du classement est lui aussi inversé.

**Les débutants partent en fond de grille**, quelle que soit la règle de
grille, dans l'ordre que celle-ci leur donne. La vraie règle ne les y tient
que leurs six premières courses ; Pit Box les y tient tant qu'ils sont
débutants, et le joueur change la catégorie quand il le veut. Le barème et le
niveau des IA débutantes ne sont pas sourcés : valeurs les plus probables,
et la fiche le dit.

### 16.2 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Tous les partants marquent : barème long répété, ou taille du plateau | périodes | réglage Pit Box (§4.2) |
| Bonus de victoire | 2004–2016 | réglage Pit Box (§4.2) |
| Tour mené, plus de tours menés | 1975–2016 | réglage Pit Box (§4.2, §10.2) |
| Étapes et leur neutralisation | 2017–2026 | réglage Pit Box (§4.8) et app Pit Box (§6.4) |
| Phase finale : qualification, recalage, éliminations, finale | 2004–2026 | réglage Pit Box (§4.9) |
| Grille tirée au sort, grille d'une manche inversée, inverse des points | ovale court | réglage Pit Box (`CHAMP§8.1`, §16.1) |
| Débutants en fond de grille | ovale court | réglage Pit Box (§16.1) |
| Départ lancé | tous | app Pit Box (§6.3) |
| Voiture de sécurité après un incident | périodes | app Pit Box (§6.4) |

Le faux départ et la vitesse dans la voie des stands sont arbitrés comme
ailleurs (§6) ; les limites de piste ne le sont pas, un ovale n'en a pas.

## 17. La discipline Sport-prototypes historiques

Le championnat du monde d'avant le Groupe C (1962–1981), et la série
nord-américaine des biplaces sans limite de cylindrée (1966–1974). Le Groupe
C (1982–1992) reste dans les Prototypes d'endurance (§12). **Un règlement par
période de règlement**, comme les Formules de promotion historiques : à
l'intérieur d'une période, seul le calendrier change.

**Le titre mondial était celui des marques**, pas des pilotes : c'est le
classement officiel de ces règlements, et Pit Box affiche à côté un
classement des pilotes, marqué « non officiel » (§17.2).

| Règlement | Classes | Barème | Résultats retenus | Départ |
| --- | --- | --- | --- | --- |
| GT par cylindrée 1962–1965 | GT en trois divisions (1,3 L, 2 L, au-delà), sans général | 9-6-4-3-2-1 par division, multiplié selon la longueur : 500 km ×1,3, 1 000 km ×1,6, 24 heures ×2 | 6 sur 16 (1964) | arrêté (en épi) |
| Prototypes par cylindrée 1966–1967 | prototypes jusqu'à 2 L et au-delà, voitures de sport en trois divisions, sans général | 9-6-4-3-2-1 par division | 5 sur 8 (1967) | arrêté (en épi) |
| Prototypes de 3 litres 1968–1969 | prototypes 3 L, sport 5 L, GT ; général, et la coupe des GT | 9-6-4-3-2-1 ; une course de 500 km à moitié | 5 sur 10 | arrêté (en épi) |
| Sport 5 litres 1970–1971 | prototypes 3 L, sport 5 L, GT ; général, et la coupe des GT | 9-6-4-3-2-1 | 7 sur 10 (1970) | arrêté |
| Sport 3 litres 1972–1975 | sport 3 L, GT ; général, et le trophée des GT | 20-15-12-10-8-6-4-3-2-1 | 7 sur 10 (1973) | lancé |
| Silhouettes 1976–1981 | Groupe 5 en deux divisions (2 L, au-delà) ; général et chaque division | 20-15-12-10-8-6-4-3-2-1 | 8 sur 11 (1980) | lancé |
| Groupe 7 nord-américain 1966–1974 | une seule ; titre des pilotes | 20-15-12-10-8-6-4-3-2-1 | tous | lancé |

**Le départ de chaque période est celui des 24 heures**, seule course dont
les sources le disent : le départ en épi jusqu'en 1969, couru arrêté ; arrêté
en 1970, que la période 1970–1971 garde ; lancé à partir de 1971. Le départ
de la série nord-américaine n'est pas sourcé : lancé, comme les courses
américaines de voitures de sport, et la fiche le dit.

**Une valeur qui varie d'une saison à l'autre de la période prend celle
d'une saison nommée, et la fiche le dit** : les résultats retenus, le
coefficient de 1962–1965 (sourcé pour 1964, où il était fixé course par
course), le barème nord-américain (sourcé pour 1971–1973, le même pour toute
la période, alors que 1966 et 1967 donnaient 9-6-4-3-2-1). Les équipages
vont d'un à trois pilotes, comme en Groupe C ; un seul en série
nord-américaine.

**Les divisions de cylindrée sont des classes** (§4.4), chacune avec ses
classements, des marques comme des pilotes. Aucun tag ne dit la cylindrée
d'une voiture : la saison donne sa division à chaque engagé.

**Les voitures conseillées**, livrées par le jeu et vérifiées dans leurs
fichiers : la Ferrari 250 GTO (1962–1965) ; la 330 P4 (1966–1967) ; la
Porsche 908 LH et la Ford GT40 (1968–1969 — la GT40 livrée est le châssis
vainqueur au Mans en 1968 et 1969, une voiture de sport de 5 litres) ; la
917 K (1970–1971) ; la 935/78 (1976–1981) ; la 917/30 (série
nord-américaine). La période 1972–1975 n'en a aucune : un règlement comme
les autres.

Plus tard dans la discipline : les années 1953–1961, l'Interserie
européenne, les autres années de la série nord-américaine à sourcer.

### 17.1 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Titre des marques, à leur meilleure voiture | tous sauf la série nord-américaine | réglage Pit Box (§17.2) |
| Classement des pilotes non officiel | les mêmes | réglage Pit Box (§17.2) |
| Résultats retenus au classement des marques | les mêmes | réglage Pit Box (§4.1) |
| Points par division de cylindrée | 1962–1967, 1976–1981 | réglage Pit Box : les classes (§4.4) |
| Coupe ou trophée des GT, classé à part | 1968–1975 | réglage Pit Box : un classement pour certaines classes (§12.2) |
| Coefficient selon la longueur de la course | 1962–1965 | réglage Pit Box : multiplicateur de l'épreuve, ou de la manche (§4.2) |
| Demi-points pour une course trop courte | 1968–1969 | réglage Pit Box : l'épreuve de 500 km à ×0,5 (§4.2) |
| Demi-points pour une course arrêtée avant la mi-distance | 1976–1981 | réglage de la manche, à poser soi-même : ×0,5 (§4.2) |
| Courses de côte | 1962–1967 | ignoré, et la fiche le dit |
| Départ en épi, pilotes courant vers leur voiture | 1962–1969 | approximation : départ arrêté |
| Départ lancé | 1972–1981, série nord-américaine | app Pit Box (§6.3) |

Les limites de piste et le faux départ sont arbitrés comme ailleurs (§6).

### 17.2 Le titre des marques

**Seule la voiture la mieux placée de chaque marque marque, à sa place** ;
les voitures suivantes de la même marque ne libèrent pas la leur, et la
voiture suivante d'une autre marque garde son rang (1970 : un quadruplé
laisse à la marque suivante la cinquième place et ses 2 points). **C'est la
règle des écuries « meilleure voiture » du Grand Prix 1958–1978 et des
constructeurs du championnat allemand** (§4.2), pas une variante : dans les
trois cas, chaque voiture marque à sa place dans l'arrivée, et la marque ne
retient que la meilleure. Une marque est l'écurie de l'engagé.

Ce qui change, quand le règlement dit que **le titre est celui des marques
seul** :

- le classement des marques est le classement officiel, et il **retient les
  résultats** comme celui des pilotes (§4.1) ;
- le classement des pilotes reste calculé, au même barème, et l'écran le
  marque **non officiel** ;
- chaque division a son classement des marques, comme celui de ses pilotes.

## 18. La discipline Karting

**On ne court pas une course : on se qualifie de séance en séance jusqu'à
la finale.** Une qualification, des manches qualificatives où les groupes se
rencontrent, un classement intermédiaire qui donne la grille suivante, puis
la finale. **Deux formats, trois règlements**, aux noms neutres — la
catégorie de moteur, jamais le nom d'un championnat ni d'une marque :

| Règlement | Format | Départ | Barème du championnat |
| --- | --- | --- | --- |
| Karting international, OK et Junior | international : six manches, deux super manches, la finale | lancé | chaque classement intermédiaire 25-22-19-17-15-13-11-9-7-6-5-4-3-2-1 ; la finale 50-44-38-34-30-26-22-18-14-10-8-6-4-2-1, et 1 au meilleur tour |
| Karting international, KZ | le même | arrêté | le même |
| Karting monotype | monotype : trois manches, deux préfinales, un repêchage, la finale | lancé | le classement après les manches, chaque préfinale et la finale : 55-52-50-49-48-47-46-45-44-43, puis un de moins par place, 1 à partir de la 53e |

**Le départ est celui de la catégorie** : lancé pour les karts à prise
directe (OK, Junior, monotype), arrêté pour les karts à boîte (KZ). Le
départ étant une règle du règlement, l'international en fait deux, au même
barème.

**Le plateau d'AC est celui des stands du circuit**, quand un plateau réel
de karting dépasse la centaine. Pit Box garde le format, réduit : quatre
groupes et 24 qualifiés en international (au lieu de groupes de 18 au plus
et 36 en finale), 10 qualifiés par préfinale et 4 au repêchage en monotype
(au lieu de 15 et 6). Le joueur règle ces nombres manche par manche
(`CHAMP§8.1`). **Les longueurs sont en tours**, pour une piste d'environ
1,2 km : 12 tours en manche, 15 en super manche et en préfinale, 10 au
repêchage, 20 en finale.

**Une valeur non sourcée garde la plus probable, et la fiche le dit** : la
réduction du plateau, les longueurs en tours, le classement d'une voiture
absente d'une manche (§18.2). Ce que les sources donnent et que Pit Box ne
garde pas, la fiche le dit aussi : la limite des 102 % en qualification,
les 80 % de résultats retenus (tous le sont).

**Les voitures conseillées** : la famille *kart* (`TAXO§`).

### 18.1 Les formats

**Les groupes se rencontrent une fois chacun.** Les engagés sont répartis
en groupes d'après la qualification, une place sur N (en international, les
1er, 5e, 9e… dans le groupe A, les 2e, 6e, 10e… dans le B), et chaque manche
fait rouler deux groupes ensemble, sur la qualification : quatre groupes
donnent six manches (A-B, C-D, A-C, B-D, A-D, B-C), trois en donnent trois.
C'est la manche de groupes de la Formule 4 (§14.4), à laquelle s'ajoute le
second groupe.

| Format | Samedi | Dimanche |
| --- | --- | --- |
| International | essais, qualification (vendredi) ; les six manches | super manche A, super manche B, la finale |
| Monotype | essais, qualification (vendredi) ; les trois manches | préfinale A, préfinale B, le repêchage, la finale |

### 18.2 Le classement intermédiaire et les points

**Les manches ont leur propre barème**, qui ne compte pas au championnat :
il fait le classement intermédiaire.

- **International** : 50-44-41-38-36-34-32-30-28-27… jusqu'à 1 à la 36e
  place, le plus de points devant. Les deux super manches se partagent le
  classement à tour de rôle (le 1er en A, le 2e en B, le 3e en A…) et
  marquent 90-80-72-66-60-54-50-46-42-38-34-32-30-28-26-24-22-20-18-17…
  jusqu'à 1 à la 36e, ajoutés aux points des manches : c'est le classement
  final, la grille de la finale.
- **Monotype** : des points de pénalité, 0-2-3-4… jusqu'à 36, le moins de
  points devant.

**À égalité, la qualification départage.** Une voiture absente d'une manche
où elle devait rouler prend les points de la place après le dernier (les
sources lui donnent le dernier moins un, ou moins cinq si elle est
disqualifiée).

**Chaque classement intermédiaire marque au championnat**, une fois que
toutes ses courses ont roulé : celui des manches, et en international celui
des super manches. Ses points s'ajoutent à la dernière course de l'étape de
chaque voiture — une voiture qui n'en a couru aucune n'en reçoit pas ; les manches, les super manches et le repêchage ne marquent
rien d'autre. En monotype, chaque préfinale marque à sa place, au barème du
championnat, comme la finale.

### 18.3 Les préfinales, le repêchage et la finale

**Deux préfinales se partagent le classement** à tour de rôle, comme les
super manches. **Le repêchage** fait rouler ceux que les préfinales
n'envoient pas en finale. **La finale alterne les préfinales** : le 1er de
la A en pole, le 1er de la B deuxième, le 2e de la A troisième… jusqu'au
nombre de qualifiés de chacune, puis les premiers du repêchage derrière.

Sans préfinales, une finale prend aussi les premiers d'un repêchage derrière
ses qualifiés, sur le classement des manches.

### 18.4 Les courses sans le joueur

**Pit Box ne lance que les courses du joueur, avec les seuls pilotes de sa
manche.** Une manche de deux autres groupes, une finale qu'il n'a pas
atteinte, un repêchage dont il est dispensé sont **tirés aussitôt** : dès
que leur grille est connue — après la qualification, puis après chaque
course du joueur —, jusqu'à la prochaine course qu'il court. Leur résultat
porte la marque « simulé » et s'affiche dans la manche (`CHAMP§14.4ter`).

**Le tirage** est celui d'une course simulée (`CHAMP§14.4ter`), depuis la
grille de la manche :

- **le rythme** de chaque voiture est son meilleur tour en qualification ;
  sans temps, son niveau d'IA, à 0,25 % du meilleur par niveau sous 100 ;
- **une dispersion** tirée par voiture autour de ce rythme (0,4 %), et un
  coût par place de grille au départ ;
- **une probabilité d'abandon** selon la saison du règlement (7 % pour une
  saison actuelle, 10 % sans saison), à un tour tiré au hasard ;
- **la graine** dérive de celle de la manche et du rang de la course : à
  graine égale, le même résultat.

**Une qualification recourue tire à nouveau** les courses qui en dépendent ;
une course qui devient celle du joueur perd son résultat tiré et attend
d'être courue. Une course courue en jeu n'est jamais retirée, même si sa
grille ne serait plus la même. Un échec du tirage n'empêche pas
l'enregistrement du résultat du joueur.

### 18.5 Les règles et leurs solutions

| Règle | Règlements | Solution |
| --- | --- | --- |
| Groupes qui se rencontrent une fois chacun | tous | réglage Pit Box (§18.1) |
| Barème des manches, classement intermédiaire | tous | réglage Pit Box (§18.2) |
| Points de pénalité, le moins devant | monotype | réglage Pit Box (§18.2) |
| Super manches pour les meilleurs, points ajoutés | international | réglage Pit Box (§18.2) |
| Préfinales alternées, repêchage | monotype | réglage Pit Box (§18.3) |
| Points de chaque classement intermédiaire | tous | réglage Pit Box (§18.2) |
| Courses sans le joueur | tous | tirées par Pit Box (§18.4) |
| Départ lancé | OK et Junior, monotype | app Pit Box (§6.3) |
| Limite des 102 % en qualification | international | ignoré, et la fiche le dit |
| Résultats retenus (80 %) | international | ignoré : tous comptent |

Le faux départ est arbitré comme ailleurs (§6).

## 19. Hors v1

Qualification éliminatoire des prototypes (Hyperpole) ; pneus de départ des qualifiés ; changement réel de pilote humain en course (plusieurs
joueurs au même volant ; en qualification, chacun roule sa séance, §11.3) ;
règles de course en session isolée (un choix « Règles de course » limité à la
partie sportive, sans points) ; la radio de l'équipe à la voix (DISC§6.5), par
un outil comme Crew Chief, quand la fenêtre radio dit déjà ses messages. Ce
qui reste à faire vit dans `CHANTIERS.md`.
