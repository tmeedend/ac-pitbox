# Championnats

Créer une saison, la courir manche après manche, en tenir le classement. Lire
celles que la communauté publie au format de Content Manager. Étiquette des
renvois : `CHAMP§`.

Ce document décrit le modèle et les écrans. La météo est au `METEO§`, dont ce
document est le principal consommateur après l'écran de session ; les résultats
de session au `RESULTAT§` ; l'export au `EXPORT§`.

## 1. Le principe

- **Un championnat est une entité de la bibliothèque**, pas un fichier. Il vit
  en base avec le reste, son classement se recalcule après chaque manche, et il
  s'exporte par l'archive `.pitbox` (§12).
- **Pit Box étend le format de CM au lieu de le recopier.** Les `.champ` publiés
  sur les sites de mods sont lus (§11) ; rien n'est jamais réécrit vers ce
  format. L'interopérabilité est à sens unique, parce que Pit Box remplace CM.
- **Une manche est un événement**, un lieu et une date, pas un démarrage du jeu.
  Elle contient un ou plusieurs lancements. C'est la règle qui tient tout le
  reste : un week-end sprint est **une** manche, sinon le calendrier ment.
- **Chaque possibilité existe, repliée derrière un défaut sensé.** Le reproche
  fait à CM n'est pas d'offrir trop d'options, c'est de les offrir toutes au
  même niveau.

## 2. Les quatre niveaux

```
saison ─┬─ manche ─┬─ lancement ─┬─ session
        │          │             └─ session
        │          └─ lancement ─── session
        └─ manche ─── lancement ─┬─ session …
```

| Niveau | Porte | Visible |
| --- | --- | --- |
| **Saison** | le règlement, les engagés, les écuries, les défauts | l'écran du championnat |
| **Manche** | un circuit, une date, les surcharges | une carte du calendrier |
| **Lancement** | un démarrage du jeu, donc **un** plan météo (`METEO§1`) | un séparateur sur la frise |
| **Session** | essais, qualification, course ; durée, points | un segment de la frise |

Le lancement n'a pas d'écran à lui. Il se voit uniquement comme une rupture dans
la frise de la manche, à l'endroit où le jeu redémarre.

**Pourquoi ce niveau existe.** AC exécute les sessions d'un même `race.ini` dans
un seul processus, sous un seul contrôleur météo (`METEO§1`). Tout ce qui
demande deux contrôleurs — deux courses dans un week-end, une séance d'essais un
autre jour, samedi sec et dimanche pluvieux — demande deux démarrages. Le modèle
nomme donc cette unité au lieu de la subir.

**Découper est une option, jamais le défaut.** Un lancement unique laisse AC
construire la grille de la course depuis les qualifications et faire évoluer le
grip en continu. Dès qu'on découpe, Pit Box reprend les deux en main (§8.3). Au
moment du découpage, l'écran dit ce qu'on gagne et ce qu'on perd.

## 3. Les entités

Toutes en base (`overlay.sqlite`), toutes classées dans la table d'export dès
leur création (§12).

| Table | Contenu |
| --- | --- |
| `championship` | nom, description, auteur, image, état, règlement, défauts de saison |
| `championship_round` | rang, circuit + layout, date, surcharges, graine météo |
| `championship_launch` | rang dans la manche, référence de plan météo, conditions de départ |
| `championship_session` | rang dans le lancement, type, durée, ce qu'elle détermine |
| `championship_entry` | pilote, voiture, livrée, écurie, ballast, restrictor, niveau d'IA |
| `championship_result` | une session courue : position, tours, meilleur tour, abandon |
| `championship_penalty` | pilote, session, type, valeur, motif, source |
| `team` | entité de bibliothèque, pas de championnat (§4) |

**État d'un championnat** : `brouillon`, `actif`, `terminé`. Le brouillon n'est
pas un détail d'affichage : c'est ce qui permettra à un générateur externe de
proposer une saison à valider (§15), et il sert tout de suite à préparer une
saison sans la lancer.

**Clé de la manche** : le rang, pas le circuit. Deux manches sur le même circuit
dans une même saison sont normales (Red Bull Ring en F1 2020 ; les deux
Sachsenring de *Gems from the East*).

## 4. Les écuries

Une écurie est **une entité de bibliothèque**, au même rang que les marques, les
familles et les pays du `TAXO§` : un nom, une couleur, un logo optionnel. Elle
se réutilise d'une saison à l'autre. Elle n'appartient pas au championnat, qui
ne fait qu'y rattacher ses engagés.

### 4.1 Le classement par équipes

Somme des points de ses pilotes. Un barème propre est possible : certaines
séries ne comptent que les deux meilleurs résultats de l'écurie par manche. Par
défaut, tous comptent.

### 4.2 La hiérarchie de performance

C'est le vrai apport, et il vient d'une observation : **la communauté modélise
déjà la hiérarchie par ballast et restrictor, pas par le niveau d'IA.** Dans
*VRC Formula 1 2025 Season*, les vingt pilotes ont le même `aiAggression` (100),
aucun `aiLevel`, et un ballast qui va de 0 kg (Verstappen) à 78 kg (Bortoleto)
avec un restrictor de 0 à 5.

L'éditeur **Hiérarchie des écuries** reprend cette convention :

1. on ordonne les écuries de la plus forte à la plus faible ;
2. on fixe l'écart voulu entre la première et la dernière ;
3. Pit Box répartit ballast et restrictor sur les pilotes.

Les valeurs restent modifiables cellule par cellule : le bouton remplit, il ne
verrouille pas. Un pilote dont la valeur a été modifiée à la main est marqué, et
une nouvelle répartition demande confirmation avant de l'écraser.

## 5. Le calendrier

L'écran du championnat est **un calendrier de cartes**, une par manche, pas une
liste de lignes avec un panneau de réglages.

### 5.1 Ce qu'une carte montre

- le rang (`R5`) et le pays, quand l'index par pays le connaît (`INDEX§`) ;
- le nom du circuit et son layout, plus le nombre de tours ;
- la météo, en pictogramme ;
- l'état : `couru` avec la position et les points, `prochaine`, `à venir`, ou
  l'anomalie qui empêche de la courir ;
- le nombre de lancements, s'il y en a plus d'un.

Le pays absent ne laisse pas de case vide : la carte se referme dessus.

### 5.2 Les anomalies remontent

Une manche dont le circuit a été désinstallé, dont la voiture manque, ou dont le
plan météo ne tient pas (§13) porte sa marque **sur sa carte**, et l'entrée du
championnat dans le rail porte la marque de la première. On ne découvre pas au
lancement qu'une manche est impossible.

### 5.3 Réglages de saison, surcharges de manche

Les réglages communs — durées de session, règle de grille, plan météo, heure,
températures, état de piste, multiplicateur de temps — vivent au niveau de la
saison. Une manche les hérite et peut les surcharger.

**Un champ surchargé le dit.** Sous chaque valeur, une ligne en mono indique
`hérité de la saison` ou `surcharge`. Sans cela, personne ne sait d'où vient la
valeur qu'il lit — c'est précisément ce qui rend l'écran de CM illisible.

### 5.4 Pourquoi les surcharges comptent

Mesure faite sur les six championnats de référence (§11.1) : **les 55 manches
portent toutes `time: 46800` (13 h) et `temperature: 18.0`**, sans une seule
exception, et une seule manche sur 55 a une météo différente des autres. Des
auteurs qui ont saisi à la main vingt pilotes avec leur livrée et leur
nationalité n'ont jamais touché l'heure ni la température.

Ce n'est pas de la négligence, c'est le coût de l'opération : régler une manche
dans CM demande d'ouvrir un formulaire identique vingt-quatre fois. D'où le
modèle « saison + surcharge », et des motifs prêts à poser (`soirée`,
`matin`, `varier la météo sur la saison`) plutôt que vingt-quatre formulaires.

## 6. Les formats de week-end

Une manche contient des lancements ; un lancement contient des sessions
ordonnées. Chaque session porte :

| Champ | Valeurs |
| --- | --- |
| type | essais, qualification, qualification par sortie, course, course sprint |
| durée | minutes, ou tours pour une course |
| détermine | la grille de la session suivante, des points, rien |

### 6.1 Les modèles livrés

| Modèle | Lancements | Sessions |
| --- | --- | --- |
| Grand Prix | 1 | essais, qualification, course |
| Sprint | 2 | essais + qualification + sprint ; puis course |
| Course seule | 1 | course |
| Endurance | 1 | essais, qualification, course longue |
| Oval | 1 | essais, qualification par sortie, course |

On applique un modèle à toute la saison, puis on surcharge la manche qui diffère.

### 6.2 Deux courses dans un week-end

AC ne sait pas enchaîner deux courses dans un même démarrage. Un format à deux
courses est donc une manche à deux lancements, et chaque lancement est un
passage par le jeu, avec son écran de chargement et son retour au bureau. C'est
une limite du moteur, pas un choix de Pit Box, et l'écran le dit en toutes
lettres au moment où l'on ajoute la seconde course.

## 7. Les engagés

Une ligne par pilote : nom, voiture, livrée, écurie, ballast, restrictor, niveau
d'IA, agressivité, nationalité. Le joueur est une ligne comme les autres, marquée.

### 7.1 Générateur et liste coexistent

CM garde les deux : la liste matérialisée dans le `.champ`, et le générateur qui
l'a produite dans `raceGridData` (§11.3). Pit Box fait pareil, pour la même
raison : le générateur permet de **régénérer** la grille après avoir changé le
vivier, la liste permet de la corriger à la main sans perdre le générateur.

Modes de génération, repris de CM : voiture imposée, même marque et même classe,
même sous-classe, choix manuel d'un ensemble de voitures. Plus le nombre
d'adversaires, la position de départ du joueur, l'agressivité, le niveau d'IA
central et son écart.

Régénérer prévient avant d'écraser des lignes modifiées à la main.

### 7.2 Le vivier de noms

Les noms des adversaires viennent du vivier de Pit Box, avec les nationalités.
Un championnat importé garde les siens tels quels (§11.5).

## 8. La grille de départ

### 8.1 Les règles

Par session de course, une règle au choix :

- résultat de la qualification du même lancement ;
- classement du championnat ;
- inverse du classement ;
- inverse des N premiers de la course précédente — le format sprint ;
- ordre d'arrivée de la course précédente ;
- aléatoire ;
- grille fixe, saisie à la main.

Plus deux options transverses : n'inverser que pour la seconde course du
week-end, et reporter les pénalités de grille (§10.2).

### 8.2 Le défaut

« Résultat de la qualification ». C'est ce qu'AC fait tout seul, et c'est
gratuit.

### 8.3 Ce que coûte une grille calculée

Dès que la grille d'une session ne vient pas de la qualification du même
lancement, Pit Box doit la construire : lire le résultat précédent
(`RESULTAT§3`), ordonner les engagés, et écrire l'ordre dans la liste envoyée au
jeu. Le grip, lui, repart à neuf à chaque lancement, sauf à remonter sa valeur
de départ à la main.

C'est la raison pour laquelle le découpage reste une option : les deux services
qu'AC rend gratuitement en un lancement sont exactement ceux qu'il faut
réimplémenter dès qu'on en ajoute un second.

## 9. Le règlement

### 9.1 Une entité à part

**Le barème de points et les pénalités ne sont pas des champs du championnat,
c'est un « Règlement », entité réutilisable choisie à la création.** Sans cette
séparation, ajouter un jour les règles NASCAR demanderait de refaire l'éditeur.

Un règlement porte : le barème par position, les points de pole et de meilleur
tour, le nombre de résultats écartés en fin de saison, le barème des écuries, et
plus tard les règles d'arbitrage (§10.3).

Règlements livrés : *F1 moderne* (25-18-15-12-10-8-6-4-2-1), *Historique*
(9-6-4-3-2-1), *Points de participation*, *Sans points*.

### 9.2 Le barème n'est pas normalisé

Mesure sur les six championnats de référence : *Cam-Am 60s Special* a 22 entrées
dont 16 zéros ; *Gems from the East* a 6 entrées pour 20 engagés ; VRC en a 20
dont 10 zéros. Un barème plus court que la grille donne zéro aux suivants, un
barème plus long est sans effet.

**Ne rien déduire de la longueur, ne rien normaliser à l'enregistrement.** Un
barème lu est conservé tel quel ; l'écran affiche les positions qui marquent et
s'arrête là.

### 9.3 Les classements

Pilotes et écuries, recalculés après chaque session qui attribue des points.
Le classement n'est **jamais stocké** : il se calcule depuis les résultats et
les pénalités, comme le lien d'une session à son replay se calcule
(`RESULTAT§1`). Une pénalité ajoutée après coup change le classement sans qu'on
ait à rejouer quoi que ce soit.

Départage, dans l'ordre : nombre de victoires, puis de deuxièmes places, et
ainsi de suite ; puis meilleur résultat le plus récent.

## 10. L'arbitrage

AC n'offre presque rien en matière de règlement sportif. Le chantier se fait en
trois étages de coût très différent, et seul le premier est dans cette version.

### 10.1 Les trois étages

| Étage | Ce qu'il permet | Coût |
| --- | --- | --- |
| **Manuel** | ajouter une pénalité depuis l'écran de résultat | faible, marche pour toutes les disciplines |
| **Lu du jeu** | sanctionner ce que le fichier de résultat contient déjà (sorties de piste) | moyen, dépend de ce que `race_out.json` porte réellement |
| **App in-game** | juger un dépassement hors piste ou un contact en direct | élevé, chantier Lua |

### 10.2 La pénalité

```
pilote · session · type · valeur · motif · source
```

Types : temps ajouté, places reculées à l'arrivée, points retirés au
championnat, places de grille à la session suivante, disqualification.
Source : `manuel` ou `auto`.

Le modèle est posé dès maintenant, avec le seul étage manuel branché dessus,
pour que les deux autres s'y raccordent sans rien casser. Le motif est conservé
et s'affiche dans le classement sous la ligne du pilote.

### 10.3 Ce qui reste ouvert

Les règles diffèrent par discipline — ce qui est un dépassement illégal en F1 ne
l'est pas en NASCAR. Un règlement portera donc un jeu de règles d'arbitrage, et
c'est pour cela que le §9.1 en fait une entité. Rien n'est spécifié ici tant que
le contenu réel du fichier de résultat n'a pas été mesuré (`RESULTAT§`).

## 11. Lire un `.champ`

### 11.1 Le corpus de référence

Six championnats téléchargés, qui servent de corpus de test : les cinq de
*GPLmania Championships v1.3* (Rainmaker) et *VRC Formula 1 2025 Season*.
Ensemble : 55 manches, 121 engagés, quatre modes de génération de grille, deux
barèmes incompatibles, et au moins six pièges (§11.2 à §11.7).

### 11.2 Trois fichiers, deux vérités

Un championnat de CM est fait de trois fichiers de même radical :

| Fichier | Rôle |
| --- | --- |
| `<nom>.champ` | le fichier historique, celui que le jeu comprend |
| `<nom>.champ.json` | la surcouche de CM |
| `<nom>.champ.jpg` | l'image, recadrée par `previewCrop` |

Les deux premiers décrivent **tous les deux** les manches, dans deux conventions
différentes, et **ils se contredisent déjà dans le corpus** :

| Championnat | `.champ` | sidecar |
| --- | --- | --- |
| 1500cc era | `prince_george_circuit1965-dry` | `prince_george_circuit1965` |
| VRC | `monaco_2020` | `monaco_2020/monaco_f1_2022` |

**Le sidecar fait foi**, parce qu'il est plus riche (heure, température, météo
nommée) et que son séparateur de layout est sans ambiguïté. Les écarts sont
**signalés à l'import**, jamais résolus en silence.

### 11.3 Le séparateur de layout est ambigu

Le `.champ` sépare circuit et layout par un tiret : `watkins_f3ct-watkins_gp`.
Or les identifiants de circuits contiennent eux-mêmes des tirets —
`mt-tremblant_69-gp`. **Le découpage par la chaîne est donc impossible dans le
`.champ`.** Le sidecar utilise `/`, sans ambiguïté.

Règle : lire le sidecar ; résoudre contre la bibliothèque ; ne jamais découper
une chaîne du `.champ` pour en déduire un layout.

### 11.4 L'entier météo n'est pas portable

Relevé : `9` ↔ `sol_02_few_clouds`, `10` ↔ `sol_03_scattered_clouds`, `3` ↔
`3_clear`, `1` quand le sidecar n'a pas de clé, `-1` pour la valeur `*7`.

C'est un **index dans la liste des météos installées chez l'auteur**. Il ne
désigne rien chez un autre joueur. On lit la chaîne du sidecar et on ignore
l'entier (`METEO§7`).

Une manche sans clé `weather` dans le sidecar — fréquent dans VRC — prend le
défaut de la saison.

### 11.5 Les nationalités sont sales

Relevé dans le corpus : `USA`, `NZ`, `New Zealand`, `ita`, `SWE`, `FR`, `aus`,
`AUS`, `GER`, `BEL`, `SA`, `Scotland`, `Great Britain`. Plus des erreurs de
fond : Bruce McLaren est donné « France » dans le Can-Am, et « aus » ailleurs.

Règle : résoudre vers le pays de la bibliothèque pour afficher le drapeau,
**conserver la chaîne d'origine** dans l'entrée. Une résolution ratée laisse la
chaîne et pas de drapeau ; elle ne bloque rien.

### 11.6 `raceGridData` est du JSON dans une chaîne

Le champ est une chaîne qui contient elle-même un objet JSON, et il peut valoir
`null` (VRC, dont la grille a été saisie à la main). Il porte le générateur
décrit au §7.1.

### 11.7 Ce qu'on ne déduit pas

- `maxCars` n'est pas le nombre d'engagés : 24 pour 22 dans le Can-Am, 22 pour
  20 dans VRC. C'est une capacité, pas un effectif.
- Le `name` du `.champ` n'est pas le nom du fichier : le fichier
  `VRC Formula 1 2025 Season.champ` contient `"Formula 1 2025 Season"`.
  Le `name` fait foi.
- `timeMultiplier: 0` se lit comme **non renseigné** et non comme une horloge
  arrêtée (`METEO§4`). Les six le portent, comme ils portent tous 13 h et 18 °C.
- `difficulty` (`"Average"` partout) et `championshipRankingGoal` (5 pour
  GPLmania, 1 pour VRC) sont lus et conservés, sans effet sur le modèle.

### 11.8 Ce que l'import produit

Un championnat en **brouillon**, avec son rapport : les manches dont le circuit
manque, les voitures absentes, les écarts entre les deux fichiers, les
nationalités non résolues. Rien n'est corrigé d'office. L'utilisateur passe le
brouillon en actif quand il a réglé ce qu'il veut régler.

## 12. Stockage et export

Un championnat vit en base. Un fichier séparé obligerait à tout relire et tout
réécrire à chaque résultat, et c'est le classement qui en souffrirait.

L'export passe par l'archive `.pitbox` à parties cochables (`EXPORT§`) : les
championnats y deviennent **une partie de plus**, à côté de la bibliothèque, du
classement, des sessions et grilles, des profils et des préférences. Exporter un
seul championnat, c'est la même archive avec une seule case cochée. Pas de
second format de fichier à maintenir.

Ce qui part, ce sont des **références** : une manche désigne un circuit par son
identifiant, un engagé une voiture et une livrée par les leurs. À l'import chez
quelqu'un d'autre, elles se résolvent contre sa bibliothèque, et ce qui manque
s'affiche comme manquant. Aucun fichier jouable, aucun chemin de la machine
d'origine.

**Les plans météo référencés partent avec le championnat.** Sans eux, l'import
retombe partout sur la météo simple avec un `(missing)` (`METEO§12`).

**À faire en même temps que les tables, pas au moment de l'export** : la règle
de l'`EXPORT§` veut qu'un test échoue si une table est ajoutée sans être classée
dans la table d'export. Les huit tables du §3 sont donc classées dès leur
création.

## 13. Validation

La validation d'un championnat est **une fonction**, pas un écran : elle prend
une saison et rend une liste d'anomalies structurées, sans texte. L'éditeur
l'appelle pour peindre ses cartes ; un générateur externe l'appellera pour
corriger ce qu'il propose (§15). Même découpage qu'au `METEO§10`, et pour la
même raison.

Anomalies, par niveau :

| Code | Niveau | Sens |
| --- | --- | --- |
| `TrackMissing` | bloquant | le circuit d'une manche n'est pas dans la bibliothèque |
| `LayoutMissing` | bloquant | le circuit est là, pas ce layout |
| `CarMissing` | bloquant | la voiture d'un engagé manque |
| `SkinMissing` | avertissement | la livrée manque ; la voiture part avec une autre |
| `NoEntries` | bloquant | aucun engagé |
| `PlayerNotEntered` | bloquant | le joueur n'est pas dans la liste |
| `GridExceedsTrack` | bloquant | plus d'engagés que de places au départ |
| `PointsShorterThanGrid` | information | le barème ne couvre pas toute la grille (§9.2) |
| `TeamWithoutEntries` | information | une écurie engagée n'a aucun pilote |
| `RoundOrderUndetermined` | avertissement | une règle de grille référence un résultat qui n'existe pas |

Les anomalies météo viennent de `validate_weather_plan` (`METEO§10`), appelée
**une fois par lancement** et jamais une fois pour la saison : `WeatherContext`
dépend du circuit et la frise du nombre de tours. Un plan posé au niveau de la
saison est donc revalidé sur chaque lancement de chaque manche —
`PlanShorterThanLaunch` change de réponse entre trois tours au Nürburgring et
vingt à Roskilde.

### 13.1 La graine météo

Une manche qui référence un plan météo généré **stocke une graine**, et chaque
lancement en dérive la sienne par `derive_launch_seed` (`METEO§5.5`). Sans la
graine, deux pilotes de la même manche ne courent pas sous la même météo ; sans
la dérivation, le sprint et la course du même week-end tirent exactement la
même. La validation refuse le premier cas (`UnseededGeneratedPlan`, bloquant en
championnat).

La graine du lancement, après dérivation, est archivée avec le résultat : une
manche est rejouable à l'identique.

## 14. Les écrans

### 14.1 L'entrée

`Championnats` dans le rail, sous `Session`. La liste montre une carte par
championnat : image, nom, auteur, nombre de manches, progression, position
actuelle. Les brouillons sont groupés à part.

### 14.2 L'écran d'un championnat

Le calendrier du §5, avec en-tête : nom, chiffres de la saison, les puces du
règlement, la barre de progression. Trois onglets : **Calendrier**,
**Engagés**, **Classement**.

### 14.3 L'écran d'une manche

La frise du §2, les surcharges du §5.3, et le bouton de lancement. La frise
superpose les créneaux météo et les sessions à la même échelle, comme au
`METEO§2` ; les ruptures de lancement y sont marquées.

**Une course sans historique n'a pas de durée estimée.** C'est le cas normal à
l'import : on n'a jamais roulé sur ces circuits avec ces voitures, donc la
frise affiche une course indéterminée (`RaceDurationUnknown`). Cet état n'est
pas dégradé, c'est le premier qu'on voit — il doit être soigné.

### 14.4 L'écran de résultat

Celui du `RESULTAT§`, augmenté de ce que le championnat ajoute : les points
marqués, le classement avant et après, et le bouton d'ajout de pénalité (§10.2).

### 14.5 Maquette

`maquettes/pitbox-championnats.html` — calendrier, frise d'une manche à deux
lancements, grille des engagés avec ballast et restrictor, les deux classements
avec une pénalité.

## 15. Ce qui n'est pas là

**La génération par un modèle de langage.** Elle vient après, par un serveur MCP
qui expose la bibliothèque en requêtes à facettes et la validation du §13. Deux
choses seulement sont faites maintenant parce qu'elles sont pénibles à
rétro-ajouter : l'état `brouillon` (§3) et la validation comme fonction hors
écran (§13). Rien d'autre.

**La reprise d'un championnat commencé dans CM.** Un `.champ` ne contient que la
définition, aucune progression. Reprendre une saison en cours demanderait de
rétro-concevoir le stockage de CM, non documenté et susceptible de changer à
chaque version, pour un bénéfice qui concerne une poignée de gens. L'import
porte la définition ; la saison se recommence.

**L'arbitrage automatique** (§10.3), tant que le contenu du fichier de résultat
n'est pas mesuré.

**Le lien avec le Story Mode.** Une histoire pourra référencer un championnat —
« la saison 1982 se court, finis dans les trois premiers » — au lieu de
réimplémenter un classement dans le moteur narratif. Rien à construire ici ;
une seule chose à ne pas faire : coupler le championnat à l'écran de session.

## 16. Écarts assumés et pièges

- **Pas d'export `.champ`.** Assumé : Pit Box remplace CM. Conséquence à
  accepter : un championnat créé ici ne s'ouvre pas ailleurs.
- **Un format que le `.champ` ne sait pas représenter se perd à l'import
  inverse** — il n'y en a pas, puisqu'il n'y a pas d'import inverse. Mais un
  championnat importé puis enrichi (écuries, sprint, règlement) ne pourra pas
  revenir à son fichier d'origine, et c'est voulu.
- **Le multiplicateur de temps d'un plan Pure.** Le fichier d'un plan Pure porte
  son propre `control.timemulti`, qui semble primer sur celui de la course
  (`METEO§4`, non vérifié en exécution). Une manche qui utilise un plan Pure
  pourrait donc ne pas respecter le multiplicateur de la saison. À tester avant
  d'afficher quoi que ce soit qui le promette.
- **Le nom du fichier image** et la forme exacte de `previewCrop` (`x,y,l,h` sur
  l'image) sont déduits du corpus, pas confirmés par une source. À vérifier à
  l'implémentation ; l'image n'est pas bloquante.
- **Régénérer une grille écrase les lignes modifiées à la main.** L'écran
  prévient ; il ne garde pas d'historique, conformément au principe général
  (pas de versions, les couches servent de filet).
