# Instruction Claude Code — refonte des écrans de championnat

**Nature du chantier** : refonte d'UX. Le modèle (`SPEC-championnats.md`,
`SPEC-disciplines.md`) change peu : un verrou de plus sur un championnat
lancé (§2), des données de plus dans les règlements livrés (§8). Tout le
reste est l'ordre dans lequel les écrans montrent ce qui existe déjà, et ce
qu'ils laissent faire selon le moment de la saison.

**Maquette** : `maquettes/pitbox-championnats-refonte.html` (2026-12-11),
quatre écrans interactifs, plus trois pour l'assistant le 2026-12-13 (§3.8). **Elle apporte l'UX, jamais l'UI** : disposition,
ordre de lecture, ce qui est groupé avec quoi, quel geste fait quoi. Ses
couleurs sont des valeurs en dur recopiées des jetons de `global.css` ; ses
contrôles sont du HTML nu qui imite nos composants ; sa météo est un dessin
fixe. À la construction, tout cela vient de l'app (§1). En cas d'écart entre
la maquette et ce document, ce document fait foi ; une fois livré, c'est
`SPEC-championnats.md` qui fait foi, et ce document reste pour ses arguments,
comme `LOT5-refonte-ecran-session.md`.

**Ce qui a déclenché la refonte** (essai de Théo sur une saison de Super
Tourisme 1999, 2026-12-10) : la création demande de tout remplir au même
niveau ; les résultats sont en bas de la manche ; une séance courue garde ses
champs, son bouton Démarrer devenu « Rejouer », et « + Séance » ; après un
Alt+Tab, l'écran ne dit pas qu'une séance est en piste ; rien ne propose de
relancer après une erreur technique ; « 1 groupe(s) » ne dit pas à quoi il
sert ; le plateau ne dit pas combien d'usines et d'indépendants mettre ; la
discipline se choisit dans une liste trop longue ; rien ne dit combien de
temps durent les séances réelles.

**Deux principes, à appliquer en cas de doute :**

1. **Un championnat a trois temps, et l'écran montre celui où l'on est.**
   Brouillon : tout se règle. Lancé : la forme de la saison est figée, seul ce
   qui n'est pas encore couru se règle. Couru : une séance est un résultat,
   plus un formulaire. Le brouillon sert enfin à quelque chose : c'est le seul
   moment où l'on change la forme.
2. **Un seul geste principal par écran : la séance suivante.** Les autres
   gestes (recourir, simuler, passer) existent, en second rang, et disent ce
   qu'ils effacent.

---

## 1. Règles communes

### 1.1 Le design system fait foi

Couleurs : les jetons de `styles/global.css` (`--rosso`, `--rosso-dim`,
`--rosso-border`, `--panel`, `--card`, `--raised`, `--line`, `--muted`,
`--faint`, `--yellow`, `--green`, `--blue`). La maquette n'introduit aucune
couleur : chaque valeur en dur y est l'une d'elles, à retraduire. Le rouge
garde son barème (`SPEC.md` §7.2ter) : un seul bouton plein par écran, celui
du principe 2. Libellés : les quatre niveaux de `global.css`
(`.lbl-screen`, `.lbl-sub`, `.lbl`, `.lbl-key`).

### 1.2 Les composants existants d'abord

| Besoin dans la maquette | Composant à reprendre |
| --- | --- |
| onglets d'un championnat, des résultats | `Tabs` |
| Simple / Plan / Réelle, choix de part, d'état de maquette | `Seg` |
| nombres d'usines, d'indépendants, de manches | `NumberStepper` |
| part de course « sur mesure » | `Slider` |
| liens qui suivent la durée | `Switch` |
| tableaux de résultats, de plateau, de classement | `DataTable`, `ColumnsMenu` |
| attente d'une lecture | `LoadingState`, ou son anneau seul dans un bloc |
| confirmations (recourir, modifier le format) | `Modal` |
| ciel d'un jour, plan déplié | `WeatherAmbience`, `PlanBand`, `PlanReveal`, `WeatherIcon` |
| choix de météo et de conditions | `WeatherChoiceEditor`, `ConditionsEditor` |
| classes et catégories | `CategoryBadge`, `ClassesEditor` |
| écuries et hiérarchie | `TeamsDialog`, `HierarchyDialog`, `BalanceDialog` |
| règles d'une séance | `SessionRules` |

Un composant neuf ne naît que pour ce qui n'existe nulle part : la tuile de
discipline avec sa silhouette (§3.2), la frise des saisons (§3.3), la frise du
week-end (§5.2), la barre d'action (§5.3). Chacun va dans
`components/championship/`.

### 1.3 La météo garde son ciel animé

La maquette dessine la météo en pictogrammes fixes : c'est une maquette. À
l'écran, **chaque jour de la frise garde la bannière d'ambiance de l'agenda
actuel** (`WeatherAmbience`, `SESSION§3.3`, `CHAMP§14.3`) : ciel, nuages,
pluie, soleil sur sa course, avec ses règles de sobriété (arrêt hors écran,
mouvement réduit, réglage Animations). Le plan déplié reste dessiné dans les
bannières (`CHAMP§14.3`), jamais une seconde fois dans le bloc Météo.

### 1.4 Le reste vaut comme ailleurs

Tout libellé passe par `t()`, dans les cinq langues. Tout geste se fait aussi
à la manette (`gamepadNav.ts`) : tuiles et options sont des boutons, jamais des
`div` cliquables. Rien de ce qui existe aujourd'hui ne disparaît sans être
nommé ici (§10).

---

## 2. Les trois temps d'un championnat

Les états existent (`CHAMP§3`, « Passage d'état ») ; ce qui est neuf, c'est ce
que chacun permet.

| | Brouillon | Lancé | Terminé |
| --- | --- | --- | --- |
| Règlement, format de week-end de la saison | modifiable | **figé** | figé |
| Calendrier | libre | les manches **pas encore courues** : ajout, retrait, date, circuit | figé |
| Forme d'une manche (ses séances) | libre | libre tant qu'aucune séance n'est courue, puis **« Format de la manche… »** (§5.6) | figé |
| Durées, météo, conditions | libres | celles des séances **pas encore courues** | figées |
| Plateau | libre | ajout d'engagés, livrées, IA ; **un engagé qui a un résultat ne se retire pas** | figé |
| Résultats | — | recourir, pénalités | pénalités |

**Pourquoi figer le règlement et le format de saison** : changer de barème ou
de week-end au milieu d'une saison réécrit un classement déjà vécu, sans que
rien ne le montre. Les jeux de F1 ferment aussi les réglages d'un week-end
dès qu'il commence. Celui qui veut une autre forme duplique la saison
(`CHAMP§3.1`) : la copie est un brouillon.

**Ajouter une manche en cours de saison reste permis** : les calendriers réels
changent. **Retirer un engagé qui a couru ne l'est pas** : ses points
disparaîtraient du classement des autres.

**Revenir au brouillon** est possible tant qu'aucune séance n'a de résultat :
« Démarrer la saison » se défait. Après, non.

**Un figé se dit, il ne se cache pas.** Le champ reste visible, en lecture
seule, avec sa raison au survol (« Figé : la saison est lancée ») ; jamais un
champ qui disparaît.

---

## 3. Créer un championnat : l'assistant

« Nouveau championnat » ouvre un assistant pleine page à la place de la boîte
qui ne demande qu'un nom. **Cinq étapes, et chacune a un défaut** : enchaîner
« Continuer » cinq fois donne une saison courable. L'assistant ne crée rien
avant la fin, sauf « Enregistrer en brouillon », offert à chaque étape.

### 3.1 La forme de l'écran

Trois colonnes, maquette écran 1 :

- **à gauche, les étapes**, numérotées (c'est une suite) : chacune dit, sous
  son nom, le choix fait ou « À venir » ; un clic y revient ;
- **au centre, l'étape** : une question en titre, une phrase qui dit ce que le
  choix décide, puis le choix ;
- **à droite, « Votre saison »** : le récapitulatif qui se remplit au fil des
  étapes — discipline, règlement, week-end, durée par manche, plateau,
  calendrier — avec le tracé de la première manche quand elle est connue. Il
  dit que tout reste modifiable jusqu'au départ.

En bas, « Retour » et le bouton plein « Continuer », qui devient « Créer le
championnat » à la dernière étape. Le **nom** se demande dans le
récapitulatif à la dernière étape, prérempli du nom du règlement
(« Super Tourisme 1999 »).

À la fin, le brouillon est créé et l'écran du championnat s'ouvre **sur
Préparation** (§4.2).

### 3.2 Étape 1 — Discipline

Une grille de tuiles, une par discipline de `SPEC-disciplines.md` : une
silhouette de voiture (SVG en trait, couleur `--txt2`, une par discipline),
le nom, une ligne qui dit ce qu'on y court, et ce que Pit Box en livre
(« 78 saisons », « cinq formats »). Deux tuiles en pointillé ferment la
grille : **Mes règlements** et **Importer un .champ** (`CHAMP§11`).

**C'est ce qui remplace la liste déroulante trop longue** : dix disciplines se
voient d'un coup, avec de quoi les distinguer. La silhouette n'est pas une
décoration : elle dit « monoplace » ou « berline » plus vite qu'un nom.

### 3.3 Étape 2 — Saison

Une **frise** des années de la discipline : chaque ère ou série est une bande
sur l'axe du temps, chaque saison livrée un point ; la saison choisie est
marquée. Sous la frise, les années de la bande choisie en puces, puis la fiche
courte du règlement : le texte de l'ère et de la saison, le barème, les
bonus, les classes, ce que Pit Box arbitre. « Voir la fiche complète » ouvre
l'écran Règlements (`DISC§7.1`).

Défaut : la saison la plus récente de la discipline. Pour Mes règlements, la
frise laisse place à la liste des règlements de l'utilisateur.

### 3.4 Étape 3 — Week-end et durées

**Le week-end réel d'abord** : les séances du format conseillé par le
règlement, chacune en barre proportionnelle à sa durée réelle (minutes, ou
kilomètres convertis en durée estimée), avec la source sous le tableau. Puis
**la part** :

| Choix | Courses | Essais | Qualification |
| --- | --- | --- | --- |
| Réel | 100 % | réels | réelle |
| Moitié | 50 % | courts | courte |
| Quart | 25 % | courts | courte |
| Sprint express | 15 % | aucun | courte |
| Sur mesure… | un curseur de 10 à 100 % | courts | courte |

**La part ne règle que les courses** (course, course sprint) : une
qualification où l'on ne boucle pas un tour lancé n'en est plus une. Les
essais et la qualification ont chacun leur `Seg` sous la part — essais
réels / courts / aucun, qualification réelle / courte —, préréglé par la part
comme au tableau, et que le joueur change à son gré.

**Une durée courte se compte en tours** du circuit de la manche : 5 tours de
qualification (un de sortie, trois lancés, un de retour), 6 tours d'essais.
Un tour dure la longueur du tracé à 150 km/h, ou 2 min quand elle est
illisible ; la durée s'arrondit aux 5 minutes supérieures et ne dépasse
jamais la réelle (ou celle du format). Une qualification de 5 min à Brands
Hatch Indy, ≈ 15 min à Spa, ≈ 45 min au Nordschleife. Comme les distances,
ces durées se calculent par manche à la création ; « ≈ par manche » et
chaque option de la part en font la moyenne sur les manches prévues. Plus de
plancher « une minute » : la durée courte en tient lieu ; une course garde
son plancher d'un tour.

Les barres raccourcissent sous le geste, la durée réelle restant en pointillé
derrière, et chaque option dit la durée de roulage d'une manche (« ≈ 1 h par
manche »). Une qualification sur un tour reste d'un tour ; une qualification
en groupes (`DISC§14.3`) ou par pilote (`DISC§11.3`) prend la durée courte
pour chaque groupe ou chaque pilote ; l'écran d'une manche laisse saisir
toute durée à la main.

**Ce qui suit la durée** : temps qui passe, usure des pneus, consommation. Liés
par défaut au facteur inverse de la part (×2 pour la moitié), ce qui garde la
stratégie d'une course entière — c'est le mécanisme de `DISC§3` (« La longueur
de course ») et de `SESSION§3.3`, exposé au lieu d'être deviné. Chacun se
détache d'un `Switch` pour rester à la vitesse réelle.

Sans durées sourcées (§8), l'étape le dit en une phrase et part des durées du
format de week-end ; la part s'applique à leurs courses.

### 3.5 Étape 4 — Plateau

**La forme du plateau d'après la saison** : combien de voitures, réparties par
classe ou catégorie (usines et indépendants pour le Super Tourisme), et
combien de voitures par écurie. Un `NumberStepper` par classe ; des barrettes
dessinent le plateau, groupées par écurie. Sans donnée de plateau (§8), le
défaut est celui du générateur d'aujourd'hui.

**Les écuries**, un choix parmi trois :

- créer les écuries de la saison, nommées d'après leur voiture
  (« Écurie Pageau ») — le défaut quand le règlement a des écuries ;
- **reprendre des écuries enregistrées** : la bibliothèque des écuries
  (`CHAMP§4`), groupées par le championnat où elles servent déjà, comme on
  choisit un plan météo enregistré ;
- sans écuries (le classement des écuries n'est alors pas tenu).

**Les voitures conseillées** (`suggested_cars` du règlement) en puces, chacune
« installée » ou « à installer » avec son lien quand il est connu (`MCP§8`).
Puis la voiture du joueur et sa classe. Le reste se fait au plateau (§7) :
l'assistant ne montre pas la ligne par engagé.

### 3.6 Étape 5 — Calendrier

Le nombre de manches en trois choix (court, moitié de la saison, saison
complète), puis la liste proposée : **les circuits installés qui collent à la
saison**, un par manche, chacun marqué « installé », « à la place de … » quand
c'est un remplaçant, ou « à installer » avec son lien. Les dates partent de
la première manche réelle à la cadence de la saison (`CHAMP§5.6`). La météo
de saison prend le défaut du règlement ; « Réelle » est proposée pour une
saison historique.

Sans calendrier réel dans les données (§8), la liste se remplit de circuits
installés du pays et de l'époque, et le dit.

---

### 3.7 Ce qui va avec la discipline (lot 8)

Constat, Grand Prix 2021 : un calendrier trié par la seule année (Akina,
Aspertsham, le tracé drift de Tor Poznań, des tracés freeroam), la voiture du
joueur dans une liste de 300, un plateau d'**une** voiture pour dix demandées,
les adversaires choisis seulement après coup, toutes les écuries de toutes
les saisons, et une météo « du règlement » qu'aucun règlement n'a.

**Un plateau ne se crée jamais plus petit que demandé sans le dire.** L'étape
Plateau montre le vivier trouvé avant la création (« 3 voitures trouvées pour
10 places ») ; un vivier vide le dit (seule la voiture du joueur courrait),
un vivier plus petit que le plateau dit que ses voitures se répètent, et les
deux proposent d'élargir le vivier.

Constat suivant, Grand Prix 2021 avec une seule voiture de la saison (la
Formula Hybrid 2021, quarante-sept livrées) : même époque, toutes époques et
même catégorie ne trouvent rien, « À la main » est choisi sans voiture, et
« même voiture », que le générateur de l'écran Plateau a, manquait. Donc :
« Même voiture » revient juste après les conseillées, chaque choix porte son
compte dans son libellé, le défaut est le premier choix qui remplit les
places (sinon le plus fourni, jamais « À la main »), l'avertissement propose
le choix qui répare (« Prendre Même voiture (46 voitures) »), et en même
voiture les livrées d'une même écurie forment les écuries du plateau, à leur
nom. Le joueur choisit sa livrée : son écurie ouvre le plateau, les
suivantes dans les dossiers viennent après (sur la Formula Hybrid 2021, les
écuries fictives passaient sinon avant les vraies). La règle complète :
CHAMP§14.1bis, étape Plateau.

**Ce qui va avec une discipline** est une table des données livrées
(`championship/data/fits.json`), pas un composant :

- les **catégories de circuit acceptées** (`#circuit`, `#street`, `#oval`,
  `#karting`) ;
- deux listes communes à toutes les disciplines : les catégories qui
  **écartent un circuit entier** (`#touge`, `#freeroam`, `#a2b`, `#rally`,
  `#rallycross`, `#hillclimb`, `#test`), et celles qui ne disent qu'**un
  tracé** d'un vrai circuit (`#drift`, `#drag`) : un circuit qui les porte
  reste s'il porte aussi une catégorie acceptée, et c'est son tracé qui est
  écarté par le nom. Les catégories d'un circuit sont l'union de celles de ses
  tracés : Barcelone porte `#drift` pour son tracé drift ;
- les **mots qui écartent un tracé** ou un circuit par son nom : `drift`,
  `freeroam`, `2way`, `drag`, `touge` ;
- les **familles et tags de voiture acceptés** (taxonomie de la
  bibliothèque, TAXO§3.2) : une voiture va avec la discipline si elle porte un
  des tags, ou appartient à une des familles.

**Le calendrier proposé** : le calendrier réel quand il est sourcé ; sinon, ou
pour remplacer une manche dont le circuit manque, seulement des circuits
acceptés sur un tracé accepté, les plus proches de l'année de la saison,
ceux sans année ensuite. S'il n'y en a pas assez pour le nombre de manches,
l'étape le dit et propose moins de manches au lieu de compléter avec
n'importe quoi.

**La voiture du joueur** se choisit dans une fenêtre : recherche par nom,
vignettes, un filtre « Correspond à la saison » coché par défaut (la table,
puis l'année la plus proche), les voitures conseillées installées en tête.

**Les adversaires** se choisissent dans l'étape Plateau : voitures
conseillées, même famille et époque (la table, à dix ans de la saison), même
catégorie que le joueur, ou à la main. Par défaut les voitures conseillées
installées, sinon même famille et époque. Le vivier trouvé est montré avant
la création ; « élargir » passe des voitures conseillées à la famille et
l'époque, puis à la famille sans l'époque.

**Les écuries enregistrées** (étape Plateau, panneau du plateau, fenêtre
« Écuries… ») : par défaut celles des saisons de la même discipline, avec
« Toutes les écuries » à côté ; la fenêtre « Écuries… » a une recherche et
met les écuries de la saison en premier.

**La météo de la saison**, trois choix : **fixe** (un même ciel pour toutes
les manches, la météo simple), **tirée par manche** (un plan généré par
intention — sec, variable, humide, METEO§5 — posé sur chaque manche, qui le
tire sur sa graine), **réelle** (les archives au lieu et à la date de chaque
manche, pour une saison datée). Pas de plan à l'échelle de la saison : un
plan se choisit par manche.

### 3.8 Deuxième passe (lot 9, 2026-12-13)

Maquette : écrans 5 à 7 de `maquettes/pitbox-championnats-refonte.html`.

Constat, essai de Théo sur le championnat du monde 2024 et le Groupe C : on ne
comprend pas les points de la frise ; on ne voit pas où sont les saisons
réelles sans ouvrir chaque époque ; 2024 disparaît dès qu'on ouvre une autre
époque, et les règlements sans année s'affichent sous chacune ; la dernière
époque est coupée au bord droit. Au plateau, les barrettes n'ont pas de
légende, la classe de la voiture du joueur n'est écrite nulle part, et les
catégories de pilote sont quatre boutons sans explication. Au calendrier, les
layouts s'affichent par leur nom de dossier (`acf_chicane_24h`, `a`), « ≈ 5 h
06 par manche » ne veut rien dire en endurance, et rien ne se change avant la
création. La météo de saison est trois boutons nus, puis « Inherited from
season » sur la manche. Le niveau et l'agressivité des adversaires ne sont
pas dans l'assistant.

**La frise (étape Saison).**

- Elle ne montre que des saisons datées. Chaque époque est une bande, avec son
  nom, ses années et son nombre de saisons réelles écrits dessous. Un
  règlement qui couvre plusieurs années sans saisons séparées (Monde
  2014–2016) est une bande pleine, sans points.
- **Une saison réelle se voit sur la frise même** : l'icône calendrier en
  `--rosso-bright` à la place du point. Une légende au-dessus dit les trois
  signes (une saison, une saison réelle, un règlement sur plusieurs années).
- Les **règlements sans année** quittent les puces des années. Ils forment la
  dernière bande de la frise, « Aujourd'hui », après la dernière époque datée,
  séparée d'un petit espace sans coupure, en pointillé, plus large qu'une
  saison seule ; dessous, « sans année » et leur nombre. La choisir montre ses
  règlements en puces sous leur nom court (« Monde », « Europe 4 heures »,
  « Amérique du Nord ») ; leur fiche commence par « Inspiré de… » et dit
  « pas de calendrier réel : Pit Box propose des circuits récents ». La
  légende gagne « aujourd'hui : sans année, sans saison réelle ». Une
  discipline sans règlement sans année n'a pas cette bande. (Révisé le
  2026-12-14 : une ligne à part sous la fiche, « Règlements d'aujourd'hui »,
  ne disait pas que c'était l'un ou l'autre, et choisir l'un n'allumait rien
  sur la frise.)
- **Le temps est compressé** (révisé le 2026-12-14 : sur un axe proportionnel,
  les époques de Prototypes étaient tassées aux bords et leurs étiquettes
  débordaient). Chaque époque est aussi large que ses années, au moins
  quatre ; un trou de plus de trois ans devient une coupure de largeur fixe
  (≈ deux ans), « · · · » et « 21 ans » en `--faint` ; un trou de trois ans
  ou moins garde sa vraie largeur. Plus de repères d'années sur l'axe.
- **Une seule ligne d'étiquettes**, jamais empilées : le nom court de
  l'époque, sans la discipline (« Groupe C », « Monde »), ses années, son
  nombre de saisons réelles. Le nom complet du règlement reste dans la fiche.
- Choisir une époque choisit sa saison réelle la plus récente, sinon sa
  dernière saison. Une saison sans calendrier réel le dit dans sa fiche
  (« pas de calendrier réel : Pit Box propose des circuits de l'époque »).

**L'époque se raconte.** Sous la frise, un encadré par époque : trois phrases
(la règle, ce qu'elle a produit, comment l'époque finit), les voitures qui
l'ont marquée, et ce qui la rend différente à courir. Un texte par époque, pas
par saison. Ce sont des textes livrés, en clés i18n, écrits et sourcés comme
les données de saison, époque par époque, à la demande. Sans texte, l'encadré
n'apparaît pas. Ils peuvent nommer des voitures, des marques et des championnats réels
(décision au §11) ; un nom de règlement, jamais.

**Le plateau (étape Plateau).**

- Une saison réelle rappelle son plateau en une ligne (« Plateau réel 2024 :
  18 Hypercar (7 équipes de deux voitures, 4 voitures seules) et 18 LMGT3 »)
  et propose « Revenir au plateau réel » dès qu'un nombre change.
- Une ligne par classe : sa couleur, son nom, une phrase qui dit ce que c'est,
  le `NumberStepper`, les barrettes groupées par écurie, et le vivier sous les
  barrettes (« 12 voitures installées · 7 équipes de deux, 4 seules »). Une
  classe sans voiture installée le dit là, en `--yellow`, avec une recherche
  web comme pour une manche manquante. Les couleurs de classe se distinguent
  aussi par la clarté (`--txt`, puis `--blue`, puis `--orange`).
- La voiture du joueur porte sa classe.
- **La catégorie de pilote s'explique** : sous le `Seg`, un encadré en deux
  colonnes. « En vrai » : la FIA classe chaque pilote selon son niveau, et ce
  que la catégorie impose dans la discipline (en LMGT3, un Bronze par
  équipage, qui qualifie la voiture), puis une ligne par catégorie. « Dans Pit
  Box » : la catégorie règle le niveau des pilotes IA et leur pastille
  (CHAMP§7.3), et la catégorie du joueur dit avec quelles voitures du plateau
  il roule. Les textes sont ceux de l'infobulle de la pastille.
- Les choix d'adversaires à zéro sont grisés ; une ligne sous la rangée dit
  ce que donne le choix courant (« 44 voitures de 2019 à 2026, rangées dans
  leur catégorie »), ou pourquoi il est vide.
- **Le niveau et l'agressivité des adversaires** entrent dans l'étape : les
  deux réglages du générateur (CHAMP§7.1, niveau central et agressivité),
  chacun en curseur avec un mot (Débutant, Intermédiaire, Confirmé, Très
  rapide ; prudents, normaux, combatifs). Avec des catégories, le niveau
  décale toutes les plages ensemble et montre celles qui en résultent
  (« Platinum 95–100 · Gold 90–95… ») ; sans catégories, c'est le centre du
  générateur. Défaut : celui du générateur aujourd'hui.

**Les manches (étape Calendrier).**

- Chaque ligne : le circuit, le **nom d'affichage du layout** (jamais le nom
  de dossier, rien pour le layout principal), la longueur de sa course (6 h,
  24 h, 1 812 km, ou la durée estimée), l'état, la date, puis `Changer` et
  `×`.
- `Changer` ouvre sous la ligne une recherche et des suggestions, prises au
  même filtre que le calendrier proposé (§3.7), chacune avec sa raison
  (« même région », « déjà au calendrier »). La manche garde sa date et sa
  référence réelle (« à la place de Lusail International Circuit »).
- Une manche dont le circuit manque a une bande `--yellow` sous sa ligne :
  « Choisir un autre circuit », « Chercher sur le web ».
- `×` retire la manche ; « + Ajouter une manche » en ajoute une à la fin,
  datée à la cadence de la saison, recherche ouverte.
- Court, moitié et saison complète restent le point de départ ; en changer
  repart de la liste proposée, ce que le libellé dit si des manches ont été
  modifiées.
- Le récapitulatif dit les longueurs (« 6 h ×5, 1 812 km, 24 h, 8 h ») quand
  les manches ont chacune la leur, au lieu d'une moyenne.

**La météo de saison.** Trois cartes au lieu de trois boutons, chacune avec un
petit ciel (le composant de §1.3, en petit) et une phrase. Sous la carte
choisie, son panneau :

- **Fixe** : le ciel, la température de l'air et l'heure de départ, choisis
  maintenant. Ce sont les conditions par défaut de la saison (CHAMP§5.3).
- **Tirée** : un tirage d'exemple, une case par manche (ciel, température),
  qui se tire à la création et se retire manche par manche.
- **Réelle** : une phrase ; seulement pour une saison datée. Une manche
  remplacée garde la météo de la date réelle, sur son nouveau circuit.

Une ligne finale dit ce que l'installation permet, d'après la détection que
la météo fait déjà (METEO§3) : CSP, et Pure dont les plans se choisissent
alors manche par manche.

**Sur la manche, l'héritage se lit.** « Inherited from season » devient la
valeur : « Saison : clair, 22 °C, départ 14:00 », avec « Changer pour cette
manche » sur place. Une manche qui a sa propre valeur dit « Cette manche : … »
et « Revenir à la saison ». Les réglages de la saison changent toutes les
manches qui n'ont pas leur propre valeur (CHAMP§5.3).

Le niveau et l'agressivité des adversaires, eux, ne se règlent pas par
manche : ils se règlent pour la saison (Réglages) et pour chaque pilote
(Plateau). AC règle le niveau voiture par voiture, et l'onglet Plateau change
déjà chaque pilote.

## 4. L'écran d'un championnat

### 4.1 Les onglets suivent le temps

| Temps | Onglets, dans l'ordre |
| --- | --- |
| Brouillon | **Préparation**, Calendrier, Plateau, Réglages |
| Lancé, terminé | **Saison**, Calendrier, Plateau, Classement, Réglages |

**L'écran s'ouvre toujours sur le premier onglet** (aujourd'hui sur le
Calendrier). « Engagés » devient « Plateau ». « Saison », qui portait les
réglages, devient « Réglages » et passe en dernier : on y va pour changer
quelque chose, pas pour savoir où on en est. Son contenu ne change pas
(`CHAMP§14.2`), sauf ce que le §2 fige.

Dans l'en-tête, une pastille dit le temps : « Brouillon », « Manche 2 sur 3 »,
« Terminé ».

### 4.2 Préparation (brouillon)

Une liste de vérifications, chacune une ligne avec son état (fait, à
regarder), ce qu'elle a trouvé et son geste : règlement, week-end, plateau,
calendrier, contenu manquant (`CHAMP§5.2`), et chaque refus de la validation
(`CHAMP§13`). Le titre compte ce qui reste à regarder (« Presque prêt :
2 points à regarder »).

À droite, **« Démarrer la saison »**, le seul bouton plein, qui dit ce qu'il
fige (§2) et ce qui reste libre, puis ouvre la manche 1. Une validation qui
bloque le désactive et dit pourquoi.

### 4.3 Saison (lancé, terminé)

- **La prochaine manche** en tête : le tracé du circuit (`outline.png` du
  layout, comme les fiches), son nom, sa date, sa météo, ses courses, et
  « Préparer la manche » ;
- **le calendrier** en une rangée de cartes (`CHAMP§5.1`) qui prend toute la
  largeur : courue avec la position et les points, suivante, à venir,
  anomalie ;
- **le classement** des cinq premiers et du joueur, et le lien vers l'onglet.

Un championnat terminé montre à la place de la prochaine manche le podium du
titre.

### 4.4 Calendrier

Les cartes de `CHAMP§5.1`, mais **en grille qui remplit la largeur**
(aujourd'hui trois cartes étroites dans un écran vide). Glisser une carte
(`CHAMP§5.7`) n'est possible que pour les manches pas encore courues (§2).

---

## 5. L'écran d'une manche

Maquette écran 2 et ses quatre états. De haut en bas : l'en-tête, la frise du
week-end, la barre d'action, puis deux colonnes — les résultats à gauche, la
météo et les conditions à droite.

### 5.1 L'en-tête

Nom, rang (« Manche 1 sur 3 »), date avec le jour, circuit et layout, format
de week-end ; les flèches vers les manches voisines ; « Format de la
manche… » (§5.6). Le choix du circuit reste là (`CHAMP§5.2`), et suit le §2.

### 5.2 La frise du week-end

**C'est l'agenda de `CHAMP§14.3`, couché** : les jours de gauche à droite,
chacun avec sa bannière d'ambiance en fond (§1.3), et ses séances en cartes.
Entre deux départs, la marque de redémarrage (↻, « Le jeu redémarre ici » au
survol) ; entre deux séances enchaînées, un simple trait.

Une carte de séance dit sa sorte, sa durée, son heure (« ≈ 14:00 » si elle est
calculée) et **son état** :

| État | Marque |
| --- | --- |
| à venir | gris |
| suivante | filet `--rosso` |
| en piste | fond `--rosso-dim`, point qui bat |
| interrompue (aucun résultat, `RESULTAT§3.4`) | `--yellow` |
| courue | ✓ `--green`, et la place du joueur |
| simulée | ✓, et la marque « simulé » (`CHAMP§14.4ter`) |

**Une carte à venir se règle sur place** : durée, heure ou « ≈ », « Lui donner
son heure », « Enchaîner à la précédente », la règle de grille d'une course,
le retrait. **Une carte courue ne se règle plus** : un clic montre son
résultat (§5.4). « + Séance » n'existe qu'en fin de jour, et seulement tant
que la manche n'a rien de couru (§2).

**« 1 groupe(s) »** n'apparaît que sur une qualification d'un règlement qui
fait des groupes (`DISC§14.3`, `DISC§18`), et il se lit : « en 2 groupes de
12 : le plateau dépasse ce que le circuit accueille ».

### 5.3 La barre d'action

Sous la frise, **une seule barre** : la séance suivante, ses règles en une
ligne (`SessionRules`, `DISC§7.5`), et le seul bouton plein de l'écran, nommé
d'après elle (« Courir le sprint »). Il lance le départ qui commence par cette
séance (`CHAMP§6`) ; quand ce départ enchaîne plusieurs séances, le bouton
les nomme (« Courir la qualification et la course »). À côté, en lien, le
geste de rang deux : « Passer les essais » pour des essais,
« Simuler sans moi… » pour une course (`CHAMP§14.4ter`).

**Les boutons Démarrer par départ disparaissent**, et « Rejouer » avec eux
(§5.4).

La barre change selon l'état :

- **en piste** — quand un lancement de ce championnat est en cours, quel que
  soit l'écran d'où il est parti, et après un Alt+Tab : le nom de la séance,
  depuis combien de temps le jeu tourne, l'heure de jeu prévue pour la fin, la
  phrase « Pit Box attend le résultat : rien à faire ici », et « Revenir au
  jeu ». L'entrée Championnats du rail et la carte du championnat dans la
  liste portent la même marque. L'état vient du journal des lancements
  (`RESULTAT§`), pas de l'écran : il survit à une navigation ;
- **interrompue** — le jeu est revenu sans résultat : ce qui s'est passé, en
  une phrase tirée du journal du lancement ; « Relancer la séance » (bouton
  plein : même départ, mêmes réglages), « Voir le journal », et le geste de
  repli de la séance — « Grille au classement » pour une qualification (la
  course part alors du classement du championnat, `CHAMP§8.1`),
  « Simuler sans moi… » pour une course ;
- **tout couru** — « Manche terminée », et « Manche suivante ».

### 5.4 Les résultats, en haut

À gauche sous la barre : **un onglet par séance courue, la plus récente
d'abord**, ouverte par défaut. Le tableau de `CHAMP§14.4` (place, pilote,
classe, temps ou tours, points, pénalités ligne par ligne), et sous une
qualification la grille qu'elle donne quand Pit Box la construit. Sans
résultat, une phrase qui dit ce qui viendra là.

**Recourir** est un lien de l'onglet (« Recourir cette séance… ») : une boîte
dit ce qui sera effacé — le résultat de ce départ, et les grilles qui en
venaient — avant de mener à la barre d'action. C'est l'ancien « Rejouer »,
qui ne se trouve plus par accident.

### 5.5 La météo et les conditions

À droite, les blocs d'aujourd'hui (`WeatherChoiceEditor`, `ConditionsEditor`)
avec quatre changements :

- **leur portée se dit** en tête de bloc : « tout le week-end », le jour
  choisi dans la frise (`CHAMP§14.3` : cliquer un jour choisit ce que règlent
  les blocs), ou « séances à venir » une fois la manche entamée ;
- **une hauteur fixe** sous le `Seg` Simple / Plan / Réelle : passer de l'un à
  l'autre ne fait pas sauter la page, et une météo réelle plus bavarde ne la
  pousse pas ;
- **la lecture d'une météo réelle se voit** : à « Réelle », l'emplacement
  montre l'anneau de `LoadingState` et « Archives météo de *lieu*, *date*… »
  pendant la lecture (`CHAMP§5.5`), puis le résultat le remplace sans changer
  de hauteur ; une lecture qui échoue le dit à la même place ;
- **le figé du §2** : une note en pied de bloc (« Les séances courues gardent
  leurs conditions. Un changement ne touche que… ») ; tout couru, les blocs
  passent en lecture seule.

« Voir le plan » (`CHAMP§14.3`) disparaît : le plan se lit déjà dans les
bannières de la frise. C'est la réponse au doute sur l'affichage et le
masquage de la météo.

### 5.6 Modifier le format d'une manche entamée

« Format de la manche… » ouvre le choix du format (`CHAMP§6.1`). Sur une
manche qui a un résultat, une boîte prévient d'abord : les résultats de la
manche seront effacés, le classement recalculé. C'est le seul chemin pour
changer la forme d'une manche entamée.

---

## 6. L'écran de retour

L'écran de résultat d'un lancement de championnat (`CHAMP§14.4`) **reprend la
frise du §5.2** en tête, la séance qui vient d'être courue mise en avant, et
la barre d'action du §5.3 en pied. « Ce qui reste à courir » disparaît : la
frise le montre, sous la même forme que la manche. Le reste du `CHAMP§14.4`
ne change pas.

---

## 7. Le plateau

Maquette écran 4.

- **Un bandeau dit la forme du plateau** : les barrettes groupées par écurie,
  « 16 voitures : 5 écuries d'usine de deux voitures, 6 indépendants », la
  phrase du règlement qui dit qui marque quoi, et « Ajouter une écurie »,
  « Ajouter un indépendant » (ou la classe du règlement).
- **Les engagés sont groupés par écurie**, un tableau par écurie sous son nom,
  sa couleur, sa classe et sa voiture ; puis les engagés sans écurie, puis les
  invités (`DISC§4.7`). Le joueur est une ligne marquée de son écurie.
- **Colonnes par défaut** : pilote, livrée, IA, et « Piloter celle-ci ».
  Lest, bride, agressivité, nationalité restent, dans `ColumnsMenu` ; la
  hiérarchie et l'équilibrage (`CHAMP§4.2`) les règlent pour tous.
- **Les écuries enregistrées** dans un panneau à droite : celles de la
  bibliothèque qui ne sont pas dans la saison, groupées par championnat,
  avec « Reprendre ». C'est la réponse aux écuries d'un autre championnat qui
  apparaissaient sans qu'on sache d'où elles venaient.

---

## 8. Les données qui manquent aux règlements

L'assistant (§3.4 à §3.6) et le bandeau du plateau (§7) lisent trois choses
que les fichiers `src-tauri/crates/championship/data/*.json` ne portent pas
encore. Chacune s'ajoute **sourcée, ou pas du tout** — même règle que les
barèmes (`DISC§2`, « les barèmes, eux, sont exacts ») :

- **le week-end réel** : par séance, sa durée en minutes ou sa distance en
  kilomètres, et la source ;
- **le plateau** : sa taille, sa répartition par classe ou catégorie, le
  nombre de voitures par écurie. La forme par classe de voitures est prête
  (`CHAMP§7`) ;
- **le calendrier réel** : circuit, layout quand on le sait, date ; c'est le
  plus coûteux, il vient en dernier.

Par où commencer : le Super Tourisme 1998–1999, qui a servi à l'essai — deux
qualifications de 30 minutes, un sprint de 50 à 60 km, une course principale
de 100 à 140 km avec un arrêt obligatoire (règlement sportif, 1990sbtcc.com,
déjà cité dans `touring.json`) —, puis le Grand Prix.

Une valeur absente ne bloque rien : l'écran retombe sur ce qu'il fait
aujourd'hui et le dit en une phrase.

**Décidé le 2026-12-12 : Pit Box ne recommande ni circuit ni voiture.**
Aucun lien de téléchargement tenu à la main : un circuit ou une voiture
qui manque se cherche sur le web (`CHAMP§5.2`), et une manche réelle se rapproche
des circuits installés par ses noms et une table d'autres noms livrée
(`track_aliases.json`, quelques dizaines de lignes). Les saisons réelles se
remplissent **à la demande**, quand quelqu'un veut courir cette saison-là,
pas d'avance règlement par règlement.

---

## 9. Découpage

Dans cet ordre ; chaque lot se livre seul.

1. **Les trois temps** (§2) et les onglets (§4.1) : le verrou dans la crate
   (testé : ce qu'un championnat lancé refuse), les champs figés à l'écran,
   l'ouverture sur le premier onglet, Préparation (§4.2).
2. **La manche** (§5) : la frise, la barre d'action et ses états, les
   résultats en haut, la météo à hauteur fixe. Le plus gros lot, et celui qui
   répond au plus de remarques.
3. **L'écran de retour** (§6), qui reprend la frise.
4. **Le plateau** (§7).
5. **Les données** (§8), règlement par règlement.
6. **L'assistant** (§3), qui a besoin des lots 1 et 5.
7. **L'accueil Saison** (§4.3) et le calendrier en grille (§4.4).
8. **Ce qui va avec la discipline** (§3.7) : le plateau jamais plus court
   sans le dire, la table des disciplines, le calendrier filtré, la voiture
   et les adversaires dans l'assistant, les écuries par discipline, la météo
   en trois choix.
9. **L'assistant, deuxième passe** (§3.8) : la frise et ses saisons réelles,
   le plateau expliqué (classes, catégories, niveau des adversaires), les
   manches modifiables, la météo en cartes, l'héritage lisible sur la manche.
   Les textes d'époque viennent ensuite, époque par époque.

---

## 10. Ce qui disparaît, et où c'est passé

| Aujourd'hui | Après |
| --- | --- |
| la boîte « Nouveau championnat » (un nom) | l'assistant (§3) |
| le Démarrer de chaque départ, « Rejouer » | la barre d'action (§5.3), « Recourir cette séance… » (§5.4) |
| les champs d'une séance courue | sa carte en lecture seule et son résultat (§5.2, §5.4) |
| « + Séance » sur une manche entamée | « Format de la manche… » (§5.6) |
| les blocs Sprint race / Race (« Run », « Forfeit and simulate ») sous les conditions | la barre d'action, état interrompu (§5.3) |
| « Voir le plan » | le plan dans les bannières de la frise (§5.5) |
| « 1 groupe(s) » partout | seulement là où le règlement fait des groupes (§5.2) |
| l'onglet Saison des réglages | l'onglet Réglages, en dernier (§4.1) |
| « Engagés » et ses neuf colonnes | « Plateau », groupé par écurie (§7) |

## 11. Points à signaler si l'implémentation les contredit

- **« Revenir au jeu »** suppose de pouvoir ramener la fenêtre d'AC au premier
  plan depuis Pit Box. Si Windows le refuse (règles de premier plan), le
  bouton disparaît et la phrase suffit ; à essayer avant de le construire.
- **Le temps de jeu écoulé** de la barre « en piste » vient du journal ; si
  le journal ne le donne pas avant la fin, la barre dit seulement depuis
  quand le jeu tourne.
- **Revenir au brouillon** (§2) suppose qu'aucun résultat n'existe ; une
  séance simulée compte comme un résultat.
- La part « Sprint express » (§3.4) à 15 % est un choix de maquette ; à ajuster
  après un essai en jeu.
- **Les noms réels dans les textes d'époque** (§3.8) : une marque, une voiture
  ou un championnat réel n'entre jamais dans le nom d'un règlement livré.
  **Décidé (Théo, 2026-12-13)** : les textes d'époque peuvent en contenir,
  comme `suggested_cars` nomme des voitures ; les noms de règlements restent
  sans nom réel.
