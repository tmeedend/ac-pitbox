# Lancement de session

Comment on choisit ce qu'on va piloter, comment on règle la session, et comment
elle part dans le jeu. **Le code y renvoie par l'étiquette `SESSION§`** ;
renuméroter ici casse `npm run check`, et c'est voulu. Dans ce fichier aussi,
**un `§` nu désigne `SPEC.md`**. Ce qu'on a lu dans le code source de Content
Manager pour fixer ces règles est dans `L4-cm-launch-research.md`.

## 1. La bibliothèque est le sélecteur

Pas d'écran séparé de sélection : la voiture et le circuit choisis dans la
bibliothèque sont ceux de la session. La **colonne de session** montre le duo
sur tous les écrans de la zone session (§7.2) — bibliothèques, galerie des
types, réglages, Pilote, résultat, historique.

**La colonne est la session, et ses parties sont des destinations** (§7.2) : la
carte circuit ouvre la fiche du circuit, la carte voiture celle de la voiture,
leur bouton « Changer » la bibliothèque, la ligne `PILOTE` l'écran Pilote, le
bloc de la session les réglages du type, son bouton « Changer » la galerie
(SESSION§1.1). **Trois blocs à la même anatomie** — image, nom, puis ce qu'on
règle dessus — et le lancement :

```
CIRCUIT ───────────── [ Changer ]  ← ouvre la bibliothèque
  [ vignette ]                     ← cliquable : ouvre la fiche
  Imola
  Kunos
  LAYOUT     Imola — layout unique     (statique : une seule option)
  SKIN       Celui d'origine     ▾
VOITURE ───────────── [ Changer ]
  [ vignette ]
  Porsche 718 Boxster S
  Porsche · 2016
  LIVRÉE        ▪ Miami Blue    ▾
  PILOTE          Mon pilote    ›
  PERFORMANCE     D'origine     ▾  ← repli : lest, bride, ABS, antipatinage
SESSION ───────────── [ Changer ]  ← ouvre la galerie des types
  [ image ]  Course                ← ouvre les réglages du type
             5 tours · qualification 10 min
  ADVERSAIRES  6 IA · 87 % ± 3  ›  ← Course et Track day seulement
  [ ▶ DÉMARRER LA SESSION      ]
  Record 1:52.3 · il y a 3 semaines  ← RESULTAT§9, absent sans record
```

**L'ordre suit celui de la décision** : le circuit, la voiture, le genre de
séance, puis le bouton de lancement. Le record perso sur le couple choisi suit
le bouton (RESULTAT§9).

**La colonne ne défile jamais**, y compris dans le cas le plus chargé (Course,
ligne des adversaires affichée, 1920 × 1080). Deux dispositifs y
suffisent : le repli `PERFORMANCE` et des **vignettes adaptatives** — les
photos de voiture et de circuit se partagent à parts égales la hauteur que le
reste de la colonne laisse libre. Avec assez de place, elles sont en pleine
largeur ; avec moins, elles rétrécissent, **toujours entières**, leur double
flouté sur les côtés. Trop basses pour être lisibles (64 px), elles passent
**en fond de leur bloc**, assombries et floutées, sous le nom et les champs ;
elles ne sont jamais rognées en bandeau. Seul le nom mène alors à la fiche. L'image du type de session, elle,
reste à gauche de son texte à toutes les hauteurs.

### 1.1 La galerie des types et le bloc Session

**La galerie** est l'écran de l'entrée `Session` du rail : une carte par type —
Essais, Hotlap, Course, Track day —, avec son image, son nom et une ligne
courte. **Un clic choisit le type et ouvre ses réglages** ; rien ne se lance
d'une carte. Le type retenu porte le filet rouge de niveau 2 (§7.2ter), une
seule carte à la fois. **Historique**, à droite du titre, ouvre l'historique
des sessions (RESULTAT§7).

- **C'est le seul endroit de l'app illustré par des images génériques** (avec le
  bloc Session, qui montre la même) : un type de session n'a pas d'image à lui,
  au contraire d'une voiture, d'un circuit ou d'un championnat (CHAMP§14).
- **Un type sans image** montre une icône au trait sur le fond des cartes de
  bibliothèque, à la même hauteur : jamais de cadre vide.
- Une image se voit **entière**, et n'est jamais agrandie au-delà de sa taille.
- La musique de la galerie est celle des réglages (§16.5) : passer de l'une aux
  autres ne la change pas.

**Le bloc Session** de la colonne montre le type qui partira, sur tous les
écrans de la zone :

- **Un résumé sous le nom** : d'où l'on part en Essais, avec ou sans ghost car
  en Hotlap, les tours et la qualification en Course, rien en Track day. Il est
  juste avant que l'écran de réglages ait été ouvert, et suit chaque réglage.
- **La ligne `Adversaires`** ne paraît qu'en Course et Track day. Elle porte un
  **résumé** — `6 IA · 87 % ± 3`, nombre d'IA puis
  difficulté en centre ± écart —, puisqu'on peut lancer sans ouvrir la page.
- **Les alertes de la page adversaires remontent sur cette ligne** (vivier vide,
  deux pilotes sous la même identité, lignes restées hors du vivier d'un plateau
  manuel) : le résumé passe en rouge et prend un marqueur. **Un vivier plus
  petit que le plateau n'en est pas une** : une course monomarque est un usage,
  pas un défaut (§3.1).
- **Le bloc sert de retour** depuis `Adversaires` : le cliquer ramène aux
  réglages sans changer de type.
- **Changer de type ne détruit jamais rien** : le type décide de ce qui est
  affiché et envoyé au jeu, jamais de ce qui est mémorisé. Revenir à Course
  restitue tous ses réglages, plateau compris ; quitter Course pour un type
  sans plateau referme la page adversaires.
- **Une session se lance sans avoir ouvert la page adversaires** : un type
  Course ou Track day vierge remplit le plateau au hasard.
- Le type vit dans un état partagé (`sessionNav.svelte.ts`), que l'écran de
  réglages recopie ; seul un **chargement** (son montage, une session
  enregistrée) réécrit dans cet état.

### 1.2 Le repli `PERFORMANCE`

Lest, bride, ABS et antipatinage sous **une ligne unique** de la carte voiture.
ABS et antipatinage sont des **capacités de la voiture**, d'où leur place ; la
ligne idéale reste dans les règles de la course (SESSION§3).

**La ligne affiche toujours son état, repliée ou non** : *D'origine* en gris
italique quand rien n'est posé, sinon la liste des réglages non neutres en
rouge (`Lest 50 kg · Bride 10 %`, `ABS Off`). ABS et antipatinage ne comptent
comme posés que s'ils diffèrent de `Factory`. Le repli n'est pas mémorisé.
Ces valeurs sont celles du type choisi **dès le démarrage**, l'écran de réglages
ouvert ou non, et ce que la colonne affiche est ce qui part au jeu.

**La livrée affichée est celle qui part**, choisie par la règle de la fiche :
celle qu'on a prise, sinon celle gardée pour la voiture, sinon la première de la
liste. Une session n'est jamais lancée sans livrée quand la voiture en a :
Content Manager enverrait alors la dernière qu'il a lui-même utilisée.

Règles communes aux champs de la colonne :

- **L'intitulé est une colonne, pas une ligne au-dessus** : largeur fixe à
  gauche, valeur alignée, ligne de 30 px. La largeur est partagée par les
  champs et **mesurée une fois par langue**, plafonnée à 88 px.
- **L'état vide est une valeur, pas un intitulé** : l'intitulé ne bouge jamais
  (`SKIN`), et le défaut s'écrit *Celui d'origine* en italique grise.
  **Partout où un défaut existe, il se dit de la même façon** — un possessif et
  une italique, jamais une négation.
- **La vignette d'un champ prend toute la hauteur de la ligne** (28 px) :
  livrée, tracé et pilote se reconnaissent d'un coup d'œil.
- **Un sélecteur à une seule option n'en est pas un** : le champ devient une
  ligne statique, sans bordure ni chevron, valeur en gris, avec la raison
  (`Imola — layout unique`). La ligne reste : c'est le contrôle qui disparaît,
  pas le fait.
- **Le chevron dit où l'on va** : `▾` s'ouvre sur place, `›` est une
  destination.
- **La source n'est pas un résumé** : `Porsche · 2016`, `Kunos` — jamais une
  information déjà affichée à quelques pixels.
- **Une liste ouverte n'est jamais rognée** par la colonne : elle grandit
  jusqu'à son plus long libellé, et le déclencheur montre le nom complet au
  survol et au focus.

**Chaque emplacement a trois états** :

- **Choisi** : photo, nom, métadonnée. Au survol et au focus clavier, un voile
  plein porte « Ouvrir la fiche ». La photo de la voiture est
  sa vignette sous le preset choisi pour elle (GRILLE§5.6), Officiel par
  défaut, quand les vignettes sont allumées.
- **Vide** : trame diagonale, « ＋ Choisir une voiture ». **L'app ne choisit
  jamais une voiture à la place de l'utilisateur** au premier démarrage. Tant
  que le duo est incomplet, « Démarrer la session » est désactivé, son fond
  rouge en opacité réduite.
- **Impasse** : Assetto Corsa introuvable ou chemin mal renseigné — « Aucune
  voiture détectée », et le clic ouvre **Réglages › Chemins**.

**Un geste par cible, jamais de double-clic ici** : un clic sur la vignette ou
le nom ouvre la fiche ; **« Changer »**, toujours visible dans le titre du
bloc, ouvre la bibliothèque. Quand cette bibliothèque est déjà à l'écran, le
bouton paraît enfoncé. Un emplacement vide ou en impasse n'a pas de fiche ni de
bouton « Changer » : le clic mène où dit son invitation.

**Un clic qui vise un menu de la carte** (livrée, layout, skins de circuit,
pilote) **n'ouvre jamais la fiche** : la zone qui navigue est un
bouton frère de ces menus, jamais leur parent.

`Ouvrir Content Manager` vit au pied du rail (§7.2), pas dans cette colonne.

## 2. Pilotage par preset Quick Drive CM

L'app pilote CM par `acmanager://race/quick?presetFile=…` : un **preset Quick
Drive** (le format `SaveableData` de CM) est écrit dans un fichier jetable à
chaque lancement, puis passé à `Content Manager.exe`. C'est le chemin du
bouton « DRIVE » de CM, **condition pour que CM télécharge de lui-même ce qui
manque à CSP**. `race/config` a été abandonné pour cette raison
(`L4-cm-launch-research.md`).

- La durée d'une session Practice n'est pas transmise : Quick Drive n'a pas ce
  champ.
- **Le plateau part en grille fixe** (`ModeId: "custom"`) : CM lance exactement
  les adversaires du plateau, dans l'ordre. Le mode `"manual"` de CM, employé
  jusqu'au 2026-11-15, est un vivier où CM tire chaque place au hasard, avec
  remise : des adversaires manquaient, d'autres venaient en double.
- **L'état de piste** part en quatre nombres, jamais en nom. L'écran offre
  « Auto » puis les six états du jeu (ceux de `cfg/templates/tracks.ini`, avec
  ses noms et dans son ordre). « Auto » est le drapeau `WeatherDefined` de CM :
  la météo décide, et les quatre valeurs de Verte partent quand même. `s`, `t`,
  `r` sont des pourcentages divisés par cent, `g` le `LAP_GAIN` brut. Un preset
  ancien qui porte une valeur disparue est recalé sur l'état le plus proche, le
  plus adhérent à égale distance.

### 2.1 Une course, deux modes CM selon la qualification

Une course **sans** qualification part dans le mode `Race` de CM, une course
**avec** dans le mode `Weekend` ; Pit Box n'a qu'un type « Course ». Les essais
libres n'existent que dans `Weekend`, ils suivent donc la qualification.
**`PracticeLength: 0`, jamais `null`** : CM lit `null` comme 15 minutes
d'essais.

L'URI porte `&loadAssists=true`, sans quoi CM ignore en silence les aides du
preset (dégâts, carburant, pneus, aides, chauffe-pneus) et garde celles de son
interface.

**Le skin du joueur est réécrit dans `race.ini` juste après CM.** Ni le
protocole ni le format de preset ne transportent le skin du joueur : CM
retombe sur le dernier qu'il a mémorisé pour la voiture. Un fil de surveillance
(`raceini.rs`) guette la réécriture de `race.ini` par CM, remplace `SKIN=` dans
les sections du joueur seulement (`[RACE]`, `[CAR_0]`, les adversaires gardant
le leur), et substitue le fichier par un renommage atomique, avant que le jeu
ne le lise. **Seulement si la voiture du fichier est celle demandée.** Trop
tard, le skin de CM reste ; chaque abandon est journalisé. Écrire `race.ini`
avant de lancer CM ne sert à rien : CM le réécrit.

### 2.2 Track day

Quatrième type, par le mode `Trackday` de CM : même grille d'adversaires que
Course (SESSION§3) et des tours ; jamais de qualification ni d'essais libres. La limite de vitesse du mode vaut toujours 0.

### 2.3 Steam doit tourner avant le lancement

C'est Steam qui démarre Assetto Corsa : Steam éteint, la session ne démarre pas
et aucune erreur ne remonte. **Le lancement vérifie donc que `steam.exe` tourne**
avant de construire le preset. Absent, un dialogue demande de démarrer Steam et
revérifie à la validation, et reste ouvert tant que Steam manque. Une erreur de
la vérification elle-même laisse passer le lancement.

**Un Steam que le jeu ne trouvera pas est refusé aussi**, avec son propre
message : Steam tourne, mais sous un autre numéro de processus que celui inscrit
dans le registre, où le jeu va le chercher. Seul un redémarrage de Steam le
répare ; lancé quand même, le jeu s'arrêterait aussitôt (« Steam API has failed
to initialize »).

### 2.4 Une session à la fois

**Pit Box ne lance rien tant qu'Assetto Corsa tourne**, quel que soit celui qui
l'a démarré : le lancement réécrit des fichiers de la voiture du jeu, et une
seconde demande pendant une course n'est pas de notre ressort. Content Manager
ouvert sans jeu ne gêne rien.

| État | Bouton de la colonne | Bandeau de l'écran de réglages |
| --- | --- | --- |
| aucun jeu | `▶ Démarrer la session` | — |
| demande partie, jeu pas encore vu | `Lancement…`, désactivé | « Session envoyée à Content Manager — Assetto Corsa démarre… » |
| jeu lancé | `Session en cours`, désactivé, infobulle | « Session en cours… », jusqu'à la fermeture du jeu |

L'attente du jeu est bornée à **30 s** ; au-delà, le bouton revient et le
bandeau devient un avertissement. **Le backend refuse de son côté**
(`errors.gameRunning`) : la porte du bouton n'est qu'un confort. **Rejoindre un
serveur en ligne et lire un replay** suivent la même règle, bouton et refus
compris.

### 2.5 Une voiture qui emprunte ses modèles à une autre

Le `lods.ini` d'une voiture peut nommer des `.kn5` d'un autre dossier : une
variante qui ne livre que sa physique n'existe pas sans sa voiture de base.
`lods.rs` répond à « à qui cette voiture emprunte-t-elle ses modèles ? », pour
une voiture sans modèle à elle. Deux endroits posent la question :

- **Le lancement** : la prêteuse est posée dans le jeu si elle est en
  bibliothèque ; introuvable, la session est refusée **en la nommant**
  (`errors.carModelsMissing`). Un adversaire dans ce cas est retiré de la
  grille.
- **La suppression et la mise en vitrine** : la confirmation nomme les voitures
  qui empruntent les modèles de celle qui part (sauf celles qui partent dans le
  même lot).

Une erreur destinée à l'utilisateur peut donc porter des valeurs :
`errors.clé{"name":"…"}`, relu par `$lib/errorKey` avant traduction.

### 2.6 Le résultat d'une session

À la fin d'une session, Assetto Corsa écrit
`Documents\Assetto Corsa\out\race_out.json`. `raceresult.rs` le lit en un
classement par session jouée, et `read_session_result(since_ms)` le rend
**seulement s'il est plus récent que le lancement** : un fichier plus ancien est
celui d'une autre session. Story Mode s'en sert pour ses épreuves ; ce que Pit
Box en enregistre et l'écran montré au retour du jeu sont dans
`SPEC-resultats.md` (RESULTAT§3, RESULTAT§4). Pour chaque voiture : position,
tours, meilleur tour valide, temps cumulé, et abandon ; pour le joueur, la liste
de ses tours, les coupés compris.

- **La voiture 0 est le joueur.**
- **L'ordre d'une course est celui du jeu** ; hors course, c'est le meilleur
  tour, les voitures sans tour valide après, dans l'ordre d'engagement.
- **Le meilleur tour est celui du jeu**, qui écarte un tour coupé.
- **L'abandon se déduit** : un pilote qui finit passe la ligne après le
  vainqueur, donc son temps cumulé est au moins celui du vainqueur ; un temps
  plus court veut dire arrêté avant le drapeau. Une voiture sans aucun tour n'a
  pas fini.

### 2.7 Content Manager laissé ouvert après une session

Après une séance d'essais, Content Manager se ferme seul quelques secondes après
le jeu. Après une journée piste, une course ou une session online, il peut
garder sa boîte d'attente ouverte, même avec « Skip results » coché, et **ignore
alors toute nouvelle demande** : la session suivante ne démarre pas.

- **Seulement le Content Manager que Pit Box a lui-même démarré**, c'est-à-dire
  quand aucun ne tournait. Celui que l'utilisateur avait ouvert, ou qu'il a
  ouvert par le bouton « Ouvrir Content Manager » de Pit Box, n'est jamais
  touché ; ni celui qui montre sa fenêtre principale : quelqu'un l'utilise.
- **Après une session de prise de vue** (GRILLE§7.1), où il n'y a aucun
  résultat à lire : le jeu fermé, ce Content Manager a **douze secondes** pour
  se fermer seul ; au-delà, Pit Box lui demande de se fermer — l'équivalent de
  sa croix. Un Content Manager qui ne se ferme pas malgré la demande est laissé
  tel quel, et le journal le dit.
- **Après une session de l'utilisateur** (session, championnat, online) : ses
  fenêtres — résultats, fenêtre principale — sont à l'utilisateur, et suivent
  son réglage « Skip results » (RESULTAT§4.6) ; Pit Box n'en ferme aucune.
  **Sa boîte d'attente laissée seule n'en est pas une** : sans bouton dans la
  barre des tâches, elle reste cachée derrière Pit Box revenu au premier plan,
  et personne ne peut l'atteindre. Une fois qu'il ne montre plus que cette
  boîte pendant **douze secondes**, Pit Box lui demande de se fermer (sa
  croix) ; s'il ne montre toujours rien de plus douze secondes plus tard, ou
  plus rien du tout, et qu'il tourne encore, il avalerait le lancement
  suivant : Pit Box l'arrête. La boîte se reconnaît à son titre anglais ; dans
  une autre langue, elle reste comptée comme une fenêtre de l'utilisateur. La surveillance dure trente minutes
  après la fin du jeu, et cesse dès qu'une nouvelle session démarre.

## 3. Écran de réglages

Pas de rappel du duo en haut. Le titre **suit la navigation** (`Course`, puis
`Course · Adversaires`) ; `Enregistrer` et `Charger` sont à sa droite. Pas de
fond photo derrière l'interface (§6.2). Tant que le
chargement initial n'est pas fini, le corps de l'écran reste derrière un
indicateur de chargement : les champs ne se réajustent pas sous les yeux.

**Un réglage se range selon sa PORTÉE, jamais selon sa fréquence d'usage** —
le critère de fréquence envoie tout ce qui est rare au même endroit, qui
devient un fourre-tout.

| Zone | Objet | Contenu |
| --- | --- | --- |
| Panneau gauche | la voiture et la piste | livrée, pilote, lest, bride, ABS, antipatinage |
| Colonne principale, en haut | la session et ses règles | durées, dégâts, carburant, usure, pénalités, ligne idéale, départ |
| Colonne principale, dessous | les conditions | météo, températures, vent, état de piste, heure, saison |
| Page dédiée | les adversaires | filtres, générateur, plateau |

**Communs aux quatre types** : « Simulation » (dégâts, consommation, usure, puis
chauffe-pneus, pénalités et ligne idéale) et les conditions. **Un double-clic sur
l'un des trois curseurs le remet à 100 %**, la valeur réelle, qu'un glissé
n'atteint qu'au hasard. **Options de
session** ne porte que ce qui dépend du type : départ en Practice ; ghost car
et son avance en Hotlap ; tours, qualification, essais libres, faux départ et
position de départ en Course ; tours et faux départ en Track day. **Les
pénalités et la sanction du faux départ sont celles du jeu**, désactivées par
défaut ; un championnat ne les prend jamais (`DISC§5`). Ordre invariant :
Options de session et Simulation **côte à côte** (la première, faite de
champs courts, prend la part la plus étroite), puis Conditions **dessous, sur
toute la largeur** : bandes météo, bande jour/nuit et état de piste sont ce
qui en a le plus besoin. Quand la place manque, les deux premiers passent l'un
sous l'autre plutôt que de se comprimer. Seul bandeau possible en tête :
« ce circuit n'est pas catégorisé comme circuit fermé », posé au niveau de la
page parce que c'est le couple type + circuit qui est en cause.

**Les durées : trois champs du même gabarit, et 0 désactive sa séance.**

```
TOURS  [  5 ]      QUALIFICATION  [ 10 ] min      ESSAIS LIBRES  [ 20 ] min
```

Un `0` s'affiche éteint. Les booléens de mode se **déduisent** des durées,
à la saisie comme à la relecture d'un preset : ce qui est affiché est ce qui
part. Sans réglage, pas d'essais libres (0 min). Le
champ des essais libres est éteint tant que la qualification vaut 0, et dit
pourquoi.

- **Un bloc prend la largeur, ses contrôles gardent leur gabarit**, calés à
  gauche.
- **Le bloc d'options a la même hauteur dans les quatre types**, pour que
  Simulation ne saute pas quand on change de type.
- **Un champ sans objet dans le type courant est retiré, jamais grisé.** Le
  grisé est réservé aux **dépendances internes** (la qualification éteint les
  essais libres et la position de départ). Dans les deux cas la valeur est
  conservée.
- **Position de départ** (Course) : Au hasard (défaut), 1er, 2e, Dernier ; le rang se résout à la construction du preset (« Dernier » =
  adversaires + 1). **Écart assumé avec CM** : une qualification non nulle
  l'**éteint** au lieu de la retirer — chez CM les deux vivent dans deux vues,
  ici à côté, et un réglage qui disparaît quand on coche une case voisine se
  lit comme un bug.
- **Les aides au pilotage ont trois états** : `Off` / `Factory` / `On`, le
  vocabulaire et les valeurs du jeu (0, 1, 2). **`Factory` garde l'équipement
  réel de la voiture, donc `On` ne peut rien ajouter à une voiture qui n'en a
  pas** — ce que disent les infobulles. Elles vivent dans le repli
  `PERFORMANCE` (SESSION§1.2). Un réglage enregistré en booléen se relit
  `true → factory`, `false → off`, absent → `factory` : l'ancien booléen
  envoyait déjà `1`. La ligne idéale reste une case.
- **Ce que `Factory` vaut pour la voiture** se lit sous les deux segmentés :
  « *Factory — la Ford Mustang Mach 1 428 n'a ni ABS ni antipatinage.* » La
  présence vient de la **fiche technique** (FICHE§5 — `[ABS]` et
  `[TRACTION_CONTROL]` d'`electronics.ini`, lus section par section). La phrase
  nomme *quelle* aide la voiture possède ; une voiture qui ne déclare ni l'une
  ni l'autre section n'affiche **aucune ligne**, jamais un « inconnu ».
- **Course et Track day** ont une page **Adversaires** (SESSION§3.1) ; faux
  départ et pénalités leur sont communs ; les **tours** ne valent qu'en Course
  (une session Track day ne se termine jamais sur un décompte de tours).
- **Practice** : départ Stand / Piste / Position de chrono, sans durée ni tours.
- **Hotlap** : ghost car et son **avance**, sur une seule ligne.

**L'écran est responsive, et centré.** La colonne de droite passe dessous quand
la largeur manque (sous ~380 px elle ne tient plus), le contenu est plafonné
et centré, et le seuil est une requête de **conteneur**.

### 3.1 Le vivier, le plateau, et les deux gestes entre les deux

**Le filtre définit le vivier, jamais le plateau.** Le bloc Adversaires porte
la barre de filtres de la bibliothèque et un compteur `Vivier · N voitures`, ce
qui permet de **combiner** (`#gt3` et 2010-2016 et sauf Kunos).

**Trois puces de raccourci** — Même voiture, Même catégorie, Même performance —
posent **un jeton et rien d'autre**. Une puce **active** a un fond rouge sombre,
une bordure rouge et une coche ; **inactive**, une simple bordure grise — le
rouge en contour seul est réservé aux actions (`Tirer à nouveau`). Une puce est
active quand son jeton est là, même posé à la main ; la recliquer le retire.
**`Même voiture` dit `Même catégorie`** : celle-ci s'affiche en pointillés, non
cliquable (« Implicite avec Same car »), et un seul jeton `Modèle` est posé.
La rangée de puces garde sa hauteur : rien ne bouge quand les jetons vont et
viennent. Une puce sans référence (pas
de voiture, pas de catégorie, specs illisibles) est éteinte et **dit
pourquoi** (`aria-disabled`, pour que l'infobulle reste).

- `Modèle` et `Catégorie` posent une **valeur** : un instantané, qui ne suit
  pas un changement de voiture.
- `Performance` pose une **tolérance** sur le rapport poids / puissance
  (kg/bhp) **autour de la voiture pilotée**, qui suit la voiture. Le jeton existe
  aussi dans la bibliothèque. Lecture **conservatrice** des specs : une
  puissance aux roues (`whp`), en chevaux métriques ou absente rend la voiture
  illisible — elle **sort du vivier** et affiche `—`, jamais une valeur estimée.

**Deux états du plateau, toujours visibles dans son en-tête.** `AUTO` (« suit le
vivier ») : le plateau EST le tirage du vivier, donc **tout changement du
vivier — puce, jeton, recherche — le tire à nouveau**, une fois la frappe
posée, avec une notification et `Annuler` (qui rend le plateau **et** les
filtres d'avant). `MANUAL` (« modifié par toi ») : **toute édition d'une
ligne** — voiture, livrée, pilote, force, agressivité, lest, bride, ajout,
duplication, suppression, voitures envoyées de la bibliothèque, grille
chargée — en fait le plateau de l'utilisateur, et **un changement de vivier n'y
touche plus**. Les lignes dont la voiture a quitté le vivier sont alors
estompées et étiquetées `Hors vivier`, et un bandeau dit `N voitures ne
correspondent plus au vivier` avec deux sorties, **qu'on ne prend jamais à la
place de l'utilisateur** : `Les retirer` (le plateau reste le sien) ou `Tirer à
nouveau la grille`.
- **`Tirer à nouveau`** (icône dé, en-tête du plateau) jette le plateau, le
  retire du vivier et revient en `AUTO`, avec `Annuler` ; le lien `Suivre à
  nouveau le vivier`, à côté de `MANUAL`, fait la même chose. C'est le seul
  geste qui remplace un plateau modifié à la main.
- **Changer le nombre d'IA ne change pas l'état** : le plateau se complète ou
  se tronque.
- **Un vivier vide ne tire rien** : un plateau `AUTO` reste tel quel, et
  l'annonce du vivier dit pourquoi.
- **L'état est enregistré avec le vivier** (preset du type, session
  enregistrée) ; une sauvegarde d'avant lui — ou un preset de Content Manager —
  se relit en `MANUAL`, jamais tirée à nouveau sous les yeux de qui l'a
  composée.
- **Changer de voiture pilotée ne tire rien** : seul un geste sur le vivier
  (puce, jeton, recherche) le fait, même quand un jeton `Performance` suit la
  voiture.

`Choisir dans le vivier · N voitures` ouvre la
modale sur **ce même filtre** et **ajoute** en fin de plateau. La modale partage
l'état de filtre du bloc. Un composant, deux modes : « Ajouter » (cases,
`Maj+clic` pour étendre, ajout dans l'ordre affiché) et « Remplacer » (sélection
simple, ouverte sur la voiture de la ligne, double-clic pour valider, la force
de la ligne conservée, le skin retiré au sort dans la nouvelle voiture).

- **Aucun repli quand le vivier est vide** : `Vivier · 0`, les gestes éteints,
  et une alerte (jaune, remontée sur l'entrée). **Un vivier plus maigre que le
  nombre demandé s'annonce, sans alerte** : bandeau bleu — `MONOMARQUE · La même
  voiture pour tous, N livrées différentes` quand le vivier est une seule
  voiture, un constat de variété sinon. Le plateau répète des voitures avec
  d'autres livrées.
- **Le jeton « jouable » n'est pas épinglé** : la garde d'activation (§7.4) le
  dit au-dessus du bouton de lancement et répare d'un clic.
- **Deux pilotes ne portent jamais la même identité par accident** : le jeu
  nomme une IA d'après le `ui_skin.json` de sa livrée, donc le tirage évite les
  livrées dont le couple numéro + nom est déjà pris **sur tout le plateau**. Un
  doublon forcé à la main est signalé, jamais corrigé dans le dos.

### 3.2 Le plateau

**Chaque cellule éditable vaut `Auto` ou une valeur explicite.** `Auto` est
l'absence de surcharge — `-1` dans un tableau numérique du format de CM, `null`
dans un tableau de texte. Une valeur posée à la main n'est jamais écrasée par
un tirage, et **vider le champ la rend à `Auto`**.

- Une **force** en `Auto` est tirée **par le jeu** dans la fourchette : l'écran
  affiche `Auto`, pas un nombre. Un **nom** ou une **nationalité** en `Auto`
  affiche ce que la livrée déclare, ce que le jeu emploiera.
- **Une force explicite remplace, elle ne multiplie pas** : une ligne à 95 dans
  un plateau réglé 84-90 est légitime et n'est pas signalée.
- **La fourchette part dans le preset** : `AiLevel` est le haut, `AiLevelMin` le
  bas.
- **L'agressivité a sa colonne, juste après la force, et se comporte comme
  elle** : 0 à 100 ou `Auto` (par défaut), un champ vidé la rend à `Auto`, et
  une valeur explicite remplace la fourchette d'agressivité pour cette ligne.
  Elle part dans `AiAggressions` comme la force dans `AiLevels`, et se relit
  d'une grille enregistrée, d'une session enregistrée et d'un preset de CM. Une
  grille ou un preset d'avant elle se relit en `Auto` partout. La grille d'un
  événement de Story Mode n'a pas cette colonne : l'agressivité y est celle du
  pilote du roster.
- **La vignette ouvre le choix de livrée** (par leur `livery.png`, la photo en
  repli) ; le reste de la ligne ouvre le choix de voiture.
- **« › » en fin de ligne ouvre la fiche rapide de la voiture**, celle de
  l'onglet Plateau d'un championnat (`CHAMP§7`), sous les lignes : on y remplace la voiture, on la retire ou on ouvre sa fiche
  complète. « › » une seconde fois la referme.
- **Le survol d'une ligne montre ce qui est tronqué** — nom complet de la
  voiture et de la livrée —, jamais une photo qui recouvrirait les voisines.
- **La nationalité n'est pas un champ libre** : la liste vient du jeu
  (`$.Nationalities` de son launcher, drapeaux de `content/gui/NationFlags/`),
  lue dans l'installation et non recopiée. La cellule montre le **drapeau et le
  nom du pays** ; le menu est maison, avec un champ de recherche n'importe où
  dans le nom. **Ce qui est stocké est le nom entier**, jamais le code. La table
  du jeu porte « Congo » deux fois : elle est dédoublonnée par nom, le premier
  code gagne. Installation illisible : saisie libre.
- **Un seul nom de pilote par ligne** : la colonne `Voiture` ne porte que la
  voiture (la livrée est la vignette, et se lit au survol) ; le pilote est dans
  sa colonne. Les valeurs numériques sont **alignées à droite sous leur
  en-tête**, et une valeur laissée au jeu (`Auto`, 0) est en gris `--muted`
  italique — deux gris seulement.
- **Toutes les colonnes, tout le temps, sans abréviation** (`Nationalité`,
  `Force`, `Restrictor`) : il n'y a pas de menu de colonnes. Le nom est plafonné,
  la place restante va au vide en fin de ligne.
- **Le lest va de 0 à 200 kg et la bride de 0 à 100**, pour un adversaire comme
  pour le joueur. Une valeur enregistrée au-delà s'affiche telle quelle ; seul
  ce qui part en jeu est coupé.
- Le lest et la bride n'ont pas d'`Auto` : « rien » s'y dit par 0. Les en-têtes
  distinguent colonnes éditables et en lecture seule par les deux gris de l'app,
  dans une seule police pour toute la rangée.
- **La table est plafonnée à une dizaine de lignes**, défilement interne,
  en-tête figé — le seul défilement imbriqué autorisé de l'application.

**La page** : le bandeau (vivier à gauche, réglages à droite — nombre, difficulté,
agressivité —, séparés d'un filet qui disparaît quand les deux s'empilent ; le
décompte du vivier dans la coulée des puces ; une mise en grille, pour que le
bandeau ne saute pas quand les jetons vont et viennent), les annonces, puis le
plateau (`PLATEAU · N IA`, son état, `Tirer à nouveau`, `Grilles enregistrées`),
en un seul enchaînement pleine largeur. Dégâts, carburant, usure, pénalités et ligne
idéale restent sur la page de réglages.

**Difficulté et agressivité : un centre et un écart**, un même composant deux
fois. Déplacer le centre conserve l'écart ; l'écart est un champ (`± 0` se pose
exactement), précédé du même `±` que le libellé. La plage se voit aussi sur le
curseur, en bande plus claire, qui disparaît à `± 0`. Le libellé affiche la plage **bornée** (`3% ± 5 (0–8)`), et le
bornage vaut aussi pour ce qui part en jeu. Les réglages d'avant ce modèle
(minimum et maximum) sont **convertis**, jamais repliés sur le défaut.

**Lest et bride du joueur** : dans le repli `PERFORMANCE` (SESSION§1.2). Zéro
éteint, toute autre valeur en rouge. Ils partent dans le preset des quatre
types, au niveau de la grille pour une course, dans le `ModeData` pour les
modes solo.

### 3.3 Les conditions — un bloc unique

**Les conditions forment un seul bloc, sous Simulation**, identique dans les
quatre types. Rien n'y est centré verticalement, aucun espace réservé.

**Deux colonnes dans le bloc, deux rangées** : le ciel à gauche (Simple ou
Plan, tuiles ou plan), ce qui en découle à droite (air, piste, vent, état de
piste) ; puis, sous un filet, l'heure à gauche et la saison à droite. Quand le
bloc est trop étroit, chaque colonne de droite passe sous sa voisine.

**Un seul bloc `CONDITIONS`**, dans cet ordre : les tuiles météo, la rangée air
/ piste / vent, l'état de piste, l'heure, la saison. État de piste et météo ne
font qu'un — la première entrée de l'état de piste est « Auto (posé par la
météo) ».

- **Météo** : avec CSP, toutes ses conditions par familles ; sans CSP, huit
  tuiles (Beau, Quelques nuages, Couvert, Brouillard, Pluie légère, Pluie,
  Orage, Neige). Dans les deux cas des boutons compacts, icône à gauche du nom
  (METEO§9.1). Température, vent et heure
  sont proposés par condition + heure + stack météo, tous corrigeables.
- **L'état de piste** : un select, et **ses quatre vraies valeurs sous lui**,
  en lecture seule, avec le vocabulaire de CM (`INITIAL GRIP`, `GRIP TRANSFER`,
  `RANDOMIZATION`, `LAP GAIN`). Un état est un objet nommé porteur de quatre
  valeurs, que l'écran reçoit. « Auto » a les valeurs de Green, et **une seule
  phrase dit son repli**. Ce qui identifie « Auto » est le drapeau
  `weather_defined`, jamais un grip à 0.
- **Les presets d'état de piste de CM** (`…\Presets\Track States`) s'ajoutent
  **après** les sept entrées du jeu, par ordre alphabétique ; le groupe est
  absent quand il n'y en a aucun. Lecture seule — Pit Box n'écrit rien chez CM —,
  lue **à l'ouverture de l'écran**. Leur **description** s'affiche sous les
  quatre valeurs, comme celle des natifs. Les pourcentages **s'arrondissent**
  (une troncature rendrait 28 pour `0.29`). Bornage large, au sens physique (un
  pourcentage entre 0 et 100, un lap gain d'au moins 1). Un fichier illisible
  est ignoré en silence. L'identité d'un état est son **nom de fichier**, comme
  chez CM.
- **Heure** : la journée entière, au pas de **10 minutes**, dernier cran à
  23:50. **La bande jour/nuit est sous le curseur**, poignée alignée, et
  **datée** (la date effective écrite au-dessus, jamais seulement en
  infobulle) : nuit, crépuscule civil, plein jour, avec deux repères cliquables
  à l'heure exacte du lever et du coucher.
- **Vitesse du temps** sous la bande : combien de fois plus vite que le temps
  réel passe la journée, de ×1 à ×60 (`TimeMultipler` du preset). Grisée en
  Réelle maintenant, dont l'horloge est celle du monde — l'usure et le
  carburant ne la suivent pas non plus.
- **« Usure et carburant suivent la vitesse du temps »**, une case de
  Simulation : cochée, l'usure des pneus et la consommation sont multipliées
  par la vitesse du temps, pour qu'une course accélérée use et consomme autant
  qu'une vraie. Le curseur garde le réglage de base ; à côté, ce que le jeu
  reçoit (« 100 % → 400 % »). **Bornée à ce que Content Manager accepte** —
  usure ×5, consommation ×50 —, sans quoi il rognerait en silence. En course
  avec des adversaires, un avertissement le dit : l'IA ne s'arrête pas toujours
  au stand pour des pneus ou de l'essence. Décochée par défaut.
- **La bande ne s'invente pas** : ce sont les entrées que CSP lit (`sun.rs`).
  Position et fuseau viennent de la position placée à la main (§6.5 de
  `SPEC.md`, fuseau approché), puis de `extension/config/data_track_params.ini`, puis
  de sa copie chez Content Manager, puis des `geotags` du `ui_track.json`
  (toutes les formes rencontrées ; ceux des circuits Kunos, littéralement
  `["lat", "lon"]`, sont ignorés), le fuseau étant alors approché d'après la
  longitude et le survol le disant. **Sans position, pas de bande.** L'heure se
  lit sur l'horloge locale du circuit, heure d'été comprise.
- **La date que suit le soleil** : `[SEASONS] ALLOW_ADJUSTMENTS` de
  `track_adjustments.ini`. Seul `0` détache le soleil du calendrier ; sinon il
  suit la date que porte la session, et **la date du jour** à défaut (mesuré en
  jeu). Le script météo n'y change rien.
- **Saison** optionnelle : un champ date (en premier) puis quatre cartes ;
  choisir une saison reporte la date du milieu de saison, corriger la date ne
  désélectionne pas la saison.
- **Une bannière d'ambiance** derrière tout le bloc montre ce qu'on vient de
  régler. Le ciel suit l'heure (même lever et coucher que la bande jour/nuit),
  la couverture et la saison ; le soleil suit sa course du lever au coucher
  dans le haut du bloc, sans en toucher le bord, tant que les nuages le
  laissent voir ; la nuit, la lune suit la même course du coucher au lever,
  à sa **phase réelle** à la date que CSP utilisera (la date du jour à défaut),
  et les étoiles s'allument au crépuscule, d'autant moins que le ciel est
  couvert ; une nuit claire reste immobile, lune comprise ; les nuages se
  multiplient avec la couverture ; pluie, neige,
  brouillard et éclairs s'animent. Tout ce qui bouge suit la composante
  est–ouest du vent (un vent d'ouest pousse vers la droite), et les nuages
  dérivent lentement même sans vent. Une pluie d'hiver tombe en neige à 2 °C
  d'air ou moins, jamais par la seule saison.
- **Le ciel de la bannière** est la météo choisie en Simple, et un ciel neutre
  peu nuageux en Réelle tant que rien n'est lu ; une fois lue, la météo de
  maintenant, ou pour une date passée le ciel du départ seul — tout le plan
  quand il est déplié (`METEO§14`). En Plan, un plan
  à créneaux fixes est **découpé en colonnes**, une par créneau, chacune aussi large
  que son créneau dure et vue à l'heure où il commence ; un plan généré (tiré au
  lancement) ou un plan Pure (non lu) montre sa météo d'ouverture. Un seul
  soleil et une seule lune, placés à l'heure de départ.
- **La bannière ne gêne rien** : décorative, sous des contrôles
  **translucides**, sur un fond assez sombre pour que leur texte reste lisible
  en plein soleil comme la nuit ; les gris du bloc sont éclaircis et le texte
  libre ombré pour la même raison. Seul le choix d'un plan reste opaque. Seule
  une nuit claire ne s'anime pas ; l'animation s'arrête hors écran ou fenêtre
  cachée, et se fige sous « réduire les animations » ou si les réglages
  (Général) la coupent.

### 3.4 Ce qu'une session retient d'un état de piste

**L'origine et le nom, plus les quatre valeurs résolues.** Ce qui part au jeu,
ce sont les nombres :

- un preset supprimé ou renommé dans CM ne modifie **jamais en silence** une
  session enregistrée ;
- **référence introuvable** : les quatre valeurs mémorisées s'appliquent, et le
  select garde l'entrée sous son nom suivi de `(introuvable)` ;
- **référence trouvée, valeurs différentes** : celles du preset gagnent.

Un réglage d'avant ce modèle ne porte qu'un pourcentage de départ : l'état
natif le plus proche est repris.

### 3.5 Grilles enregistrées et import Content Manager

**Une grille et une session sont deux objets.** Une session enregistre tout,
dont une **copie** de sa grille ; une grille n'enregistre que les adversaires
et le caractère du plateau (fourchette, agressivité), donc se rejoue ailleurs.
La charger ne touche ni à la météo, ni à l'heure, ni au type. **Une copie,
jamais un lien.** Liste plate avec recherche ; fichier JSON dédié, pas rangé par
type.

**Import des presets Content Manager, jamais synchronisation** : on lit une
fois et on convertit. Deux dossiers sont parcourus récursivement : `Race
Grids\` et `Quick Drive\` (dont la grille s'importe aussi). **Seuls `ModeId: "custom"`
(la grille fixe de CM) et `"manual"` (une liste composée à la main) deviennent
une grille** : les autres modes de CM décrivent une règle de tirage, et ils sont
nommés dans le rapport. **L'import aboutit toujours** : un
fichier corrompu est nommé, une voiture absente retirée en le disant, une
voiture désactivée gardée (la garde d'activation la rallume). La proposition
d'import et le bouton permanent vivent sur la page d'import de mods ; un refus
est définitif. Le format mélange nombres en chaînes et en flottants : le
lecteur accepte les deux.

**Presets de session par type** : chaque type a son preset mémorisé, et toute
modification vaut pour les prochaines sessions du même type, dans
`launch_state.json` (écrit côté Rust, distinct de `session.json`). **Une
écriture ratée ne passe pas inaperçue** (règle d'or n°6) : réessayée une fois
avec l'état le plus récent, journalisée, puis signalée par la notification
« Vos réglages ne sont pas enregistrés ».

**Sessions enregistrées : deux boutons dans la colonne de session, et une modale.**
Grilles et sessions partagent la même modale. **L'action se place au niveau de
ce qu'elle enregistre** : `Grilles enregistrées ▾` (un menu : enregistrer,
charger) dans l'en-tête du plateau ; `Enregistrer la session…` et `Charger la
session… (N)` dans la colonne, sous le bouton de lancement, sur les deux pages de
l'écran de session — loin des boutons de la grille, pour qu'on ne les prenne pas
pour une même famille. La liste n'est **pas filtrée par
type** — un filtre invisible fait croire qu'une sauvegarde a échoué — mais
**triée** type courant en tête ; charger une session bascule le type.

**Contenu d'une session enregistrée** : les réglages **et le duo** — voiture et
skin, circuit, tracé et **skins de circuit actifs** (`trackSkins`). Le
chargement passe par le duo de session (`pickSession`), et remet les skins de
circuit **à l'identique** (ceux qui manquent activés, ceux en trop désactivés) ;
une sauvegarde sans le champ n'y touche pas.

**Chargement partiel** : un mod supprimé n'interrompt jamais le chargement — la
sélection courante est gardée pour ce qui manque, le tracé retombe sur le
défaut, et un **bandeau jaune** en tête d'écran énumère ce qui n'a pas pu être
rétabli, jusqu'au chargement suivant ou au lancement.

### 3.6 Une session enregistrée est un preset Content Manager

**Le format de sauvegarde est celui de CM**, `.cmpreset`, dans son dossier
(`%LocalAppData%\AcTools Content Manager\Presets\Quick Drive\Pit Box\`) : une
session réglée dans Pit Box se lance aussi depuis CM, et les presets composés
dans CM apparaissent dans Pit Box. **Un nom, un fichier** : deux types ne
peuvent plus avoir une sauvegarde du même nom, et la modale demande avant
d'écraser.

- Le fichier vient **du constructeur du lancement lui-même**
  (`quickdrive::preset_value`) : ce qui est enregistré et ce qui est lancé ne
  peuvent pas diverger.
- **Le bloc `PitBox`** : nos fichiers portent une clé de premier niveau avec
  l'instantané complet (skin du joueur, intention météo, skins de circuit,
  jetons du vivier, tenue du pilote — que le format de CM ne porte pas), et
  c'est **elle seule** qui est relue. CM l'ignore ; s'il la perdait, le fichier
  se relirait comme un preset de CM.
- **Les presets de CM sont listés, avec un badge**, et se chargent au mieux. Ce
  que le format ne porte pas est **dit** dans le bandeau du chargement partiel :
  le skin du joueur (celui en place est gardé), le plateau quand le preset
  **tire** ses adversaires, la température de piste.
- **Drag, Drift, Time attack** sont nommés en ligne grisée avec leur raison, et
  ne comptent pas dans le décompte du bouton.
- **Un preset qu'on n'a pas écrit ne se supprime pas** : la croix n'est que sur
  les nôtres, et le backend refuse un fichier sans bloc `PitBox`.
- **Sans Content Manager**, les presets vont dans
  `app_config_dir/Quick Drive/Pit Box/`, même format.
- **Migration** : `saved_sessions.json` est relu une fois, chaque entrée réécrite
  en preset, puis le fichier renommé ; une entrée illisible est journalisée et
  sautée.

## 4. Aperçu 3D des voitures

Deux aperçus **coexistent**, parce qu'ils ne rendent pas le même service.

**L'aperçu intégré** remplace la photo dans la **zone héros** de la fiche
voiture. Ce qu'il fait — plateau tournant, reflet au sol, greffes CSP, pilote,
braquage, cache, états de chargement et de repli — est dans
`SPEC-preview-3d-kn5.md`. Côté fiche :

- **Actif par défaut**, avec une bascule discrète en bas à droite du héros pour
  revenir à la photo ; ce choix est mémorisé.
- **Le skin sélectionné sur la fiche est appliqué au modèle**, sans repasser par
  la photo.
- **Une couche activée ou retirée rafraîchit tout** — modèle, liste des skins et
  vignettes — et le skin regardé se retrouve **par son identité**, pas par son
  rang.
- Le pilote affiché au volant se choisit sur son écran (SESSION§5).

**L'aperçu natif** (bouton de la fiche) lance `acshowroom`, pour le rendu fidèle
du jeu : un **processus indépendant**, par-dessus l'app, que l'utilisateur ferme
lui-même. Une animation de chargement en haut à droite de l'image accompagne son
démarrage. **Réglage** : le décor (`content/showroom/<id>`), parmi ceux
installés — défaut `studio_white`, le seul instantané et sans musique. Intégrer
sa fenêtre dans la page a été abandonné (`showroom-3d-preview-research.md`).

---

## 5. Écran Pilote

Choisir le pilote qu'on voit au volant : son **corps** (le mannequin 3D) et sa **tenue** en trois pièces — casque, combinaison, gants —, **par voiture**, avec deux tenues par défaut (rue, course), et le poser en jeu au lancement de la session. L'écran est décrit en entier dans `SPEC-ecran-pilote.md` (`PILOTE§`) ; on y entre par la ligne `PILOTE` de la colonne de session (SESSION§1).
