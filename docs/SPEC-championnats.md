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
  s'exporte dans un fichier `.pitbox` (§12).
- **Pit Box étend le format de CM au lieu de le recopier.** Les `.champ` publiés
  sur les sites de mods sont lus (§11) ; rien n'est jamais réécrit vers ce
  format. L'interopérabilité est à sens unique, parce que Pit Box remplace CM.
- **Une manche est un événement**, un lieu et une date, pas un démarrage du jeu.
  Elle contient des sessions, sur un ou plusieurs jours. C'est la règle qui tient tout le
  reste : un week-end sprint est **une** manche, sinon le calendrier ment.
- **Chaque possibilité existe, repliée derrière un défaut sensé.** Le reproche
  fait à CM n'est pas d'offrir trop d'options, c'est de les offrir toutes au
  même niveau.

## 2. Les quatre niveaux

```
saison ─┬─ manche ─┬─ jour ─┬─ session
        │          │        └─ session
        │          └─ jour ─── session
        └─ manche ─── jour ─── session …
```

| Niveau | Porte | Visible |
| --- | --- | --- |
| **Saison** | le règlement, les engagés, les écuries, les défauts | l'écran du championnat |
| **Manche** | un circuit, une date, les surcharges | une carte du calendrier |
| **Jour** | sa météo et ses conditions, quand il les surcharge | une colonne de l'agenda |
| **Session** | essais, qualification, course ; durée, jour, heure | une ligne de la colonne |

**La session est l'objet.** Une manche porte une liste ordonnée de sessions ;
chacune peut porter son jour et son heure de départ (§6). Le **lancement** — un
démarrage du jeu, donc **un** contrôleur météo (`METEO§1`) — n'est plus
stocké : il se **déduit** des sessions (§6), et l'écran ne le nomme pas. Il se
voit seulement comme une marque discrète entre deux sessions d'un même jour, là
où le jeu redémarre.

**Pourquoi le lancement existe quand même.** AC exécute les sessions d'un même
`race.ini` dans un seul processus, sous un seul contrôleur météo. Tout ce qui
demande deux contrôleurs — deux courses dans un week-end, une séance d'essais un
autre jour, samedi sec et dimanche pluvieux — demande deux démarrages.

**Découper est une conséquence, jamais le défaut.** Un lancement unique laisse
AC construire la grille de la course depuis les qualifications et faire évoluer
le grip en continu. Dès qu'on découpe, Pit Box reprend les deux en main (§8.3).
Le seul geste qui découpe une journée est « donner son heure à une session »,
et l'écran en dit le coût à ce moment-là (§14.3).

## 3. Les entités

Toutes en base (`overlay.sqlite`), toutes classées dans la table d'export dès
leur création (§12).

| Table | Contenu |
| --- | --- |
| `championship` | nom, description, notes (d'où vient la saison, `MCP§5`), auteur, image, état, règlement, défauts de saison — dont la date de la première manche et la cadence (§5.6) |
| `championship_round` | circuit + layout, date, surcharges, graine météo ; son rang se déduit de sa date (§5.6) |
| `championship_session` | rang dans la manche, type, durée, règle de grille, jour et heure de départ quand elle les porte (§6) ; les surcharges par jour vivent avec la manche |
| `championship_launch` | **plus écrite** : les lancements d'une version antérieure, relus une fois en sessions (ci-dessous) |
| `championship_entry` | pilote, voiture, livrée, écurie, ballast, restrictor, niveau d'IA ; classe de voiture, catégorie et équipage quand le règlement en a (§7.3) |
| `championship_result` | une session courue : position, tours, meilleur tour, abandon |
| `championship_penalty` | pilote, session, type, valeur, motif, source |
| `team` | entité de bibliothèque, pas de championnat (§4) |
| `championship_ruleset` | les règlements de l'utilisateur ; les règlements livrés sont relus du code, jamais recopiés (§9.1) |

Les tables existent dans toute base, vides, créées à l'ouverture comme les
autres : un build qui allume la fonctionnalité plus tard les y trouve.

**Une base d'une version antérieure se relit à l'identique.** Elle rangeait les
sessions lancement par lancement : une manche ainsi rangée se lit en sessions
qui redonnent **les mêmes lancements, aux mêmes jours et aux mêmes heures** —
chaque lancement devient un jour, son heure propre devient l'heure de sa
première session, le reste de ses surcharges celles de son jour. Les
résultats, pénalités et journaux de lancement, qui nommaient une session par
son lancement et sa place dedans, la nomment désormais **par son rang dans la
manche** ; la conversion a lieu une fois, à l'ouverture. Rien n'est effacé : les
anciennes lignes de `championship_launch` partent avec le prochain
enregistrement de leur manche, et seule cette relecture les lit encore.

**Une session se nomme par son rang dans la manche** ; un lancement, par sa
première session. Insérer une session devant d'autres décale les rangs : un
résultat qui ne tombe plus sur une session de son type est signalé par la
validation (`ResultWithoutSession`), jamais effacé.

**Passage d'état.** Un brouillon devient actif par « Démarrer la saison » ou à
son premier lancement, et revient au brouillon tant qu'aucune séance n'a de
résultat (§3.2) ; un championnat est terminé dès que le dernier lancement de
chaque manche a un résultat — un lancement d'avant laissé sans résultat est
passé (§14.4bis), comme l'écran de la manche le compte —, et se rouvre à la main.

**État d'un championnat** : `brouillon`, `actif`, `terminé`. Le brouillon n'est
pas un détail d'affichage : c'est ce qui permettra à un générateur externe de
proposer une saison à valider (§15), et il sert tout de suite à préparer une
saison sans la lancer.

**Clé de la manche** : son identifiant, ni le circuit ni le rang. Deux manches
sur le même circuit dans une même saison sont normales (Red Bull Ring en F1
2020 ; les deux Sachsenring de *Gems from the East*), et le rang n'est pas une
donnée : c'est la place de la manche dans le tri par date (§5.6).

### 3.1 Dupliquer un championnat

« Dupliquer », dans l'en-tête d'un championnat, en fait un nouveau **brouillon**
nommé « *nom* (copie) » et l'ouvre. Une saison préparée sert ainsi de point de
départ à la suivante sans repartir de zéro.

- **La définition vient** : description, auteur, règlement, écuries engagées,
  réglages de saison (format, conditions, grille, IA, musique), calendrier avec
  ses surcharges et ses formats de manche, engagés, générateur, image, et les
  sources proposées pour le contenu qui manque (`MCP§8`).
- **La marque « proposé par » ne vient pas** : la copie est à l'utilisateur, le
  connecteur IA ne peut pas la réécrire (`MCP§5`).
- **L'avancement ne vient pas** : ni résultats, ni pénalités, donc ni
  classement ; la copie est un brouillon quel que soit l'état de la source, qui
  reste intacte.
- **Les manches et les engagés reçoivent de nouveaux identifiants** ; une grille
  saisie à la main suit ses engagés.
- **Les graines météo sont tirées à nouveau** : une nouvelle saison tire sa propre
  météo (§13.1).
- **La météo réelle lue pour une manche est gardée** : c'est un fait de son
  circuit et de sa date, pas un tirage, et la copie n'a pas à la relire (§5.5).

### 3.2 Les trois temps

Un championnat a trois temps — **brouillon**, **lancé** (actif), **terminé** —
et chacun dit ce qui se règle encore. Le brouillon est le seul moment où l'on
change la forme de la saison.

| | Brouillon | Lancé | Terminé |
| --- | --- | --- | --- |
| Règlement, format de week-end de la saison | modifiable | **figé** | figé |
| Calendrier | libre | les manches **pas encore courues** : ajout, retrait, date, circuit | figé |
| Forme d'une manche (ses séances) | libre | libre tant qu'aucune séance n'est courue, puis figée | figé |
| Durées, météo, conditions | libres | celles des séances **pas encore courues** | figées |
| Plateau | libre | ajout d'engagés, livrées, IA ; **un engagé qui a un résultat ne se retire pas** | figé |
| Résultats | — | recourir, pénalités | pénalités |

**Figer le règlement et le format de saison** : en changer au milieu d'une
saison réécrirait un classement déjà vécu, sans que rien ne le montre. Qui veut
une autre forme duplique la saison (§3.1) : la copie est un brouillon. Le
format de saison est figé entier, durées comprises ; une manche à venir change
les siennes en prenant son propre week-end (§6.1).

**La forme d'une manche**, ce sont ses séances : leurs sortes et leur ordre.
Une manche qui a un résultat la garde, et reste au calendrier ; seul « Format
de la manche… » la change encore, après avoir prévenu qu'il efface les
résultats et les pénalités de la manche — le classement se recalcule. Elle
reste au calendrier — les résultats
nomment une séance par son rang (§3). Elle garde aussi **sa date et son
circuit** (tracé compris) : un résultat a été posé là. Ses séances pas encore
courues gardent leurs durées, jours et heures réglables.

**Une séance courue garde sa durée.** La sienne ne se change plus ; une durée
changée au-dessus d'elle — sur la saison, la manche ou le jour — ne touche que
les séances pas encore courues : l'enregistrement écrit à chaque séance courue
qui la tenait de là la durée qu'elle a eue.

**Une saison terminée** ne change plus que ce qui la raconte : son nom, sa
description, ses notes, son auteur, sa musique. « Rouvrir » la rend lancée.

**Ajouter une manche en cours de saison reste permis** : les calendriers réels
changent. **Retirer un engagé qui a couru ne l'est pas** : ses points
disparaîtraient du classement des autres.

**Revenir au brouillon** défait « Démarrer la saison », tant qu'aucune séance
n'a de résultat ; **une séance simulée compte comme un résultat** (§14.4ter).
Après, non.

**La règle est tenue à l'enregistrement**, quel que soit l'écran : un
changement qui touche à ce que le temps fige est refusé entier, avec sa raison.
Un enregistrement garde l'état stocké : l'état ne change que par son geste
(« Démarrer la saison », « Revenir au brouillon », « Rouvrir ») ou par un
lancement.

**Un figé se dit, il ne se cache pas.** Le champ reste visible, en lecture
seule, avec sa raison au survol (« Figé : la saison est lancée ») ; jamais un
champ qui disparaît.

## 4. Les écuries

Une écurie est **une entité de bibliothèque**, au même rang que les marques, les
familles et les pays du `TAXO§` : un nom, une couleur, un logo optionnel. Elle
se réutilise d'une saison à l'autre. Elle n'appartient pas au championnat, qui
ne fait qu'y rattacher ses engagés.

À côté du plateau (§7), les écuries de la bibliothèque que la saison n'engage
pas, sous chaque saison qui les engage — celles d'aucune saison à part :
« Reprendre » en engage une, son nom, sa couleur et son logo, sans ses pilotes.

### 4.1 Le classement par équipes

Somme des points de ses pilotes. Un barème propre est possible : certaines
séries ne comptent que les deux meilleurs résultats de l'écurie par manche. Par
défaut, tous comptent.

Les écuries engagées sont une liste ordonnée du championnat, la plus forte
d'abord : c'est l'ordre que suit la hiérarchie (§4.2). Une pénalité de points
d'un pilote est aussi retirée à son écurie. Égalité : victoires, puis l'ordre
de la liste.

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

La répartition est linéaire : la première écurie ne reçoit rien, la dernière
tout l'écart, les autres en proportion de leur rang. Un engagé sans écurie, ou
d'une écurie non engagée, garde ses valeurs.

## 5. Le calendrier

L'écran du championnat est **un calendrier de cartes**, une par manche, pas une
liste de lignes avec un panneau de réglages.

### 5.1 Ce qu'une carte montre

- le rang (`R5`) et le drapeau du pays, celui de l'index par pays
  (`INDEX§`) — le drapeau seul, le nom du pays au survol ;
- la date de la manche (§5.6) : le jour et le mois, l'année quand la saison en
  couvre deux ; elle ne passe jamais à la ligne ;
- le nom de la manche : celui de l'épreuve réelle (« Chinese Grand Prix »)
  quand le calendrier réel le donne, copié à la création, sinon celui du
  circuit ;
- « sur » le circuit, quand la manche a son propre nom, et son layout, plus le nombre de tours de sa course : celui de la
  séance, sinon de la manche, sinon de la saison ;
- la météo, en pictogramme ; une météo réelle lue montre le ciel de sa course :
  son pictogramme, son nom et l'air à l'heure où la course part (la dernière
  quand la manche en a plusieurs), « À lire » tant qu'elle ne l'est pas ;
- l'état : `couru` avec la position et les points, `prochaine`, `à venir`, ou
  l'anomalie qui empêche de la courir ;
- son format de week-end, quand elle en a un à elle qui diffère de celui de
  la saison : « Sprint » quand elle a une course sprint et une course et que
  la saison n'est pas faite de tels week-ends, sinon le nom de son modèle —
  celui qu'il est exactement, durées comprises ; sinon celui que le règlement
  conseille, dès que les séances sont les siennes, essais comptés ou non ;
  sinon un autre, reconnu même raccourci ou sans ses essais —, ou « Format à elle » ;
- les jours que couvre son week-end (« ven.–dim. »), quand il en court plus
  d'un.

**Le pays est un drapeau, pas un nom** : l'en-tête d'une carte est étroit, et
« R1· UNITED KINGDOM » y passait sur deux lignes en faisant tronquer le libellé
météo. Le drapeau libère la place de la date. Un pays inconnu ne laisse pas de
case vide : la carte se referme dessus.

La météo se dessine comme sur l'écran de session : le pictogramme d'une météo
simple — celui de l'intention que porte le nom du dossier, pour une saison
importée qui nomme les dossiers de son auteur —, la bande des créneaux d'un
plan, l'intention d'un plan tiré au lancement. Un tel dossier se **nomme**
aussi par cette intention (« Quelques nuages », jamais `sol_02_few_clouds`) ;
seul un dossier dont le nom n'en porte aucune s'affiche tel qu'il est écrit.

### 5.2 Les anomalies remontent

Une manche dont le circuit a été désinstallé, dont la voiture manque, ou dont le
plan météo ne tient pas (§13) porte sa marque **sur sa carte**, et la liste des
championnats dit ce qui bloque (§14.1). On ne découvre pas au lancement qu'une
manche est impossible.

**Le contenu manquant se liste une fois, au niveau du championnat** : chaque
circuit, layout, voiture et livrée absents de la bibliothèque, avec le nombre
de manches ou d'engagés qui en ont besoin, et une recherche sur le web pour
les circuits et les voitures, comme sur la page Online. Une manche n'en répète
pas la liste : elle dit combien la concernent et y renvoie. **La liste se tient
à jour d'elle-même** : un mod importé, activé ou supprimé pendant que le
championnat est ouvert le fait relire, sans avoir à en sortir.

**Le circuit d'une manche se change depuis son écran**, parmi les circuits
installés : celui que la saison nommait peut manquer, ou un autre mod, sous un
autre id, faire mieux l'affaire. La manche prend le layout principal du
nouveau circuit (à défaut le premier), et une météo réelle déjà lue pour
l'ancien est oubliée — elle valait pour un autre lieu. Un circuit absent reste
affiché dans le champ, marqué comme tel, tant qu'on n'en a pas choisi un autre.
Le choix se fait par un champ de recherche : la frappe filtre les circuits par
leur nom, chacun affiché avec son année quand on la connaît (« Monaco (1966) ») ;
deux circuits qui s'afficheraient pareil portent leur id en plus. Quitter le
champ sans choisir remet le circuit de la manche.
Une manche déjà courue garde son circuit : ses résultats y ont été faits.

Toute marque d'une manche impossible est en jaune, et elle nomme d'abord le
contenu : *circuit absent*, *voitures absentes*, *circuit et voitures absents*,
puis les autres raisons. **Une météo réelle en cours de lecture n'en est pas
une** : la carte et « Démarrer la saison » disent « Lecture de la météo… »,
sans jaune ; « Météo à régler » attend que la lecture ait échoué. Une voiture absente bloque toutes les manches, et
toutes le disent.

### 5.3 Réglages de saison, surcharges de manche

Les réglages communs — durées de session, règle de grille, plan météo, heure,
températures, état de piste, multiplicateur de temps, usure et carburant qui
le suivent (`SESSION§3.3`) — vivent au niveau de la saison, dans l'onglet
Réglages (§14.2). Une manche les hérite et peut les surcharger, et **un jour du
week-end** de même : la météo et les conditions d'un lancement sont celles de
son jour, et l'heure de départ, celle de sa première session quand elle en a
une (§6).

**Dégâts, consommation, usure et chauffe-pneus sont des règles du
championnat**, sur les curseurs de l'écran de session (`SESSION§3.3`) : un
pilote qui court sans chauffe-pneus ou avec l'usure doublée ne court pas la
même course qu'un autre. **Non fixé, c'est le réglage de l'écran de session
du joueur** qui part, comme avant qu'ils existent ici — d'où un trait à la
place de la valeur et la ligne « selon l'écran de session » ; « rétablir » y
ramène.

**L'usure et le carburant ont une seule source à la fois**, au choix :
**l'écran de session** du joueur, **des valeurs choisies** ici, ou **la
vitesse du temps** — le taux réel (100 %) multiplié par elle, dans les bornes
de Content Manager (`SESSION§3.3`). Deux sources ne se combinent jamais : en
suivant le temps, ni un taux fixé ni celui du joueur ne comptent. Une manche ou
un jour choisit la sienne, mais ne rend pas au joueur un taux que la saison
fixe.

**Une saison neuve a l'usure et le carburant qui suivent le temps** — créée à
l'écran comme par le connecteur IA : une course raccourcie garde sa stratégie
d'arrêts. Une saison enregistrée avant ce réglage se relit comme elle courait.

**L'état de piste non fixé est « Auto (selon la météo) »**, jamais celui de
l'écran de session : une manche ne dépend pas de ce que le joueur a réglé
ailleurs, et la piste suit la pluie. Sans CSP, Auto vaut Green.

**L'air non fixé suit la météo**, comme ce que propose l'écran de session
(`SESSION§3.3`) : la météo simple, ou la première météo du plan, à l'heure du
départ et dans la saison de la date du lancement — l'hémisphère nord, comme
là-bas. La piste et le vent suivent de même ; un air fixé garde l'écart à la
piste que la météo donnerait. Une manche ne porte pas de vent à elle : celui
de l'écran de session du joueur ne part plus.

**Les durées de session se surchargent dans le week-end** (§6), session par
session, pas dans les conditions de la manche : elles y figuraient deux fois.
Une surcharge de durée posée par une version antérieure sur une manche ou un
lancement reste affichée dans ses conditions, avec son retour à la saison,
tant qu'elle existe.

**La météo a son bloc**, avec les trois modes de l'écran de session
(`SESSION§3.3`, `METEO§9`) : Simple, Plan, Réelle. Réelle, c'est la date de la
manche (§5.5) ; pas de « Maintenant » : une manche se rejoue à l'identique
(§13.1).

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

### 5.5 La météo réelle d'une manche

Une manche peut courir sous la météo qu'il a réellement fait à son circuit, à
sa date et à son heure, au lieu d'une météo choisie : « Météo réelle de la
date », dans la liste des météos, à n'importe quel niveau (saison, manche,
jour).

- **La source est l'archive d'Open-Meteo**, comme le mode Live de l'écran de
  session (`METEO§9.1`) : sans clé, et ses archives remontent à 1940. L'écran
  la nomme.
- **Toute manche a une date** (§5.6). **Seul un jour fini se lit** : la date
  doit être antérieure à aujourd'hui (UTC). L'archive répond pourtant jusqu'au
  jour même, mais les heures à venir y sont une prévision.
- **La lecture se fait une fois et se garde avec la manche** : tout le
  week-end, du premier jour qui court (§6.3) au jour de la manche, de
  minuit, à l'heure locale du circuit, et le lendemain quand il est fini aussi.
  **Chaque jour joue sa propre journée** : les essais du vendredi la météo
  du vendredi, la course celle du dimanche, et deux départs d'un même jour
  lisent les mêmes heures, chacun depuis son heure de départ. Elle a lieu d'elle-même dès qu'un
  lancement de la manche court sous météo réelle et que la manche n'en a pas
  pour son circuit et sa date ; jamais au lancement.
  **Toute la saison se lit en arrière-plan dès que le championnat s'ouvre**,
  donc dès sa création : une manche après l'autre, celle à l'écran d'abord,
  sans rien bloquer, et chaque lecture n'écrit que la météo de sa manche : ce
  qui change ailleurs dans la saison pendant ce temps reste. Une manche courue et une saison terminée ne se lisent
  pas. Une lecture interrompue (app fermée, autre championnat ouvert) reprend
  à la réouverture ; une manche qui échoue reste à lire, avec sa raison, et
  les suivantes se lisent. Elle se retente à la réouverture du championnat ou
  de la manche, ou d'un geste. Une manche se rejoue donc
  à l'identique (§13.1). Changer de circuit, de layout ou de date relit, et un
  week-end qui gagne un jour plus tôt aussi ; une lecture gardée d'avant, qui ne
  couvre que le jour de la course, se relit pour un week-end étalé.
- **La date se change au calendrier**, et la changer déplace la manche
  (§5.6). Une date écrite en texte libre par une version antérieure ou dans un
  brouillon proposé (« Mai 1966 ») reste affichée à côté de la date générée
  tant qu'aucune date n'est choisie : rien ne l'efface sans un geste.
- **L'écran montre ce qui a été lu** dans le bloc Météo : le jour, l'air et le
  vent à l'heure du départ, la ville et le pays que nomme le circuit. Le plan
  qui en sort est **replié par défaut** : les bannières ne montrent que le
  ciel du départ (« Au départ : … »), et « Voir le plan » y dessine tout le
  plan, créneau par créneau.
- **Le plan est fait au lancement**, à partir des heures gardées : c'est là
  que sont connues l'heure de départ, la vitesse de l'horloge et la durée des
  sessions, qu'on peut changer sans relire. Le lancement est découpé en
  créneaux égaux d'au plus 30 minutes, cinq au plus — ce que joue
  `base-schedule` (`METEO§11`) — et chaque créneau prend la météo de l'heure
  où tombe son milieu, au rythme de l'horloge du lancement. Un ciel qui ne
  change pas est une météo fixe. Une course d'une durée inconnue compte pour
  une heure, ou pour la « durée de la météo » que la manche ou le jour lui donne (`METEO§2.2`), demandée dans le bloc Météo dans ce cas seulement. **Avec Pure**, les heures de même condition
  fusionnent en créneaux inégaux qui couvrent tout le lancement (`METEO§14`).
- **Sans Pure, au-delà de 2 h 30 de temps réel, le plan ne couvre pas tout** :
  `base-schedule` ne sait pas faire plus long et reboucle (`METEO§2.3`), ce
  que la manche signale (`PlanShorterThanLaunch`). Avec Pure, une course plus
  longue est couverte entière.
- **Avec la météo vont l'air et le vent de l'heure du départ**, même si le
  championnat fixe l'air (un `.champ` importé fixe 18 °C partout) : la météo
  réelle l'emporte, et le bloc Conditions grise l'air et la piste avec « suit
  la météo réelle », comme l'écran de session (`METEO§9.1`). La date du
  lancement, elle, part toujours (§6.3).
- **Rien n'est inventé.** Une manche sans lecture de sa date ne se lance pas,
  et l'écran dit pourquoi : jour pas encore fini ou d'avant 1940, circuit sans
  position connue, archive injoignable (avec un bouton pour réessayer). Une heure sans code météo prend celle de l'heure
  voisine ; une heure sans température arrête la lecture là.

### 5.6 L'ordre des manches est celui de leurs dates

**Le rang d'une manche n'est pas stocké** : c'est son rang dans le tri des
manches par date. Un calendrier dans le désordre devient impossible par
construction, et aucune anomalie de validation n'existe pour lui. **Deux
manches ne partagent jamais une date** : c'est ce qui rend le tri
déterministe ; une date déjà prise par une autre manche est refusée, et le
champ le dit.

**Le cas qui a fixé la règle.** Le championnat de test « Formula 1 – Saison
1991 » porte les vraies dates de la saison, au jour près, et ses deux premières
manches étaient dans le désordre : Grande-Bretagne (14 juillet) en R1,
Saint-Marin (28 avril) en R2. Personne ne l'avait vu, parce que la carte d'une
manche n'affichait pas sa date. Un rang saisi à côté d'une date peut toujours
la contredire ; un rang déduit de la date, jamais.

**Toute manche a une date, et personne n'a à la saisir.** La saison porte deux
réglages, dans l'onglet Réglages (§14.2) : **la date de la première manche** et
**la cadence**, deux semaines par défaut. Une manche ajoutée prend le créneau
qui suit la dernière, et la supprimer ne déplace pas les autres.

- **L'année par défaut se lit dans la bibliothèque**, dans cet ordre : l'année
  de modèle la plus récente parmi les voitures engagées, sinon la plus récente
  des circuits du calendrier, sinon l'année courante. Les voitures d'abord,
  parce qu'un championnat est daté par ses voitures : les circuits sont
  souvent des versions modernes courues en historique, et Silverstone et Monza
  dans une saison 1991 donneraient une année des années 2010.
- **La première manche tombe par défaut le deuxième dimanche de mars** de cette
  année ; les courses, le dimanche.
- **« Espacer les manches régulièrement… »** replace l'ordre courant à partir de
  ces deux réglages : la première manche à la date de départ, chacune des
  suivantes une cadence après la précédente. Il dit avant de le faire ce qui est
  perdu — les vraies dates, la météo réelle déjà lue, les dates posées à la
  main. **Une manche déjà courue ne change jamais de date**, et
  le geste n’est plus offert quand toutes le sont. **L'ordre des manches ne
  change jamais** : une manche non courue placée avant une manche courue garde
  une date antérieure à la sienne, et sa date actuelle s'il n'y a pas la place.
  Revenir aux vraies dates suit la même règle : une manche dont la vraie date
  franchirait une manche courue garde la sienne.
- **Une manche garde sa date réelle** (`real_date`, facultatif) : la ligne des
  réglages dit « Calendrier réel 2026 » quand les manches sont à leurs vraies
  dates (l'année est celle de ces dates, pas celle du règlement), et **« Revenir aux vraies dates »** les rend aux manches que la saison
  réelle connaît. Une saison enregistrée avant ce champ n'en déduit une que
  tant que toutes ses manches sont sur des dates du calendrier réel.

### 5.7 Déplacer une manche

**Les dates appartiennent aux créneaux, pas aux manches.** Une manche se fait
glisser à sa place dans le calendrier : glissée de R5 à R2, elle prend la date
de R2, et les manches de R2 à R4 descendent d'un cran, chacune avec la date du
créneau suivant. Les dates du calendrier restent les mêmes ; seule leur
attribution change. C'est ainsi qu'on pense un calendrier réel : échanger deux
Grands Prix, c'est échanger leurs week-ends. Le glissé-déposé remplace les
anciens boutons *avancer* et *reculer*, qui disparaissent de l'écran d'une
manche (§14.3). **Une manche ne glisse qu'entre manches pas encore courues** :
une manche qui a un résultat garde sa date et sa place (§3.2), et une saison
terminée ne bouge plus. Les cartes remplissent la largeur de l'onglet, si peu
nombreuses soient-elles.

**Changer la date d'une manche la déplace**, et c'est la fonctionnalité, pas
une anomalie : corriger Saint-Marin au 28 avril la fait remonter en R1. La
carte glisse à sa nouvelle place, et une ligne dit ce qui a changé
(« Saint-Marin passe de R2 à R1 »).

## 6. Les formats de week-end

Une manche contient une liste ordonnée de sessions, sans maximum par type.
Chaque session porte :

| Champ | Valeurs |
| --- | --- |
| type | essais, qualification, qualification par sortie, course, course sprint |
| durée | minutes, ou tours pour une course |
| grille | pour une course : sa règle (§8), celle de la saison sinon |
| jour | facultatif : décalage en jours par rapport à la date de la manche, 0 ou moins |
| heure | facultative : son heure de départ à elle |

Ce que détermine une session découle de son type : une qualification fait la
grille, une course marque des points, des essais rien.

**Le jour effectif** d'une session est le sien, sinon celui que le week-end par
défaut lui donne (§6.3), sinon celui de la session précédente — le jour de la
course pour la première. **Les jours ne reculent jamais** : un jour plus tôt
que celui de la session précédente se lit comme celui-ci. Deux départs peuvent
partager un jour.

**Les lancements se déduisent.** Un nouveau lancement commence devant une
session quand :

1. elle a sa propre heure de départ (saisie, ou donnée par le week-end par
   défaut) ;
2. son jour effectif diffère de celui de la session précédente ;
3. le jeu ne peut pas l'enchaîner : le lancement a déjà une session de même
   rang ou d'un rang plus haut (essais < qualification < course), ou une
   course — sprint compris —, ou c'est une course dont Pit Box construit la
   grille (§8.3) après une qualification.

C'est ce que le Quick Drive de CM sait démarrer : rien n'est donc plus refusé
pour sa forme, tout est découpé là où il faut. La **qualification par sortie**
n'existe pas dans le Quick Drive : elle se court comme une qualification
normale, et la validation le dit (`QualifyingByExitAsQualifying`).

**L'heure effective.** La première session d'un lancement part à sa propre
heure, sinon à l'heure du jour (conditions, §5.3). Une session enchaînée a une
heure **calculée** : le départ de la précédente plus sa durée jouée, multipliée
par l'accélération du temps ; une course en tours prend son estimation
(`METEO§2.2`) ; une durée inconnue donne une heure inconnue. Une heure propre
posée avant la fin calculée du lancement précédent du même jour est signalée
(`StartBeforePreviousEnds`, une note, jamais un refus).

### 6.1 Les modèles livrés

| Modèle | Sessions, avec leur jour et leur heure par défaut |
| --- | --- |
| Grand Prix | essais sam. 11 h + qualification ; course dim. 14 h |
| Grand Prix, trois essais | EL1 ven. 11 h 30, EL2 ven. 15 h, EL3 sam. 11 h 30, qualification sam. 15 h, course dim. 15 h |
| Grand Prix à deux qualifications | essais ven. 10 h + qualification ; qualification sam. 13 h ; course dim. 14 h, grille au meilleur temps des deux (`DISC§9.2`) |
| Grand Prix, course à part | essais sam. 11 h + qualification ; course dim. 14 h, grille construite par Pit Box (`DISC§9.3`) |
| Grand Prix, qualification éliminatoire | trois essais ven. et sam. ; Q1, Q2, Q3 sam. 16 h, chacune son lancement ; course dim. 15 h, grille construite par Pit Box (`DISC§9.4`) |
| Grand Prix, deux qualifications sur un tour | essais ven. 11 h, tour ven. 13 h ; essais sam. 9 h, tour sam. 13 h ; course dim. 14 h, grille sur le second (`DISC§9.5`) |
| Grand Prix, une qualification sur un tour | essais ven. 11 h et sam. 9 h, tour sam. 13 h ; course dim. 14 h (`DISC§9.5`) |
| Sprint | essais sam. 11 h + qualification + sprint ; course dim. 14 h |
| Sprint moderne | EL1 ven. 12 h 30, qualification sprint ven. 16 h 30, sprint sam. 11 h, qualification sam. 15 h, course dim. 14 h ; chaque course part de sa qualification (`GridRule::SessionResult`) |
| Course seule | course |
| Endurance | essais (60 min) sam. 11 h + qualification (20 min) ; course longue dim. 14 h |
| Endurance, une qualification par pilote | essais sam. 11 h (60 min), trois qualifications de 15 min à 15 h, 15 h 25 et 15 h 50, chacune la sienne ; course dim. 14 h (`DISC§11.3`) |
| Oval | essais, qualification par sortie, course, enchaînés |
| Coupe, deux courses | essais sam. 10 h, qualification, course ; qualification dim. 10 h, course (`DISC§10`) |
| Coupe, deux courses et deux essais | essais sam. 9 h et 11 h 30, qualification, course ; qualification dim. 10 h, course |
| Coupe, grille inversée | essais sam. 10 h, qualification, course ; course dim. 11 h, sur l'arrivée de la première, tête inversée tirée au sort (`DISC§10.2`) |
| Tourisme, deux courses | essais, qualification, deux courses, la seconde sur l'arrivée de la première (`DISC§13`) |
| Tourisme, sprint et course principale | essais, qualification, qualification sur un tour, sprint, course principale (`DISC§13`) |
| Tourisme, qualification à deux étages | essais, qualification, course qualificative de 5 tours, qualification sur un tour, deux courses (`DISC§13.3`) |

Les jours et heures d'un modèle ne servent que **quand la saison étale son
week-end** (§6.3) ; sinon tout s'enchaîne le jour de la course, et seuls les
découpages imposés par le jeu demeurent. Ces heures sont **typiques**, pas
historiques : la frise le dit, et une saison réelle met les siennes à la place
(§6.3).

**Une grille peut nommer une séance précise** : « résultat de la séance X »
(`GridRule::SessionResult`), pour un week-end qui a deux qualifications et
deux courses. C'est ce que fait le Sprint moderne.

On applique un modèle à toute la saison, puis on surcharge la manche qui diffère.
Endurance diffère du Grand Prix par ses durées d'essais (60 min) et de
qualification (20 min) ; la course prend les tours de la manche, comme partout.
Une manche suit le week-end de la saison tant qu'on ne lui en a pas donné un à
elle ; un changement du week-end de saison atteint toutes les autres.

### 6.2 Deux courses dans un week-end

AC ne sait pas enchaîner deux courses dans un même démarrage. Une seconde
course commence donc d'elle-même un nouveau lancement (§6), un passage de plus
par le jeu, avec son écran de chargement et son retour au bureau. C'est une
limite du moteur, pas un choix de Pit Box.

### 6.3 Le jour de chaque session

Une manche est un week-end. **Une session porte son jour**, en décalage par
rapport à la date de la manche, qui est celle de la course : vendredi les
essais, samedi la qualification, dimanche la course.

**Étaler le week-end est un réglage de saison**, dans la carte « Week-end par
défaut » : éteint, les jours et heures du modèle sont ignorés et tout
s'enchaîne le jour de la course ; allumé, ils s'appliquent aux manches qui ne
les surchargent pas. Il est éteint pour une saison vide ou importée ;
l'assistant le règle d'après la météo (§14.1bis), et ni un changement de météo
ensuite, ni l'application des réglages conseillés n'y touchent. Une saison d'une version antérieure dont le week-end avait
plusieurs lancements se relit étalée : elle court comme elle courait.

**Le jour et l'heure d'une séance viennent de la manche réelle, sinon de la
saison réelle, sinon du modèle**, séance par séance. L'app garde lequel, et
la frise le dit au survol de l'heure :

- **horaire de la saison réelle** : sourcé, à l'heure du circuit, tel que
  programmé (un départ retardé le jour même garde l'heure prévue ; un départ
  déplacé avant le week-end prend la nouvelle) ; dans les séries américaines,
  l'heure est celle du drapeau vert, pas du début de l'émission ;
- **horaire de la saison réelle, d'après une seule source** : elle ne dit pas
  si l'heure est celle prévue ou celle observée ; un astérisque la suit ;
- **horaire typique** : celui du modèle, poussé au besoin pour tenir entre les
  horaires sourcés du même jour (une séance sans durée y compte pour sa durée
  par défaut) ; dans une manche de la saison réelle, un astérisque le suit,
  comme toute valeur non sourcée ;
- **sans mention** : réglé à la main.

Les trois premiers obéissent à l'étalement de la saison, même dans une manche
qui a son propre week-end ; un horaire réglé à la main s'applique toujours.
Quand la saison n'étale pas, une séance court le jour de la course, ou le
premier jour réglé à la main après elle.

**Les séances d'une saison réelle sont les siennes** : pour chaque sorte de
séance que la source donne, son nombre et son ordre ; une sorte absente de la
source garde celle du modèle (la qualification d'une saison dont on ne connaît
que la course). Les règles de grille restent celles du format conseillé.
Suivre la saison réelle n'est pas un écart (`DISC§3`). Une manche réelle dont
le week-end diffère — un week-end de sprint — a le sien, avec ses grilles :
en 2021 la qualification fait la grille du sprint et le sprint celle de la
course, en 2026 chacun a sa qualification.

C'est ce qui rend littéral le « samedi sec, dimanche pluie » du modèle météo
(`METEO§1`) : chaque jour a sa journée. **La date complète part au jeu**
avec le lancement : le soleil se place pour ce jour-là, et pas seulement
l'habillage de l'écran. La météo réelle aussi suit le jour (§5.5), et le
tirage d'un plan est celui du jour (§13.1) : deux départs d'un même jour ont
le même ciel.

## 7. Les engagés

Une ligne par pilote : nom, voiture, livrée, écurie, ballast, restrictor, niveau
d'IA, agressivité, nationalité. Le joueur est une ligne comme les autres, marquée.
Une ligne peut être « invité » : elle court sans marquer (`DISC§4.7`).

L'onglet **Plateau** les groupe par écurie : un tableau par écurie, sous son
nom, sa couleur et ses voitures, dans l'ordre des écuries engagées (§4.1) ;
puis les engagés sans écurie, puis les invités. Un bandeau dit la forme du
plateau — une barrette par voiture, groupées par écurie, le nombre de
voitures, d'écuries (et leur taille quand elles l'ont toutes égale), de
voitures sans écurie et d'invités — et qui marque pour une écurie selon le
règlement ; il ajoute une écurie, ou une voiture sans écurie, de chaque
catégorie de pilotes du règlement quand il en a (§7.3). **Les lignes sont
celles du plateau d'une session** (`SESSION§3.2`) : mêmes cellules, mêmes
gestes, `Auto` compris, et un niveau d'IA saisi est ramené entre 70 et 100.
Une ligne montre par défaut la voiture et sa livrée, le pilote, le niveau d'IA
(et la classe d'une saison multiclasse) ; la nationalité, le rapport
poids/puissance, le ballast, le restrictor et l'agressivité se montrent par le
menu des colonnes, gardé d'une session à l'autre : la hiérarchie et
l'équilibrage (§4.2) les règlent pour tous. Un ballast ou un restrictor saisi à
la main est marqué quand sa colonne est montrée ; un ballast qui, lest de succès
compris, dépasse les 200 kg que le jeu reçoit est toujours signalé. La ligne du joueur dit
« Vous » et n'a ni niveau d'IA ni agressivité.

**Cliquer une ligne montre la fiche rapide de sa voiture**, à droite (au-dessus
des lignes quand la place manque), celle du joueur d'abord : la photo dans sa
livrée, l'année, la puissance et le poids **déclarés** par l'auteur du mod —
une valeur absente est dite absente —, le pilote, la livrée et l'écurie à
choisir (parmi celles de la saison), puis remplacer la voiture, la piloter,
l'inviter ou la retirer. **Ces gestes gardent leur place d'une voiture à
l'autre** : un geste impossible reste là, éteint, avec sa raison. La voiture
du joueur ne se retire pas et ne devient pas invitée ; un invité que le joueur
prend cesse de l'être. « Retirer » est à l'écart des autres, et la dernière
voiture retirée se remet d'un clic, dessous — même place, mêmes réglages —,
jusqu'à la suivante, au générateur ou à la sortie de l'onglet. Une voiture remplacée perd sa livrée, qui était celle
de l'ancienne.

**Plusieurs voitures se changent d'un coup.** Une case par ligne, une par
écurie pour la cocher entière ; Ctrl-clic coche une ligne, Maj-clic une plage,
d'une écurie à l'autre. Regarder une voiture ne décoche rien. Une barre, en
bas, dit les voitures cochées et ce qu'on en fait, sous les règles d'une seule ;
elles restent cochées après. **Changer d'écurie** : une de celles de la saison,
ou aucune. **Inviter** celles qui ne le sont pas, ou les reclasser quand toutes
le sont ; celle du joueur ne devient pas invitée. **Retirer** celles qui le
peuvent, leur nombre écrit sur le bouton : la voiture du joueur et les engagés
qui ont un résultat restent ; les voitures retirées ensemble se remettent
ensemble. **Remplacer** toutes par la même voiture : chacune reçoit une livrée que personne ne porte, tant
qu'il en reste, jamais celle du joueur (§7.1) ; une ligne qui avait déjà cette
voiture garde la sienne. Pilote, écurie et réglages ne changent pas.

Le choix d'une voiture est celui d'une session, réduit
d'office à ce qui va avec la saison : les voitures des classes du règlement,
sinon celles de sa discipline, et de son époque (son année ou les dix d'avant,
les voitures sans année comprises). Un second interrupteur rend les autres
époques ; le premier, toute la bibliothèque. La fenêtre d'une course simple
n'a ni l'un ni l'autre.

**« Ouvrir la fiche complète »** pose la fiche de la bibliothèque par-dessus
l'écran, sur la livrée de l'engagé. **La regarder ne change ni la voiture de la
session ni la livrée retenue pour elle** (`SESSION§1`). « ← », le bouton latéral
de la souris et B de la manette reviennent exactement où l'on était : même
onglet, même ligne, même défilement, et l'assistant garde ses choix.

« Écuries enregistrées… » ouvre les écuries de la bibliothèque à engager.

**Un règlement livré peut porter sa saison réelle** : son week-end (chaque
séance, sa durée ou la fourchette de distance du règlement), son plateau (le
nombre d'écuries et leur taille, les voitures hors écuries par catégorie) et
son calendrier (circuit et layout tels que la source les nomme, date, et la
longueur de sa course quand la manche a la sienne, en minutes ou en km, qui
passe devant celle du week-end, ainsi que ses horaires ou son week-end entier
quand il diffère, §6.3 : en endurance, chaque manche a la sienne —
6 h, 1 812 km, 24 h, 8 h). Chaque
pièce est sourcée, ou absente — jamais estimée (`DISC§2`). La fiche du
règlement les montre ; le bandeau du plateau dit la forme réelle à côté de
celle de la saison, ou, pour une saison réelle qui n'en a pas, qu'elle n'est
pas sourcée. Aujourd'hui : le Super Tourisme 1997 à 1999, le championnat
allemand 1991 et 1992, le Grand Prix 1962, 1967, 1970, 1975, 1979, 1986, 1990,
1991, 1994, 1997, 2000, 2004, 2005, 2010, 2013, 2021 et 2026, le GT mondial 1997, 1998 et 2003 et européen 2016 (sprint et endurance),
l'endurance mondiale 2024, le Groupe C 1989, le stock-car 2021 et les
monoplaces américaines 2021. **Une saison réelle ne dépend
d'aucune bibliothèque** : ce sont des faits sur la saison telle qu'elle a été
courue, les mêmes pour tous ; ce qui dépend de la bibliothèque (les voitures
proposées, une manche « installée », « à la place de … » ou « à installer »)
se calcule à la création (§14.1bis). Un layout que la source nomme se porte
par le mot qui le distingue (`Old`, `Bugatti`), parce qu'un layout se
reconnaît à ses mots ; un tracé que la source ne distingue que par sa
longueur n'est pas porté.

**En saison multiclasse, le plateau réel se donne par classe de voitures** :
chaque classe du règlement a ses écuries, leur taille et ses voitures hors
écurie par catégorie de pilotes. Un plateau se donne d'un bloc ou par classe,
jamais les deux. Une classe peut dire la **catégorie des voitures de ses
écuries** (`category`) ; sans elle, c'est la première que ses voitures hors
écurie ne nomment pas, et une classe sans voiture hors écurie donne ses
catégories à tour de rôle. Une classe ou une catégorie que le règlement n'a
pas empêche le chargement des données livrées.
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

Les modes de Pit Box : même voiture, même marque et même classe, même
catégorie, voitures choisies à la main. Le tirage est celui de l'assistant (§14.1bis) : **une
écurie, une voiture**, avec autant de voitures par écurie que la saison en a, le
joueur gardant la sienne. **Une écurie dont la voiture est dans le vivier la
garde** ; les autres voitures vont aux écuries restantes, dans leur ordre, et
l'écurie qui change de voiture garde son nom et sa couleur. Les voitures au-delà, ou toutes dans une saison sans
écurie, prennent le vivier à tour de rôle. Un plateau réel garde sa forme au
nombre demandé : ses voitures hors écurie en proportion, le reste en écuries.
La livrée du joueur n'est jamais donnée à un adversaire, et aucune livrée ne
revient avant que toutes aient servi. Un vivier vide ne donne que le
joueur, jamais une grille tirée de toute la bibliothèque. Le joueur garde sa
ligne (écurie, ballast) ; le générateur est conservé avec le championnat pour
retirer plus tard. Celui d'un `.champ` est relu dans la mesure où ses modes
correspondent.

### 7.2 Les noms

Pit Box n'a pas de vivier de noms : un adversaire généré est `Auto`, et le jeu
lui donne le pilote de sa livrée (`ui_skin.json`). Un championnat importé
garde ses noms tels quels (§11.5).

### 7.3 Les classes

**Plusieurs classes courent ensemble, chacune avec son classement, ses points
et son vainqueur.** Le règlement déclare ses classes (`DISC§4.4`) ; une saison
dont le règlement n'en déclare pas reste à classe unique, et rien de ce qui
suit ne s'affiche. Deux sortes de classes, qui se combinent :

- **la classe de voiture** (GT3, GT4…) : déduite de la voiture, par ses tags
  puis sa famille dans la taxonomie (`TAXO§`), modifiable par engagé. Une
  famille seule ne suffit pas toujours : GT3 et GT4 sont toutes deux de la
  famille *gt*, d'où les tags d'abord ;
- **la catégorie de pilote** (Pro, Gold, Silver, Bronze) : choisie par engagé.
  Le joueur part en Pro.

**Une catégorie conseille une plage de niveau d'IA.** Choisir la catégorie d'un
adversaire place son niveau au milieu de la plage ; le générateur (§7.1)
distribue les catégories du règlement tour à tour entre les adversaires, chacun
au milieu de sa plage, et le joueur garde la sienne. Le niveau reste
modifiable : un niveau hors de la plage de sa catégorie est signalé, jamais
corrigé. Les plages sont celles du règlement, et à défaut : Pro de 95 à 100,
Gold de 90 à 95, Silver de 85 à 90, Bronze de 80 à 85, la borne commune allant
à la catégorie du dessus. **Une saison peut décaler toutes les plages
ensemble** (bornées de 70 à 100) : choisi à la création (§14.1bis) ou dans
l'onglet Réglages, le décalage s'enregistre dans la saison (0 pour une saison
qui n'en a pas), et tout ce qui lit une plage — le signalement hors plage, la
catégorie déduite d'un coéquipier, le générateur — lit la plage décalée. Le
changer dans les Réglages déplace d'autant le niveau de chaque pilote IA, le
joueur et les coéquipiers humains exceptés, pour qu'il reste dans sa plage.

**Une catégorie se voit partout où un pilote apparaît** — engagés, grille,
classement, résultat — par une pastille, et une infobulle dit ce qu'elle
veut dire : la sorte de pilote qu'elle représente dans la réalité et la plage
de niveau d'IA qu'elle conseille.

**L'équilibrage par classe** remplit le ballast et le restrictor des engagés
d'une classe, comme la hiérarchie des écuries (§4.2) : il remplit, il ne
verrouille pas. Le lancement par CM porte ballast et restrictor voiture par
voiture.

### 7.4 Les équipages

**Un engagé peut être un équipage** : une voiture et de un à quatre pilotes,
chacun avec son nom et son niveau d'IA, pris par défaut dans la plage de la
catégorie de l'engagé. L'équipage est celui de toute la saison ; le joueur est
le premier pilote de sa voiture, et chaque coéquipier est humain ou IA.
Comment ils se relaient en course est au `DISC§6.2`, comment ils se
partagent la qualification au `DISC§11.3`. **Tous les pilotes d'un équipage
marquent les points de la voiture**, comme en réalité. Le générateur
complète chaque équipage jusqu'au minimum du règlement avec des coéquipiers
sans nom, au niveau de la voiture : Pit Box n'a pas de noms à lui.

## 8. La grille de départ

### 8.1 Les règles

Par session de course, une règle au choix :

- résultat de la qualification qui la précède ;
- meilleur temps des deux qualifications de la manche (`DISC§9.2`) ;
- moyenne des qualifications de la manche, une par pilote d'un équipage (`DISC§11.3`) ;
- résultat d'une séance précise de la manche (« résultat de la séance X ») ;
- classement du championnat ;
- inverse du classement ;
- inverse des N premiers de la course précédente — le format sprint ;
- inverse des N premiers d'une séance précise de la manche, qualification ou
  course (`DISC§14.2`) ;
- la même, N tiré entre deux bornes sur la graine de la manche (`DISC§10.2`) ;
- ordre d'arrivée de la course précédente ;
- qualification à deux étages : les N premiers au tour lancé, la suite à la
  course qualificative (`DISC§13.3`) ;
- la qualification sans ses N premiers, qui ne courent pas la course ; le
  joueur la court toujours, derrière — la course qualificative (`DISC§13.3`) ;
- deuxième meilleur tour de la dernière qualification (`DISC§14.3`) ;
- manche qualificative et finale des manches (`DISC§14.4`) ;
- la grille d'une séance précise de la manche, inversée (`DISC§16.1`) ;
- l'inverse des points marqués dans les courses précédentes de la manche,
  à égalité l'ordre du classement inversé (`DISC§16.1`) ;
- aléatoire ;
- grille fixe, saisie à la main.

Plus trois options transverses : n'inverser que pour la seconde course du
week-end, reporter les pénalités de grille (§10.2), et la règle des 107 %
(`DISC§9.3`).

Un règlement peut aussi renvoyer **une catégorie de pilote en fond de
grille**, quelle que soit la règle, dans l'ordre qu'elle lui donne
(`DISC§16.1`).

**Avec des classes (§7.3), une seule grille**, toutes classes mêlées, comme
en réalité : chaque règle s'applique au résultat général.

Ce que Pit Box fait quand il construit une grille :

- **Une grille construite ne suit jamais une qualification dans le même
  lancement** : le jeu partirait de la qualification. La course commence donc
  un lancement à elle (§6) — de même sous la règle des 107 %, où c'est Pit
  Box qui construit toute grille.
- « Résultat de la qualification » sans qualification dans le lancement prend la
  dernière qualification de la manche (le sprint, puis la course du dimanche).
- **Une règle dont les séances ont disparu du week-end cède la place** (Q1 à Q3
  retirées sous une grille éliminatoire) : à la règle de la saison si la manche
  a encore les séances qu'elle lit, sinon au résultat de la qualification s'il
  en reste une avant la course, sinon au classement. L'écran dit la règle qui
  fera vraiment la grille. Le choix d'origine reste enregistré : les séances
  remises, il revient.
- Une règle qui lit un résultat qui n'existe pas encore retombe sur le
  classement du championnat, et la validation le dit à l'avance
  (`RoundOrderUndetermined`).
- L'aléatoire est tiré de la graine de la manche : la manche se rejoue à
  l'identique.
- Un engagé absent du résultat lu (ajouté depuis) part derrière, dans l'ordre
  des engagés.
- Les pénalités de grille reportées sont celles de la dernière session courue
  avant la course.
- « N'inverser que pour la seconde course » fait partir la première course de la
  manche de sa qualification, sinon du classement.

La grille construite part au jeu dans son ordre, le joueur au rang que la règle
lui donne.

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
tour, les résultats retenus, le barème des écuries, un barème de **sprint**
(vide : celui de la course) et des **points de participation**, donnés à toute
voiture qui a couru une course sans être disqualifiée.

**Ce qu'est un règlement, ce qu'il conseille et ce qu'il arbitre est au
`DISC§`** : discipline et saison, réglages conseillés copiés dans la saison,
fiche d'explication, prérequis, règles arbitrées. Les règlements livrés sont
ceux des disciplines, un par saison réelle (« Grand Prix 1988 ») ; un
règlement livré ne se modifie pas : il se copie.

Ce qui marque, session par session :

- une voiture classée, les points de sa position plus la participation ;
- une voiture qui n'a pas fini, la participation seule ; une voiture
  disqualifiée, rien ;
- la **pole** va au premier de la dernière qualification de la manche, comptée
  avec la première course qui marque de la manche ;
- le **meilleur tour** va à la voiture la plus rapide d'une course principale,
  jamais d'un sprint ;
- les **résultats retenus** ne s'appliquent qu'une fois le championnat
  terminé, aux meilleurs scores de manche, et seulement aux pilotes
  (`DISC§4.1`) ; les points retirés par pénalité se décomptent après.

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
**Un équipage est une seule ligne** du classement des pilotes : ses pilotes
ont toujours roulé ensemble, et le règlement réel leur donne la même place.

**Un pilote a un seul nom, le même partout** (accueil, classement, résultats,
retour de course, incidents, grille, messages en jeu) : « Vous » pour le
joueur ; sinon le nom saisi ; sinon celui que le jeu lui a donné — au retour,
dans ce lancement, ailleurs, dans le dernier de la saison — ; sinon le pilote
que sa livrée déclare ; sinon sa voiture. Deux lignes encore identiques se
distinguent par le numéro de leur livrée, à défaut par la livrée. Une ligne
porte la couleur de l'écurie, le nom, puis la voiture, sauf là où son nom tient
déjà lieu de celui du pilote.

**Avec des classes (§7.3), chaque classe a son classement** : la position
dans la classe se déduit du résultat général, et les points, la pole et le
meilleur tour se jugent dans la classe, avec le même barème pour toutes. Le
**classement général** n'existe que si le règlement le déclare. Classes de
voiture et catégories se combinent : une saison GT3 et GT4 en catégories a un
classement par classe de voiture et, dans chacune, un par catégorie.
Le classement n'est **jamais stocké** : il se calcule depuis les résultats et
les pénalités, comme le lien d'une session à son replay se calcule
(`RESULTAT§1`). Une pénalité ajoutée après coup change le classement sans qu'on
ait à rejouer quoi que ce soit.

Départage, dans l'ordre : nombre de victoires, puis de deuxièmes places, et
ainsi de suite ; puis meilleur résultat le plus récent.
Une victoire est une course principale gagnée ; un sprint n'en est pas une.

## 10. L'arbitrage

AC n'offre presque rien en matière de règlement sportif, et ses pénalités ne
servent plus : Pit Box le lance toujours sans elles (`DISC§5`).

### 10.1 Les trois moments

L'arbitrage suit la réalité, en trois moments décrits au `DISC§5` : pendant la
course par l'app Pit Box, après la course automatiquement d'après son journal,
et après la course par le joueur, qui juge les incidents listés sur l'écran de
résultat (`DISC§7.3`). Les trois produisent la pénalité ci-dessous.

### 10.2 La pénalité

```
pilote · session · type · valeur · motif · source
```

Types : temps ajouté, places reculées à l'arrivée, points retirés au
championnat, places de grille à la session suivante, disqualification,
comptage arrêté et tours perdus (`DISC§6.6`), ces deux-là ne venant que de la
course, jamais de la main.
Source : `manuel` ou `auto`.

Comment une pénalité change l'arrivée : le temps ajouté ne reclasse qu'entre
voitures arrivées dans le même tour ; les places perdues font descendre la
voiture, jamais au-delà de la dernière ; une disqualification la met en fin
de classement, sans points, comme un comptage arrêté, affiché « Non classé » ;
des tours perdus la font passer derrière celles qui en ont plus, et ses tours
menés se recomptent sans eux.
Sans pénalité de temps, l'ordre du jeu est gardé tel
quel.

Le motif est conservé et s'affiche dans le classement sous la ligne du pilote.
Une pénalité posée par l'app ou au retour est de source `auto`, et s'annule
depuis le bloc Incidents (`DISC§7.3`).

### 10.3 Par discipline

Les règles diffèrent par discipline — ce qui est un dépassement illégal en
Grand Prix ne l'est pas en stock-car. C'est le règlement qui porte les règles
arbitrées (`DISC§2`), et c'est pour cela que le §9.1 en fait une entité.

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

Les codes du sport passent avant ceux de l'ISO : `GER` est l'Allemagne, `SA` et
`RSA` l'Afrique du Sud — `SA` est l'ISO de l'Arabie saoudite, qui poserait le
mauvais drapeau —, `GB`, `UK` et *Great Britain* le Royaume-Uni. Au jeu part le
nom de la table d'AC quand il est résolu, la chaîne d'origine sinon.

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
- Le premier engagé du `.champ` est le joueur, comme dans CM.
- `surface` (l'état de piste de chaque manche) est un index dans une liste de CM
  dont l'ordre n'est pas établi : conservé, non appliqué.
- `pointsForPolePosition` et `pointsForBestLap` du sidecar, présents dans un
  championnat du corpus, vont au règlement.

### 11.8 Ce que l'import produit

Ce que la saison retient des manches : la valeur la plus fréquente de chaque
condition (heure, température, météo, tours) devient celle de la saison, et
seules les manches qui en diffèrent la surchargent — le corpus est uniforme
(§5.4), l'inverse donnerait 55 surcharges identiques. Des essais ou une
qualification à 0 minute dans les règles du `.champ` ne font pas de session.
Le barème devient le règlement livré qui a exactement ce barème, sinon un
règlement de l'utilisateur au nom du championnat. Les manches gardent l'ordre
du fichier, et les dates sont générées pour s'y conformer (§16). L'image est recadrée par
`previewCrop` à l'import et gardée en base.


Un championnat en **brouillon**, avec son rapport : les manches dont le circuit
manque, les voitures absentes, les écarts entre les deux fichiers, les
nationalités non résolues. Rien n'est corrigé d'office. L'utilisateur passe le
brouillon en actif quand il a réglé ce qu'il veut régler.

## 12. Stockage et export

Un championnat vit en base. Un fichier séparé obligerait à tout relire et tout
réécrire à chaque résultat, et c'est le classement qui en souffrirait.

Deux chemins, une seule extension. L'archive de bibliothèque (`EXPORT§`) porte
**tous** les championnats comme une partie de plus, à côté de la bibliothèque,
du classement, des sessions et grilles, des profils et des préférences. **Un
seul championnat**, pour le partager, part dans un `.pitbox` d'éléments
(`PITBOX§5.1`) avec son règlement et ses plans météo ; un règlement peut aussi
partir seul (`PITBOX§5.2`).

Ce qui part, ce sont des **références** : une manche désigne un circuit par son
identifiant, un engagé une voiture et une livrée par les leurs. À l'import chez
quelqu'un d'autre, elles se résolvent contre sa bibliothèque, et ce qui manque
s'affiche comme manquant. Aucun fichier jouable, aucun chemin de la machine
d'origine.

**Les plans météo référencés partent avec le championnat.** Sans eux, l'import
retombe partout sur la météo simple avec un `(missing)` (`METEO§12`).

**La partie voyage à côté de la base, pas dedans** : un fichier JSON et une
image par saison et par logo d'écurie. Une archive où seule cette case est
cochée ne contient donc aucune bibliothèque. Les plans qui partent sont ceux de
Pit Box ; un plan Pure reste un fichier du dossier de Pure. À l'arrivée, ce qui
est déjà là (même identifiant) garde la version de la machine, et le rapport le
compte ; les résultats perdent leur lien avec l'historique de l'autre machine.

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
| `CarInShowcase` | bloquant | la voiture d'un engagé est en vitrine (`ESPACE§`) : elle ne peut pas rouler, et ne compte pas comme contenu à télécharger |
| `TrackInShowcase` | bloquant | le circuit d'une manche est en vitrine |
| `SkinMissing` | avertissement | la livrée manque ; la voiture part avec une autre |
| `NoEntries` | bloquant | aucun engagé |
| `PlayerNotEntered` | bloquant | le joueur n'est pas dans la liste |
| `GridExceedsTrack` | bloquant | plus d'engagés que de places au départ |
| `TrackOutOfEra` | avertissement | l'année du circuit est à plus de dix ans de celle de la saison ; un circuit sans année ou une saison sans année ne disent rien |
| `FuelShortAi`, `FuelShortPlayer` | avertissement | sur l'allocation de carburant de la saison, les IA d'un modèle de voiture, ou le joueur, tomberont en panne sèche avant la fin : le nom de la voiture et le tour (`DISC§12.3`). Une course déjà courue ne dit rien |
| `FuelUnknown` | avertissement | une voiture tenue à cette allocation, joueur ou IA, dont les fichiers ne donnent pas la consommation : son nom, une fois par modèle |
| `TankShort` | avertissement | sans ravitaillement, le plein de la voiture nommée ne tient pas la course ; le tour de la panne est dit sur la manche (`DISC§6`) |
| `NoAiLine` | avertissement | des adversaires IA sur un layout sans tracé IA (`ai/fast_lane.ai`, celui du layout ou à défaut celui du circuit, cherché dans la version et ses couches actives, comme le jeu le reçoit) : le jeu ne sait pas les faire rouler. Un circuit qu'on n'a pas pu lire n'est pas signalé |
| `PointsShorterThanGrid` | information | le barème ne couvre pas toute la grille (§9.2) |
| `TeamWithoutEntries` | information | une écurie engagée n'a aucun pilote |
| `RoundOrderUndetermined` | avertissement | une règle de grille référence un résultat qui n'existe pas |
| `NoRounds` | bloquant | aucune manche |
| `ResultWithoutSession` | avertissement | un résultat ou une pénalité ne tombe plus sur une session de son type, après une réorganisation du week-end (§3) ; rien n'est effacé |
| `StartBeforePreviousEnds` | information | une heure de départ posée avant la fin calculée du départ précédent du même jour (§6) |
| `QualifyingByExitAsQualifying` | information | la qualification par sortie se court en qualification normale (§6) |
| `PrerequisiteMissing` | avertissement | une app ou un mod que le règlement demande manque ; la règle qui en dépend n'est pas arbitrée (`DISC§7.4`) |
| `CspTooOld` | avertissement | CSP absent ou trop ancien pour l'app Pit Box ; aucune règle de l'app n'est arbitrée (`DISC§6`) |
| `SettingAwayFromRuleset` | information | un réglage de la saison s'écarte du conseillé du règlement (`DISC§3`) |
| `PlayoffsInconsistent` | avertissement | la phase finale du règlement ne tient pas debout : pas de saison régulière ou rien après elle, personne de qualifié, une partie qui ne garde personne ou pas moins que la précédente, plus de courses que la phase (`DISC§4.9`) |
| `PlayoffsCalendarTooShort` | information | le calendrier ne tient pas une manche régulière et chaque partie : la saison se classe sans phase finale (`DISC§4.9`) |
| `HandmadeRulesetForPeriod` | information | un règlement fait à la main alors qu'un règlement livré correspond à la discipline et à l'année (`DISC§8`) |

Les anomalies météo viennent de `validate_weather_plan` (`METEO§10`), appelée
**une fois par lancement**, et rattachées à sa première session, et jamais une fois pour la saison : `WeatherContext`
dépend du circuit et la frise du nombre de tours. Un plan posé au niveau de la
saison est donc revalidé sur chaque lancement de chaque manche —
`PlanShorterThanLaunch` change de réponse entre trois tours au Nürburgring et
vingt à Roskilde.

### 13.1 La graine météo

Une manche qui référence un plan météo généré **stocke une graine**, et chaque
jour du week-end en dérive la sienne par `derive_launch_seed` (`METEO§5.5`),
depuis son rang parmi les jours qui courent : deux départs d'un même jour ont
le même ciel, et une manche convertie d'une version antérieure, où chaque
lancement avait son jour, garde les graines qu'elle avait. Sans la
graine, deux pilotes de la même manche ne courent pas sous la même météo ; sans
la dérivation, le sprint et la course du même week-end tirent exactement la
même. La validation refuse le premier cas (`UnseededGeneratedPlan`, bloquant en
championnat).

La graine du lancement, après dérivation, est archivée avec le résultat : une
manche est rejouable à l'identique.

## 14. Les écrans

**Une image montre la voiture du joueur, son circuit ou sa course, sinon elle
n'y est pas** : aucune illustration générique, rien de téléchargé. La liste,
l'accueil d'une saison et le retour de course partagent **un seul bandeau** :
le circuit à gauche, assombri et fondu vers le noir, la voiture du joueur à
droite dans sa livrée, le texte par-dessus à gauche. **Ce texte se lit sur
toute photo**, même blanche : au moins 4,5:1 de contraste.

- **La voiture** est l'image de l'onglet Plateau : la vignette régénérée quand
  l'option est allumée (`GRILLE§5.6`), sinon l'aperçu de sa livrée, sinon celui
  du mod. Ses bords se fondent. Absente ou sans aperçu, la silhouette de la
  discipline la remplace ; sans discipline, rien.
- **Le circuit** est la photo de son layout. Sans photo, son tracé sur le ciel
  de la manche ; absent de la bibliothèque, le ciel seul.
- **L'image propre au championnat** (§14.1) remplace la photo du circuit sur la
  liste et l'accueil.
- **Aucune image n'est agrandie au-delà de sa taille**, sauf comme arrière-plan
  flouté d'elle-même. Le bandeau n'attend aucune image et ne change pas de
  hauteur quand elle arrive ; une image illisible laisse la place à la suivante.

### 14.1 L'entrée

`Championnats` dans le rail, sous `Session`. **La saison en
cours** ouvre la liste, dans le bandeau (§14) : la prochaine manche, son circuit, ses jours et
leur ciel ; la place du joueur, ses points, son écart au premier de la table
qu'il suit (celle de sa classe en multiclasse) ; le dernier résultat d'une
course où il a pris le départ ; la progression en un trait. « Préparer la
manche » ouvre la manche, « Ouvrir la saison » l'accueil. C'est la saison
démarrée **lancée ou courue en dernier**, une manche passée comptant comme
courue ; aucune ne l'a été : la dernière modifiée.

Dessous, une carte par championnat, avec les images du bandeau : les autres
saisons démarrées, puis les brouillons, puis les terminées. Un brouillon dit
qu'il est prêt, ou **ce qui le bloque** — d'abord « Ta voiture n'est pas
installée » ; une saison en cours ne le dit que de sa prochaine manche ; une
terminée dit la place finale. Une saison dans le jeu garde
sa marque. La liste s'affiche sans attendre les images, et ne prépare aucune
météo : une météo que le jeu ne saurait pas jouer ne se voit que dans la
saison.

**Un seul bouton plein par écran** : celui du bandeau, ou « Nouveau
championnat » sans saison en cours. Sans aucun championnat, l'écran montre la
voiture dessinée de chaque discipline ; un clic ouvre l'assistant sur ses
saisons.

Un nombre s'écrit avec ce qu'il compte, au pluriel de la langue : « 23
manches », « 1 manche ».

### 14.1bis La création : l'assistant

Quitter l'assistant — « Championnats » ou une autre entrée du rail — ramène à
ce qu'on a demandé, et demande confirmation dès qu'une étape est passée.

« Nouveau championnat » ouvre un assistant à la place de la liste. **Cinq
étapes — discipline, saison, week-end et durées, plateau, calendrier —, et
chacune a un défaut** : enchaîner « Continuer » donne une saison courable.
Rien n'est créé avant « Créer le championnat » ou « Enregistrer en
brouillon », offert à chaque étape, qui crée le brouillon avec les choix faits
et les défauts des étapes suivantes. À gauche les étapes, chacune avec son
choix ou « À venir » ; à droite le récapitulatif, avec le tracé de la première
manche et, à la dernière étape, le nom, prérempli de celui du règlement. Le
championnat créé s'ouvre sur son premier onglet. **Une étape s'ouvre en haut**,
qu'on avance ou qu'on revienne ; fermer la fiche complète d'une voiture, elle,
rend l'étape où on l'avait laissée.

**Une voiture qui n'a pas l'essence de finir est dite avant la création**, dès
l'étape du week-end, où se règlent la durée et la consommation, et jusqu'à la
dernière : une ligne par voiture, toutes manches confondues. L'avis n'empêche
pas de créer ; la manche le redit, avec le tour de la panne, avant de lancer.

- **Discipline** : une tuile par discipline (sa voiture dessinée, son nom, ce qu'on y
  court, ce que Pit Box en livre, dont ses saisons réelles), plus **Mes
  règlements** et **Importer un .champ**. Défaut : le Tourisme. Un double-clic
  sur une tuile la choisit et passe à l'étape suivante.
- **Saison** : la frise est une seule rangée de bandes, une par ère ou série
  dans l'ordre de leur première année, puis « Aujourd'hui ». **Le temps y est
  compressé** : une bande est aussi large que ses années, jamais moins de
  quatre ; un trou de trois ans ou moins entre deux époques garde sa vraie
  largeur, un trou plus long devient une coupure de largeur fixe (≈ deux
  ans), « · · · » et sa durée (« 21 ans ») ; deux époques qui se chevauchent
  se suivent. Pas de repères d'années sur l'axe. Sous chaque bande, sur une
  seule ligne d'étiquettes qui ne déborde jamais de sa bande : son nom court,
  sans la discipline (« Groupe C », « Monde » ; aucun quand ses années
  suffisent), ses années, son nombre de saisons réelles ; le nom complet du
  règlement est dans la fiche. Un règlement qui couvre plusieurs années
  (`years` des données livrées) est une bande pleine ; sans saisons séparées,
  elle est sans points. **Une saison réelle qui hérite d'un tel règlement**
  (`DISC§2`, « Une saison datée ») reste dans sa bande : la bande ne se
  scinde pas, la saison y porte son icône à son année, et la bande a sa puce
  avant celles de ses saisons. **Une saison réelle** (qui livre son calendrier, son
  plateau ou ses durées, §7) a l'icône calendrier à la place de son point, sur
  la frise comme sur sa puce ; une légende au-dessus dit les signes.
  Choisir une bande choisit sa saison réelle la plus récente, sinon son
  règlement sur plusieurs années, sinon sa dernière saison ; ses années viennent en puces. **Les règlements sans
  année** forment la dernière bande, « Aujourd'hui », après un petit espace
  sans coupure, en pointillé, plus large qu'une saison seule, avec dessous
  « sans année » et leur nombre ; une discipline qui n'en a pas n'a pas cette
  bande. La choisir choisit son premier règlement, et ses règlements viennent
  en puces sous leur nom court ; leur fiche commence par « Inspiré des
  championnats qui se courent aujourd'hui » et dit qu'il n'y a pas de
  calendrier réel : Pit Box y propose les circuits installés les plus récents.
  Son encadré d'époque est `eras.<discipline>.today`. Sous la frise,
  l'encadré de l'époque choisie (son titre, son histoire, les voitures qui
  l'ont marquée, ce qui la rend différente à courir), des textes livrés époque
  par époque (`eras.<discipline>.<époque>`) : sans texte, pas d'encadré. Ils
  peuvent nommer des voitures, des marques et des championnats réels ; un nom
  de règlement, jamais. La fiche du règlement dit « Calendrier réel <année> »
  quand son calendrier est livré, et qu'une saison n'en a pas (Pit Box
  propose alors des circuits de l'époque). Défaut : la dernière saison réelle
  de la discipline, sinon la plus récente, sinon son premier format.
- **Week-end et durées** (une qualification à élimination y nomme Q1, Q2 et
  Q3, les manches sprint sont comptées, et la durée de la saison se lit à côté
  de celle d'une manche) : les séances du format conseillé, à la longueur
  réelle quand elle est sourcée (§7), sinon à celle du format ; une course
  sans distance sourcée court celle que conseille le règlement (`DISC§3`).
  Une manche réelle qui a sa propre longueur de course la court, à la part,
  et prend l'épreuve du règlement de cette longueur (`DISC§4.5`) ; une
  longueur en minutes se compte en distance, à 150 km/h.
  **La part** — réel, moitié, quart, sprint express (15 %), sur mesure de
  10 à 100 % — ne raccourcit **que les courses** (course, course sprint),
  jamais sous un tour. **Les essais** (réels : toutes les séances ; courts :
  une seule, la dernière avant la qualification ; aucun) et **la
  qualification** (réelle, courte) ont chacun leur choix, préréglé par la
  part et modifiable : réel → réels et réelle ; moitié, quart et sur mesure →
  courts et courte ; sprint express → aucun et courte. Une durée courte se
  compte en tours du circuit de la manche — **6 tours d'essais, 5 de
  qualification** (sortie, trois tours lancés, retour) — une partie d'une
  qualification à élimination (`DISC§9.4`) en compte quatre (sortie, deux
  lancés, retour), arrondis à la minute —, convertie en
  minutes arrondies aux 5 supérieures, sans jamais dépasser la durée réelle
  (ou celle du format). Une qualification sur un tour reste d'un tour ; une
  qualification en groupes (`DISC§14.3`) ou par pilote (`DISC§11.3`) prend la
  durée courte pour chaque groupe ou chaque pilote. Distances et durées
  courtes se calculent par manche, sur son circuit, à la création ; sans
  longueur lisible du tracé, sur un tour de 5 km. Une durée de roulage se dit
  estimée (une distance à 150 km/h), et « ≈ par manche » est la moyenne des
  manches prévues. Le temps qui passe suit le facteur inverse de la part,
  arrondi (×2 pour la moitié) ; l'usure et la consommation le suivent aussi,
  et chacun se détache d'un interrupteur (`SESSION§3.3`). Défaut : la moitié.
  Dans l'écran d'une manche, chaque durée reste libre.
- **Plateau** : le nombre de voitures par catégorie et la taille des écuries,
  d'après le plateau réel quand il est sourcé — les voitures des écuries dans
  la catégorie que le plateau réel ne compte pas à part ; dans un règlement
  sans catégories, les voitures comptées à part (les indépendants) restent sans
  écurie —, sinon dix voitures
  réparties à tour de rôle, en écuries de deux. Les écuries : créées et
  nommées d'après leur voiture (le défaut, sauf pour un règlement sans
  classement des écuries), reprises de la bibliothèque, groupées par saison
  (§4) — celles des saisons de la même discipline, « Toutes les écuries » à
  côté —, ou aucune. **Avec un plateau réel par classe**, l'étape propose un
  nombre par classe, chaque classe est tirée dans les voitures du vivier qui
  sont de cette classe (`§7.3`), et ses écuries ont la taille de sa classe ; le
  joueur compte dans la sienne (la première classe si sa voiture n'en a pas).
  Les catégories sont celles de la classe (§7) ; les voitures en plus du
  plateau réel prennent celle de ses écuries, et un joueur qui a choisi la
  catégorie d'une voiture hors écurie roule seul. **La catégorie du joueur**
  est par défaut celle des écuries de la classe de sa voiture (bronze en LMGT3
  2024), et la première du règlement sans plateau par classe ; il peut la
  changer. Le vivier par défaut est le premier qui n'en laisse aucune vide ; une classe sans voiture, installée ou dans le vivier choisi, est
  signalée et reste vide, sans bloquer — le récapitulatif le dit à la place de
  son nombre. « Remplir depuis la bibliothèque »,
  dans l'onglet Plateau, demande, tire et donne les catégories de même (§7.1). Les
  voitures conseillées disent si elles sont installées. **La voiture du joueur** est
  une voiture des classes du règlement quand il en déclare (une GT3 pour une
  saison GT3) : par défaut la première voiture conseillée installée, sinon
  celle de la discipline la plus proche de l'année de la saison. Son année
  suit son nom quand on la connaît. Elle se
  choisit dans la fenêtre d'une session (`SESSION§3`), ses filtres et sa
  recherche, avec les vignettes et « Correspond à la
  saison » coché par défaut (ce qui va avec la discipline et les classes du
  règlement, et de son époque, qu'un second interrupteur « Autres époques »
  ouvre), **de la plus ancienne à la plus récente** (sans année en
  dernier), la liste ouverte sur la voiture choisie, sinon sur la plus proche
  de l'année de la saison ; une voiture conseillée le dit. Décocher montre
  toute la bibliothèque, dans le même ordre. **Les adversaires**, dans cet ordre :
  voitures conseillées installées ; même voiture que le joueur, livrées
  différentes ; même époque (ce qui va avec la discipline, de l'année de la
  saison ou des dix ans d'avant, jamais d'après : une voiture plus récente
  n'avait pas encore couru ; une voiture sans année y entre aussi, après les
  datées, rien ne disant qu'elle est d'une autre époque, et la liste des
  voitures la marque « année inconnue » ; un curseur à deux poignées, affiché
  avec ce choix, règle ces années, voir plus bas) ; toutes époques (ce qui va avec la discipline) ; même catégorie
  que le joueur ; à la main. En saison à plateau par classe, « même époque » et
  « toutes époques » prennent aussi les voitures dont un tag nomme une de ses
  classes (les GT3 d'une grille d'endurance), aussi dans la fenêtre de la
  voiture du joueur, et ne comptent que les voitures d'une classe ; une classe
  dont les voitures et leurs livrées ne remplissent pas les places dit qu'elles
  se répéteront. **Chaque choix dit ce qu'il trouve** dans son
  libellé (« Même voiture · 12 livrées », « Même époque · 0 »), compté à
  l'ouverture de l'étape et quand la voiture du joueur change. **Un choix
  remplit les places quand ses voitures et leurs livrées y suffisent**, pas
  quand il a une voiture par place : quatre voitures et vingt-deux livrées font
  vingt et un adversaires tous différents. Une voiture sans livrée lue compte
  pour une place, celle du joueur pour ses livrées moins la sienne ; avec un
  plateau par classe, chaque classe compte les siennes. **Les voitures les plus
  proches de l'année de la saison sont tirées d'abord**, à année égale celles
  proches de la voiture du joueur en kg/ch (SPEC-classes.md §8) ; les voitures
  conseillées et celles choisies à la main gardent leur ordre. **Le curseur
  « Années » de « même époque »** va de dix ans avant à dix ans après la saison,
  sans dépasser l'année en cours (de la plus ancienne à la plus récente de ses
  voitures pour une saison sans année). Ses poignées partent de l'époque
  elle-même, les dix ans d'avant : une voiture plus récente que la saison
  n'entre que si le joueur l'ouvre. Les deux années sont comprises. Le nombre
  du choix, la grille montrée, les voitures écartées et le championnat créé les
  suivent ; la voiture du joueur reste la sienne. **Dès que les années ne
  couvrent plus toute l'époque, les voitures sans année connue sortent**, et
  l'étape dit combien ; elles reviennent quand les années la couvrent de
  nouveau. Régler les années retient « même époque », même si ses voitures ne
  suffisent plus : l'étape le dit et propose un autre choix. Changer de vivier
  ou de saison remet l'époque ; bouger une borne oublie les voitures mises à la
  main. Le curseur ne s'affiche pas sans voiture datée dans son étendue ; quand
  il y en a une, « même époque » reste ouvert même à zéro. **Le défaut
  n'est jamais un choix vide** : le premier, dans cet ordre, qui remplit les
  places ; sinon celui qui trouve le plus ; jamais « À la main ». **Un choix
  qui ne remplit pas les places le dit avant la création** — un vivier vide :
  seule la voiture du joueur courrait ; un vivier court : ses livrées se
  répètent — et propose de prendre le premier choix qui les remplit, en le
  nommant avec son nombre de livrées ; s'il n'y en a aucun, il dit combien de livrées
  différentes courront. Un plateau ne se crée jamais plus petit que demandé sans le dire.
  **En même voiture**, le joueur choisit sa livrée (la première par
  défaut), chaque adversaire en prend une autre, jamais deux fois la même tant qu'il en reste ; le vivier compte
  les livrées hors celle du joueur. Les livrées d'une même écurie se suivent
  et forment ses écuries, nommées d'après elle : l'écurie est celle que
  déclare la livrée (`team` de son `ui_skin.json`), sinon son nom de
  dossier sans les numéros ni la lettre d'ordre en tête
  (`a_33_Red_Bull_Racing_Honda_RB16B` → « Red Bull Racing Honda RB16B ») ;
  l'écurie du joueur d'abord, sa livrée en tête ; puis les écuries assez
  fournies pour une écurie du plateau, dans l'ordre des dossiers à partir de
  celle du joueur, en reprenant au début ; puis les livrées restantes à la
  suite. Choisir une livrée d'une vraie écurie de la saison place donc les
  écuries qui la suivent dans les dossiers, souvent celles de la même série.
  **Une écurie = une voiture.** Chaque écurie prend la voiture suivante du
  vivier, dans l'ordre du choix, et autant de ses livrées que de places ;
  celle du joueur vient d'abord, avec la sienne. Quand toutes les voitures
  sont sorties, une autre écurie reprend la même avec les livrées suivantes,
  d'abord une voiture qui en a assez pour elle. Une écurie à court de livrées
  se complète avec la voiture du vivier la plus proche de la sienne, en année
  puis en kg/ch. Une saison par classes suit la règle dans chaque classe ; les
  voitures hors écurie, et toutes les voitures d'une saison sans écuries, sont
  prises tour à tour dans le vivier (§7.1).
  **L'étape montre la grille qui sera créée**, livrée par livrée : une carte
  par écurie (couleur et nom, année, image de la première livrée, voiture,
  nombre de livrées, voiture qui complète), puis les voitures hors écurie, une
  carte par voiture ; par classe quand le plateau l'est. « Ajouter une écurie »
  en met une de plus, sauf dans un plateau par classe. Dessous, **les
  voitures écartées et leur raison** : « Une autre catégorie » (une voiture des
  mêmes familles que la discipline, d'une classe qu'elle n'accepte pas, de la
  même époque sauf pour « Toutes époques » ; pas dans une saison par classes,
  où elle n'aurait pas de place, ni à la main ou en même voiture), « Plus
  d'écurie libre » (du vivier, sans place). Un clic la fait entrer à la place
  de la dernière écurie qui n'a pas été choisie à la main, jamais celle du
  joueur. Remplacer la voiture d'une écurie ne change qu'elle ; dans une
  saison par classes, par une voiture de sa classe. Changer de vivier ou de
  saison oublie ces choix. Les nombres sont derrière « Changer les nombres… ».
  À droite, **la fiche rapide** de l'écurie choisie, celle du joueur d'abord,
  prend la place du récapitulatif : image de la livrée, nom, année, puissance
  et poids déclarés, puis le pilote et la livrée de chaque place ; ce que les
  fichiers ne disent pas est dit « Non déclaré ». On y remplace la voiture ou
  on court pour cette écurie.
  **Le plateau s'explique.** Une saison au plateau réel le rappelle en une
  ligne (chaque classe avec ses équipes et ses voitures seules) et propose
  « Revenir au plateau réel » dès qu'un nombre en diffère. Une ligne par
  classe : sa couleur (`--txt`, `--blue`, `--orange`, distinctes aussi par
  la clarté), son nom, une phrase qui dit ce qu'elle est quand elle est
  écrite, son nombre, ses barrettes groupées par écurie et, dessous, les
  voitures installées de la classe et la forme qu'elle prend ; une classe sans
  voiture installée le dit sous le vivier, en jaune, avec une recherche web. La voiture du
  joueur porte sa classe. Sous la catégorie du joueur, un encadré en deux
  colonnes : en vrai (le classement FIA des pilotes, ce que les classes du
  règlement imposent — un pilote d'une catégorie par équipage, celui qui
  qualifie —, une ligne par catégorie, les textes de l'infobulle de sa
  pastille) et dans Pit Box (le niveau des IA et leur pastille, la catégorie
  du joueur). Un choix d'adversaires qui ne trouve rien est grisé (sauf « À la
  main », et « même époque » quand son curseur peut encore s'ouvrir à une voiture) ; une ligne sous la rangée dit ce que donne le choix courant (le
  nombre de voitures, leurs années) ou pourquoi il est vide. **Le niveau et
  l'agressivité des adversaires** (§7.1) sont deux curseurs, chacun avec son
  mot (Débutant, Intermédiaire, Confirmé, Très rapide ; prudents, normaux,
  combatifs) ; leur défaut est celui que le règlement conseille à la saison.
  Avec des catégories de pilote, le niveau décale toutes les plages ensemble
  (bornées de 70 à 100) et les montre ; chaque adversaire est créé au milieu
  de la plage décalée de sa catégorie, et la saison prend le niveau choisi et
  garde le décalage (§7.3).
- **Ce qui va avec une discipline** est une table des données livrées
  (`fits.json` de la crate) : les catégories de circuit acceptées, les
  classes du catalogue acceptées (SPEC-classes.md §7), un niveau de circuit
  minimal pour le Grand Prix (SPEC-classes.md §10.2). Communes à toutes : les
  catégories qui écartent un circuit entier (touge, freeroam, a2b, rally,
  rallycross, hillclimb, test), celles qui ne disent qu'un tracé d'un vrai
  circuit (drift, drag : le circuit reste s'il porte aussi une catégorie
  acceptée), et les mots qui écartent un tracé ou un circuit par son nom
  (drift, freeroam, 2way, drag, touge). Une voiture va avec la discipline si
  sa classe est une de celles qu'elle accepte.
- **Calendrier** (la météo s'y règle avant la liste des manches ; la distance
  quitte les lignes quand elle est la même partout ; quand des manches manquent
  de places au départ, l'alerte les nomme et propose de changer de circuit ou
  de réduire le plateau) : court, mi-saison ou saison complète (le calendrier réel,
  sinon les résultats retenus, sinon dix manches). Une manche dont le tracé a
  moins de places au départ que le plateau le dit, sur sa ligne et au-dessus
  de la liste ; créer reste permis, la manche est bloquée au lancement
  (`GridExceedsTrack`). Le calendrier réel est pris
  à intervalles réguliers sur la saison, chaque manche sur son circuit
  installé — la plus proche édition de la saison, son layout par le nom de la
  source, sinon son layout par défaut, sinon celui dont le nom dit Grand Prix
  (« gp », « grandprix »), sinon le tracé complet (« full »), sinon le plus
  long, sinon le premier quand aucune longueur n'est connue —, ou sur un circuit installé pas encore pris, marqué « à la place
  de … ». **Une manche dont la source nomme le layout le court** : une
  édition qui l'a passe avant une plus proche qui ne l'a pas ; un circuit
  installé sans lui (Brands Hatch sans Indy) court son layout par défaut,
  marqué « à la place de Brands Hatch Indy ». Le « Grand Prix » d'une source
  est le « gp » d'un mod, et le tracé unique d'un circuit qui n'en nomme
  aucun ; un circuit dont le nom porte le layout (« Silverstone
  International ») l'a, sauf le Grand Prix (le « GP » du nom d'un mod ne dit
  pas un tracé). Un layout se reconnaît à ses mots, pas à un bout de mot
  (« International » n'est pas « National »), le moins chargé d'autres mots
  d'abord (« gp » avant « gp_short »). Ces mots sont ceux de son dossier, de son
  dossier sans le début commun à tous les layouts du circuit (« gp » dans
  `suzukagp`, à côté de `suzukaeast`), ou de son nom affiché sans les mots que
  tous ses layouts partagent. Remise à la main sur son circuit, une manche reprend
  le layout de la source s'il l'a. **Limite connue** : un nom de layout ne
  dit pas son époque (Silverstone International d'avant 2010 n'est pas celui
  d'après) ; une édition récente qui porte le nom passe donc devant l'édition
  d'époque qui ne le porte pas. **Chaque manche garde sa date réelle**, même sur un autre circuit
  (la météo réelle la lit, §5.5). **Un circuit installé se reconnaît par ses mots** : sans les
  années, les numéros ni les mots génériques (circuit, international,
  autodromo, de…), les mots du nom le plus court se retrouvent tous dans
  l'autre, ou les deux noms commencent par le même mot d'au moins quatre
  lettres (« Spa » pour « Circuit de Spa-Francorchamps », « Monaco 2020 »
  pour « Circuit de Monaco ») ; un mot générique seul ne rapproche jamais
  deux circuits. **Un circuit renommé se reconnaît aussi par ses autres
  noms**, une table livrée (`track_aliases.json` de la crate : Lusail et
  Losail, Algarve et Portimão…), **et par le nom qu'un créateur de mods
  donne à sa reproduction** (`mod_names`, à part des vrais noms : VRC publie des
  reproductions sous des noms inventés). **Une
  entrée n'y entre que si le créateur dit lui-même quel circuit son mod
  reproduit** — la description de son `ui_track.json`, la page de son mod à la
  boutique —, avec cette source et le créateur à côté ; jamais une
  ressemblance devinée sur un tracé, un nom de lieu ou des coordonnées. Le
  rapprochement ne change pas : la table lue par l'assistant porte les deux
  sortes de noms. La Nordschleife est un autre circuit que le
  Nürburgring : l'un ne répond jamais pour l'autre. Une manche réelle dont le circuit n'est
  pas installé propose une recherche web de ce circuit, comme le contenu
  manquant (§5.2) : Pit Box ne tient aucun lien de circuit. Parmi plusieurs éditions installées, la
  plus proche de la saison, l'année d'un circuit qui n'en a pas étant celle
  que porte son nom (« Monza 1966 ») ; une édition sans année passe avant une
  édition à plus de dix ans. **Un circuit à plus de dix ans de la saison** le
  dit sur sa ligne (« Circuit de 2026 »), sans rien bloquer ; la validation de
  la saison le redit (`TrackOutOfEra`). Sans calendrier réel : les circuits installés les plus proches de
  l'année de la saison, ceux sans année ensuite. Un circuit proposé, ou mis à
  la place d'un autre, est toujours accepté par la discipline, sur un tracé
  accepté ; s'il n'y en a pas assez pour le nombre de manches, l'étape le dit
  et le calendrier a moins de manches plutôt qu'un circuit qui ne va pas. La
  première date est celle de la première manche réelle, la suite à la cadence
  de la saison (§5.6). **Chaque ligne** dit le circuit, le nom d'affichage du
  layout (jamais son nom de dossier ; rien pour le layout principal), la
  longueur de sa course (sa durée ou sa distance, à la part choisie), son état
  et sa date, puis « Changer » et « × ». « Changer » ouvre sous la ligne une
  recherche et des suggestions prises au même filtre que la liste proposée,
  chacune avec sa raison (même pays, de l'époque, va avec la discipline, déjà
  au calendrier — en dernier) ; la manche garde sa date et la manche réelle
  qu'elle remplace. Une manche sans circuit a une bande jaune (choisir un
  autre circuit, chercher sur le web). « × » retire la manche ; « + Ajouter
  une manche » en ajoute une à la fin, datée à la cadence après la dernière,
  recherche ouverte. Changer de longueur repart de la liste proposée, ce que
  l'étape dit dès qu'une manche a été modifiée. **La bibliothèque est relue**
  chaque fois que l'étape s'affiche et quand la fenêtre revient sur elle : un
  circuit installé entre-temps est proposé. Une manche modifiée à la main garde
  ce que la main a choisi ; une manche réelle encore sans son circuit
  (manquante, ou un circuit mis à sa place par l'assistant) prend le sien dès
  qu'il est installé. Quand les manches ont des
  longueurs différentes, le récapitulatif les dit (« 6 h ×5, 1 812 km, 24 h »)
  au lieu d'une moyenne. **La météo**, trois cartes, chacune avec un petit ciel
  (`WeatherAmbience`) et sa phrase : fixe (un même ciel, une température de
  l'air et une heure de départ, choisis là : les conditions par défaut de la
  saison, §5.3 ; défaut : ceux que conseille le règlement, le ciel conseillé étant allumé sur
  l'option de cette installation qui le rend), tirée par manche
  (un plan généré par intention — sec, variable, humide, `METEO§5` —, posé sur
  chaque manche, qui le tire sur sa graine ; l'étape montre un tirage
  d'exemple, un ciel par manche, du générateur lui-même), réelle (les archives
  au lieu et à la date de chaque manche, pour une saison datée ; une manche
  remplacée garde la météo de sa date réelle). **Défaut : réelle quand la
  saison est datée et que toutes les manches qu'elle aura sont passées**
  (la veille UTC au plus tard, §5.5), fixe sinon. Le défaut suit le calendrier
  tant qu'aucune carte n'est cliquée ; un choix fait à la main ne cède qu'à un
  changement de règlement. **Étaler sur le week-end**, un interrupteur sous la
  météo, suit ce choix : allumé en météo réelle ou tirée, chaque jour ayant
  son ciel ; éteint en météo fixe, où tout s'enchaîne le jour de la course
  autant que le jeu le permet. Réglé à la main, il ne suit plus la météo. Il
  n'est pas proposé quand le week-end tient en un jour (l'ovale). Pas de plan à l'échelle de la
  saison. Une ligne dit ce que l'installation permet, d'après la détection de
  la météo (`METEO§3`) : sans CSP un seul ciel, avec CSP la pluie, et Pure
  dont les plans se choisissent manche par manche.
### 14.2 L'écran d'un championnat

En-tête : nom, la pastille de son temps (§3.2) — « Brouillon », « Manche 2
sur 3 », « Terminé » —, chiffres de la saison, les puces du règlement — qui
ouvrent l'écran Règlements (`DISC§7.1`) —, la barre de progression ; puis
« Revenir au brouillon » tant que la saison le permet, ou « Rouvrir » pour une
saison terminée.

**Les onglets suivent le temps.** Brouillon : **Préparation**, **Calendrier**
(le §5), **Plateau** (les engagés, §7), **Réglages**. Lancé ou terminé :
**Saison**, **Calendrier**, **Plateau**, **Classement**, **Réglages**. **L'écran s'ouvre
toujours sur le premier onglet**, et sur le premier encore quand le temps
change sous lui. Réglages vient en dernier : on y va pour changer quelque
chose, pas pour savoir où en est la saison.

**L'onglet Préparation** est la liste des vérifications avant le départ, une
ligne chacune avec son état (fait, à regarder), ce qu'elle a trouvé et son
geste : règlement, week-end, plateau, calendrier, contenu manquant, puis chaque
anomalie de la validation (§13) qu'aucune n'a prise ; une note (niveau
information) n'est pas un point à regarder. **Les anomalies de même nature
font une seule ligne**, avec les manches concernées et un seul geste : ouvrir
la manche, ou le calendrier quand il y en a plusieurs. La météo réelle a la
sienne : combien de manches restent à lire, l'avancement pendant la lecture,
la raison des échecs, et « Tout lire ». Le titre compte ce qui reste à
regarder (« Presque prêt : 2 points à regarder »). À côté, **« Démarrer la
saison »**, le seul bouton plein de l'écran : il rend la saison active et ouvre
la manche 1, sans texte qui explique ce qu'il fige (§3.2 se voit ensuite aux
champs grisés). Il est désactivé,
avec sa raison, sans manche ou quand la manche 1 ne peut pas courir ; une
manche suivante bloquée ne l'empêche pas.

**L'onglet Saison** est l'accueil d'une saison lancée : en tête le bandeau de
la prochaine manche — son nom, son circuit, ses jours avec leur ciel, l'heure
et la longueur de ses courses, un jour sans course étant dit au ciel de sa
première séance — et « Préparer la manche », le seul bouton
plein de l'écran, qui l'ouvre ; puis le calendrier en une rangée de cartes
(§5.1), ouverte sur la prochaine ; puis le classement des cinq premiers, et du
joueur s'il est plus loin, avec ce que chacun a gagné ou perdu et le lien vers
l'onglet Classement ; à côté, la dernière manche courue — ce que le joueur a
fait à chaque course, sa place au championnat avant et après —, avec le lien
vers ses résultats. Une saison terminée garde le bandeau, à son dernier
circuit : le titre ou la place finale, les points, les victoires, les podiums ;
puis le podium du titre. En multiclasse, la place et les points de la dernière
manche sont ceux de la classe du joueur ; sans classement général (§9.3), le
classement et le podium aussi, et leur titre nomme la classe.

**L'onglet Réglages** porte les réglages de saison du §5.3, en trois sections
choisies à gauche : **La saison** (identité, image, règlement et son écart,
`DISC§7.2`, report des pénalités de grille, dates du §5.6, adversaires),
**Chaque manche** (ce dont une manche hérite tant qu'elle n'a pas posé la
sienne : week-end, étalement du §6.3, grille, inversion de la seule seconde
course, 107 %, météo, conditions) et **Musique** quand elle est allumée
(§14.6). **Un réglage par ligne** : son nom, sa valeur en clair, d'où elle
vient, puis de quoi le changer — un interrupteur reste dans la ligne, les
autres contrôles s'ouvrent dessous. Sous « Chaque manche », la ligne dit
combien de manches ont leur propre valeur. Les durées de la saison ne valent que pour une séance sans durée propre : la ligne dit combien de manches restant à courir elles touchent et, quand elles n’en touchent aucune, le réglage est figé et renvoie au week-end de la manche. Un réglage figé garde sa raison.
La source de l'usure et du carburant (§5.3) est dans la ligne de leurs taux, qui
donne la valeur que le jeu reçoit.
Les *Adversaires* (niveau et agressivité, chacun « centre ± écart ») sont ceux
de la saison ; un engagé hérite d'eux tant que l'onglet Plateau ne lui en
donne pas d'autres.

**Une seule largeur** pour les écrans de championnat (la liste, un championnat,
une manche, les règlements, le retour de course, l'assistant) : 1 320 px.

**L'en-tête d'un championnat** garde à portée le geste de son temps (revenir en
brouillon, rouvrir) ; l'image, la copie, l'export et la suppression sont dans
son menu « ··· ». Le rang et les points qu'il annonce sont ceux de la table que
suit le joueur (celle de sa classe dans une saison à classes), comme sur
l'accueil et le bilan.

**L'onglet Classement** montre, pour chaque pilote, sa place et ce qu'il a
gagné ou perdu depuis la manche précédente, ses points et son retard sur le
premier, ses victoires, puis une colonne par manche **courue**. « Places »
ou « Points » dit ce que ces colonnes montrent. Une victoire et un podium de
course principale s'y voient à leur cadre, plein ou vide, pas à la seule
couleur. Quand les manches débordent, le pilote et ses points restent en vue
et la table s'ouvre sur la plus récente. Une phase finale qui remet les points
à zéro (`DISC§4.9`) n'affiche pas de retard là où les points ne suivent plus
les places.

**Un brouillon n'a pas d'onglet Classement** : il n'a rien couru — il devient
actif à son premier lancement (§3) —, donc chacun y serait à zéro point.

### 14.3 L'écran d'une manche

Les flèches de l'en-tête mènent à la manche précédente ou suivante. L'ordre du
calendrier ne se change pas ici : il suit les dates, et une manche se déplace
en la faisant glisser dans le calendrier ou en changeant sa date (§5.7).

**En tête, ce qu'est la manche** : son rang, sa date avec le jour de la
semaine, son circuit et son layout, et son format de week-end. « Régler le
week-end… » ouvre son réglage ; le menu « ··· » porte « Supprimer la manche »,
éteint avec sa raison une fois la manche entamée (§3.2).

**Puis le week-end en frise, qui se lit et ne se règle pas** : une colonne par
jour, toutes de même largeur et de même hauteur. Une manche sur un seul jour a
une seule colonne, ses séances côte à côte. Le mot « lancement » n'apparaît pas
à l'écran : on y voit des séances, reliées d'un trait quand le jeu les
enchaîne. Chaque jour porte :

- son nom (jour de la semaine, ou « Jour −n » pour une manche sans date) ;
- son ciel, la bannière d'ambiance de l'écran de session (`SESSION§3.3`),
  mêmes règles : la météo du jour, à l'heure de son premier départ, sur la
  course du soleil du circuit à la date du jour — une journée générique quand
  elle est inconnue. Ni vent ni saison : une manche n'en porte pas. Une météo
  réelle se nomme par le ciel de son départ, et son plan se lit sur la
  bannière ;
- ses séances en lignes, dans l'ordre : heure, nom, durée. Une heure que
  personne n'a réglée dit au survol si elle est typique ou celle de la saison
  réelle (§6.3) ; celle d'une séance enchaînée est calculée, « ≈ hh:mm ».
  Plusieurs séances de la même sorte sont numérotées, ici comme dans la barre
  d'action et les résultats ; dans un week-end sprint, la qualification qui fait
  la grille du sprint s'appelle « Qualification sprint » et ne compte pas dans
  les numéros, sauf quand elle est la seule de sa sorte ;
- sous une course, sa grille, son « arrivée ≈ » et ce qu'elle paie ; ses
  autres règles se déplient (« Les n règles de course », `DISC§7.5`). Le
  format dit « En n groupes de m » quand ses qualifications se courent en
  groupes.

**Une qualification éliminatoire est un seul bloc** (`DISC§9.4`) : la durée
totale, puis Q1, Q2 et Q3 avec leur heure, leur nombre de voitures et leur
durée. Chaque partie porte sa marque et ouvre son résultat.

Une séance courue ou simulée porte sa marque (✓ et la place du joueur,
« simulé ») et ouvre son résultat ; une séance passée (§14.4bis) le dit ; la
prochaine est bordée de rouge, celle en piste et l'interrompue ont leur marque.

**« Régler le week-end… »** ouvre le choix du format, puis les jours et leurs
séances, dans une fenêtre tenue en haut de l'écran : une séance retirée, la
croix de la suivante vient sous le pointeur. Chaque changement s'enregistre aussitôt. Tant que les départs d'un
week-end qui vient de gagner ou de perdre une séance ne sont pas relus, la
frise montre l'ancien et rien ne se règle ni ne se lance. Tant que ceux d'une
séance changée de jour ne le sont pas, la fenêtre attend aussi : un second
réglage la remettait à son ancien jour.

- **Le format** : un modèle (§6.1), ou « Revenir au week-end de la saison »
  quand la manche en a un à elle : elle reprend les horaires réels de sa date,
  si le règlement les connaît. Sur une manche entamée, il prévient que ses
  résultats seront effacés (§3.2).
- **Un jour** se déplace entier, avec ses séances et ce qu'il surcharge, sans
  jamais passer un jour voisin ni dépasser le jour de course, tant qu'aucun de
  ses départs n'a couru.
- **Une séance** change de durée, de jour — entre celui de la précédente et
  celui de la suivante, jamais après la course — et d'heure, entre la fin de
  la précédente et le départ suivant ; une heure hors de ces bornes y est
  ramenée. Les bornes suivent l'heure qu'on vient de saisir sur une voisine.
  Une séance déplacée part seule : celle qui la suivait garde son jour et son
  heure. Une course a sa règle de grille.
- **« Lui donner son heure »**, sur une séance enchaînée, dit d'abord ce que
  ça coûte — le jeu redémarre, et pour une course dont la grille venait du
  jeu, c'est Pit Box qui la fait. C'est, avec le changement de jour, le seul
  geste qui sépare deux séances ; « Enchaîner à la précédente » fait
  l'inverse. Une marque de redémarrage sépare deux départs du même jour.
- **Ajouter et retirer une séance** se fait tant que la manche n'est pas
  entamée. Une séance courue ou en piste s'y lit sans se régler.

Modifier une séance d'une manche qui suit la saison lui fait prendre le
week-end comme le sien, jours et heures compris, pour que rien ne bouge sous
le geste (§6.3).

**Sous la frise, une seule barre d'action**, celle de l'état de la manche :

- **la suivante** : les séances du prochain départ et « Courir » nommé d'après
  elles ; « Passer les essais » quand le départ commence par des essais et
  qu'une séance plus tardive peut partir (§14.4bis), « Passer la
  qualification… » quand il en contient une (§14.4bis), « Simuler sans moi… »
  pour une course (§14.4ter) ;
- **en piste**, tant que le jeu tourne sur un départ de la manche : depuis
  combien de temps, l'arrivée attendue, et « Revenir au jeu », qui le ramène
  au premier plan. La saison en piste porte la même marque dans la liste des
  championnats ;
- **interrompue**, quand le dernier départ s'est terminé sans résultat ou sur
  une course arrêtée avant le drapeau : la raison, « Relancer la séance », et
  l'issue de repli — la grille au classement, ou la simulation ;
- **terminée** : « Manche suivante ».

Quand ce qui va partir, ou repartir, finit sur une qualification sans course
derrière, la barre dit de quitter le jeu à la fin de la qualification
(`DISC§9.2`). C'est le seul endroit de Pit Box qui le dit ; en jeu, l'app le
rappelle.

**Les résultats n'ont de bloc qu'une fois une séance courue**, sur toute la
largeur : un onglet par séance courue, la plus récente d'abord, et **une seule
table, la même qu'au retour de course** (§14.4) :

- **une course** : place, places gagnées ou perdues depuis le départ, pilote,
  voiture, écart au premier, meilleur tour, points. L'écart est en secondes
  dans le même tour, en tours au-delà, pénalités de temps comprises ; un
  abandon dit son tour, et le premier le nombre de tours courus ; le joueur
  est « Non partant » d'une course tirée sans lui. La place de
  départ vient de la grille réellement partie, celle que Pit Box a envoyée ou
  celle que le jeu a faite ; une course simulée n'en a pas, et la colonne reste
  vide ;
- **une qualification** : place, étape atteinte (Q1, Q2, Q3) si elle est
  éliminatoire, pilote, voiture, écart au meilleur tour, tours, meilleur tour.
  L'onglet d'une étape continue avec les voitures éliminées avant elle ; des
  essais ont la même table, sans étape.

Le meilleur tour de la séance se distingue. Une pénalité se lit sous sa ligne ;
« Ajouter une pénalité » est dans le menu « ··· » de la ligne, qui s'ouvre et
se choisit aussi au clavier et à la manette. « Recourir cette séance… »
efface, après confirmation, le résultat et les pénalités de son
départ (§14.4bis), sauf dans une saison terminée, qui garde ses résultats
(§3.2).

**Dessous, trois blocs côte à côte, en résumé** : l'épreuve (nom, date,
circuit, layout, figés une fois la manche entamée), la météo et les conditions.
« Modifier » ouvre un bloc sur toute la largeur, au-dessus des autres ;
« Terminé » le referme. Une météo réelle en cours de lecture, ou qui n'a pas pu
l'être, se dit sans ouvrir le bloc. Cliquer un jour de la frise choisit ce que
la météo et les conditions règlent : ce jour, les autres estompés, ou le
week-end entier quand aucun n'est choisi — « Séances à venir » une fois la
manche entamée, car une séance courue garde les conditions qu'elle a eues.
Chaque valeur dit d'où elle vient (saison, manche, jour). La météo héritée se
lit comme sa valeur (« Saison : Clair, 22 °C, départ 14:00 ») avec « Changer
pour cette manche » (ou ce jour) sur place, qui la copie pour qu'elle se
règle ; une météo propre à la manche dit « Cette manche : … » et « Revenir à la
saison ». Un jour entièrement couru se lit (« Voir ») sans se régler, et le
bloc météo ouvert garde sa hauteur pendant la lecture d'une météo réelle.

**L'écran ne montre que ce qui demande un geste** : un avertissement ou ce qui
bloque. Une note de la validation (niveau information, §13) n'y paraît pas.

**Une course sans historique ni simulation n'a pas de durée estimée.** Le
tour se simule sur la spline de l'IA (`METEO§2.2`) ; sans spline ni rapport
poids/puissance, ce qui arrive à l'import, la course est indéterminée
(`RaceDurationUnknown`) : l'agenda laisse sans heure son arrivée et les
séances enchaînées après elle. Cet état n'est
pas dégradé, c'est le premier qu'on voit — il doit être soigné.

### 14.4 L'écran de résultat

Au retour du jeu après un lancement de manche, l'écran de résultat est **celui
du championnat**, pas celui d'une session (`RESULTAT§4`) : le rail y montre
Championnats, et la colonne de session, dont la voiture et le circuit ne sont
pas ceux de la manche, est masquée. Le classement du jeu n'y figure pas : c'est
celui d'un Quick Drive, sous les noms des livrées, avec la course d'un tour qui
clôt une qualification seule (`DISC§9.2`). L'écran montre, dans l'ordre :

- **le bandeau** (§14), au circuit couru et avec la voiture du joueur : la
  manche, la voiture, le circuit, la date et les conditions, puis ce que donne
  la dernière séance du lancement — la place, les places gagnées depuis le
  départ, les points ; pour une qualification, l'écart à la pole et l'étape
  atteinte ; pour des essais, l'écart au meilleur tour ; « Aucun temps » sans
  tour valable, ici comme dans la table ; l'abandon et son tour —, et sa place au championnat avec ce qu'elle a gagné ou perdu ;
- **à droite du bandeau, la suite** : la barre d'action de la manche (§14.3),
  qui porte le seul bouton plein de l'écran — le départ suivant, la séance à
  relancer ou à simuler (§14.4ter), ou la manche suivante. La saison finie,
  c'est « Retour à la saison ». La saison est relue à chaque retour, avant que
  la barre s'affiche : elle ne propose jamais une séance déjà courue, et rien
  ne part tant que le résultat attendu peut encore arriver ;
- **les séances du week-end en onglets**, chacune avec la place du joueur,
  dans la table des résultats (§14.3), celle qu'on vient de courir ouverte ;
  une séance à venir se voit sans s'ouvrir. Tant que le résultat peut encore
  arriver, « Lecture du résultat… » ; après une dizaine de secondes, un
  lancement sans résultat le dit, séance nommée, même si la manche en a
  d'autres de courues, et la barre d'action se libère. Une lecture qui échoue
  compte comme un essai ; si la dernière échoue, l'écran dit pourquoi, et non
  qu'il n'y a pas de résultat ;
- **un onglet Grille**, celle que la qualification donne à la course suivante
  de la manche, quand Pit Box la construit (§8.3), avec les voitures que le
  règlement en écarte (107 %, `DISC§9.3` ; placées d'avance, `DISC§13.3`).
  Quand le jeu la construit lui-même au lancement de cette course, rien ;
- **à côté, le classement après la séance**, celui de la classe du joueur quand
  la saison en a : les dix premiers et le joueur, les places prises et les
  points marqués ;
- **sous lui, les incidents** (`DISC§7.3`), ce qui reste à juger d'abord, les
  pénalités données ensuite ;
- le replay et les screenshots, comme pour toute session.

Les noms sont partout ceux du championnat ; un pilote « Auto » y prend le nom
que le jeu lui a donné dans ce lancement (celui de la livrée, le plus
souvent), à défaut celui de sa voiture. Dans les séances, la grille et les
classements, la voiture est dite à côté du pilote, le joueur compris, sauf
là où son nom tient déjà lieu de celui du pilote. Une session de
championnat rouverte depuis l'historique garde l'écran d'une session.

Les pénalités s'ajoutent depuis la manche, ligne par ligne ; l'écran de résultat
y mène. **Recourir** un lancement remplace son résultat ; ni « Encore » ni « Modifier » de l'écran de
résultat ne sont proposés pour un championnat, qui se relance par la barre d'action de la manche.

### 14.4bis Le lancement

Une manche se lance par l'écran de session : les réglages du joueur pour la
course (aides, dégâts, carburant, pilote) en sont la base, et le championnat y
pose ce qu'il décide — voitures, grille, sessions, conditions, ballast,
restrictor. La session est enregistrée dans l'historique comme toute session,
et son résultat va aussi à la manche, y compris quand il n'arrive que par la
copie de CM. Une manche dont la validation bloque ne se lance pas. Une
température non fixée suit la météo, comme sur l'écran de session.

**Un départ peut partir d'une de ses séances plus tardives** : « Passer les
essais », ou « Grille au classement » quand la qualification n'a rien donné —
la course part alors du classement (§8.1). Le jeu démarre à l'heure où cette
séance aurait commencé ; les séances passées restent sans résultat. Un départ
resté sans résultat est **passé** dès qu'un départ suivant de la manche a
couru : la manche est courue sans lui.

**« Passer la qualification… »** vaut une qualification abandonnée sans temps :
le joueur est classé dernier et n'en marque aucun point, les IA sont classées
par un tirage selon leur rythme, le résultat porte la marque « simulé », et la
course reste à courir — y compris dans le même départ, dont les essais sont
alors passés aussi. La grille suit la règle de la course (§8) : le joueur part
dernier partout où elle suit la qualification, dernier de sa classe ou de son
groupe quand elle les sépare. Les étapes restantes d'une qualification
éliminatoire (`DISC§9.4`) se passent ensemble ; deux séances dont on garde le
meilleur temps se passent une par une. Les IA n'ont de temps que si une
qualification de la manche en a déjà donné : sinon seul leur ordre est tiré, un
temps inventé fausserait la séance suivante. Refusé pendant que le jeu tourne.

**« Passer cette manche… »**, sur la manche et à l'accueil d'une saison en
cours, tire toutes les courses qu'il lui reste, dans l'ordre, comme une course
simulée (§14.4ter) — toutes, ou aucune. Une qualification non courue est
passée, la grille vient du classement ; une séance déjà courue ne change pas.
Le joueur n'est pas au départ : il est **non partant**, pas en abandon, et ne
marque rien, même sous un barème qui paie tous les partants. D'une course
commencée puis quittée, il est à l'abandon (§14.4ter). La confirmation dit
lequel des deux, course par course.
Refusé pendant que le jeu tourne, et quand ce qui bloque tient aux engagés
(pas de joueur, une voiture absente) ; une manche que le jeu ne peut pas lancer
— un circuit absent ou trop petit pour la grille — se passe quand même.

**Recourir** un départ efface d'abord son résultat et ses pénalités ; ce qui
en venait — la grille d'une course suivante — se recalcule, et le départ
revient le prochain à courir.

### 14.4ter Une course quittée : recourir ou simuler

Un joueur quitte une course pour bien des raisons — abandon, plantage, coup de
fil, mauvais réglage. Pit Box ne devine pas laquelle : **il demande**, et ne
simule jamais sans ce choix — sauf une course où le joueur ne part pas, une
manche d'autres groupes ou une finale qu'il n'a pas atteinte, tirée d'office
(`DISC§18.4`).

**Quand la question se pose.** Pour une course, quand :

- elle n'a **aucun résultat** — jamais lancée, ou aucune voiture n'a bouclé
  un tour et rien n'a été enregistré (`RESULTAT§3.4`) ;
- ou son résultat est **interrompu** — le premier n'a pas couvert la distance
  prévue : le jeu a été quitté avant le drapeau.

Une course **simulée est courue**, même si personne n'en fait la distance. Une
course **sans partant** — un repêchage quand les préfinales ont qualifié tout
le monde (`DISC§18.3`) — est passée : elle n'est ni à courir ni à simuler.

Elle se pose dans la barre d'action de la manche (§14.3), à l'écran de
résultat comme sur la manche, tant qu'elle n'est pas tranchée. Deux voies :
**Relancer la séance** ou **simuler** (« Simuler sans moi… » pour une course
jamais lancée).
Une course jamais lancée se simule aussi ; une manche entière se passe d'un
geste (§14.4bis).

**Le tirage.** Une fonction pure de la crate, rejouable à l'identique :

- **le rythme** de chaque voiture est son meilleur tour de la qualification
  enregistrée de la manche — il porte déjà la voiture, le niveau d'IA, le
  ballast et le restrictor ; sans temps, son niveau d'IA (§5.3) le remplace,
  converti en écart au meilleur ;
- **le départ** est la grille réellement partie (§8), ou, pour une course
  interrompue, l'ordre et les tours au moment de l'arrêt — une voiture dont
  le dernier tour bouclé date de plus de deux de ses tours avant l'arrêt
  avait déjà abandonné, et le reste ;
- **une dispersion** tirée par voiture, plus large pour la part de course
  qui reste à courir ;
- **une probabilité d'abandon** par voiture sur une course entière, selon la
  saison du règlement — les saisons anciennes en avaient beaucoup : 40 %
  avant 1980, 45 % dans les années 1980, 30 % dans les années 1990, 18 %
  dans les années 2000, 10 % dans les années 2010, 7 % depuis 2020, 10 %
  sans saison connue —, réduite à la part de course qui reste ; un abandon
  tombe à un tour tiré au hasard ;
- **la graine** dérive de celle de la manche (§13.1) et du rang de la course :
  simuler deux fois donne le même classement.

**Le joueur** s'arrête aux tours qu'il a couverts : il est classé à
l'abandon. D'une course jamais lancée, ou dont rien n'a été enregistré, il est
**non partant** et ne marque rien (§14.4bis) ; la confirmation dit lequel des
deux. Comme dans les règlements réels, toute voiture qui a couvert au
moins **90 %** de la distance est pourtant classée à sa place — derrière tous
ceux qui ont couvert plus de tours — et marque les points de cette place ; le
joueur comme une IA qui abandonne dans le dernier dixième.

**Un résultat simulé le dit.** Ses lignes portent la marque « simulé », visible
sur la manche, dans l'écran de résultat et dans le classement de la manche ;
elles comptent pour le championnat comme une course courue. Aucune session
n'entre dans l'historique des sessions (`RESULTAT§`) : rien n'a roulé, et un
temps simulé ne doit jamais devenir un record.

**Une vraie course la remplace.** Recourir une course simulée remplace son
résultat, comme pour tout lancement (§14.4). Une course
simulée ne se simule pas une seconde fois : la même graine donnerait le même
classement.

### 14.5 Maquette

`maquettes/pitbox-championnats.html` — calendrier, frise d'une manche à deux
lancements (remplacée depuis par l'agenda du §14.3), grille des engagés avec ballast et restrictor, les deux classements
avec une pénalité.

### 14.6 La musique

Visible seulement là où les championnats et les attributions de musique existent (§16.4 du SPEC), et avec la musique de l'utilisateur.

Un championnat a **quatre moments** : la **saison** (son écran, calendrier, engagés, classement), le **jour de course** (l'écran d'une manche, avant le départ), le **résultat** (l'écran de résultat après un de ses lancements) et le **titre** (le même écran quand ce lancement termine la saison, quel que soit le classement du joueur). Chacun a un défaut dans Réglages › Musique, que chaque championnat peut surcharger dans ses réglages ; l'écran Championnats (la liste) a sa musique comme les autres rubriques.

Ce qui joue, le premier niveau qui a une musique gagnant :

| Écran | Cascade |
|---|---|
| Liste | rubrique Championnats → MENU |
| Championnat | saison du championnat → saison par défaut → rubrique Championnats → MENU |
| Manche | jour de course du championnat → **musique du circuit** si l'option est cochée → saison du championnat → jour de course par défaut → saison par défaut → musique du circuit → GRID |
| Résultat | (titre du championnat → titre par défaut, si la saison est finie) → résultat du championnat → résultat par défaut → saison du championnat → saison par défaut → MENU |

La **musique du circuit** est celle de l'écran de session : sa catégorie principale, puis son pays. L'option **« Musique du circuit pendant les manches »** est décochée par défaut dans Réglages › Musique ; chaque championnat la reprend, ou la force cochée ou décochée. Décochée, une saison qui a sa musique la garde à chaque manche — une humeur choisie n'est pas remplacée sans qu'on le demande ; sans rien de réglé nulle part, le circuit joue.

Une musique de saison part dans l'archive comme indice, jamais comme chemin, et arrive en suggestion sur sa ligne (§16.10 du SPEC).

## 15. Ce qui n'est pas là

**La génération par un modèle de langage.** Elle vient après, par un serveur MCP
qui expose la bibliothèque en requêtes à facettes et la validation du §13 ; il
est spécifié au `MCP§`. Deux
choses seulement sont faites maintenant parce qu'elles sont pénibles à
rétro-ajouter : l'état `brouillon` (§3) et la validation comme fonction hors
écran (§13). Rien d'autre.

**La reprise d'un championnat commencé dans CM.** Un `.champ` ne contient que la
définition, aucune progression. Reprendre une saison en cours demanderait de
rétro-concevoir le stockage de CM, non documenté et susceptible de changer à
chaque version, pour un bénéfice qui concerne une poignée de gens. L'import
porte la définition ; la saison se recommence.

**Ce que l'arbitrage laisse hors v1** : la
qualification éliminatoire des prototypes (`DISC§19`).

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
- **Les dates sont toujours là, et toujours générées.** Jamais obligatoires à
  saisir, toujours modifiables (§5.6). Une date affichée n'est donc pas une
  date voulue : celle d'une manche qu'on n'a pas touchée est un créneau du
  calendrier, pas un fait.
- **Un `.champ` n'apporte aucune date** : le format n'en contient pas. L'ordre
  du fichier est conservé tel quel, et les dates sont générées pour s'y
  conformer (§11.8) ; un calendrier réel se corrige ensuite date par date, et
  les manches se rangent d'elles-mêmes.
- **Régénérer une grille écrase les lignes modifiées à la main.** L'écran
  prévient ; il ne garde pas d'historique, conformément au principe général
  (pas de versions, les couches servent de filet).
