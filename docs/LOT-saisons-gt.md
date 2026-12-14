# Saisons GT historiques : le monde 2003 et l'Europe 2016

*Document de travail (2026-12-14). Instruction de lot pour Claude Code, avec
les faits sourcés à reporter dans les données livrées (sources en fin de
document). Les faits vont dans le fichier de données avec leurs sources ; en
cas d'écart, la source fait foi. Ce document disparaît quand le lot est fait.*

## 1. Pourquoi ces deux saisons

Deux championnats GT que la bibliothèque de référence peut courir presque en
entier, avec des mods de qualité :

- **Le championnat du monde GT 2003** (classes GT et N-GT) : les GT et GT-N de
  RSS, sans aucune aide au pilotage (ni antipatinage ni ABS dans leur fiche),
  plus les GT1 de Kunos. 8 manches sur 10 sur des circuits installés.
- **Le GT européen 2016** (sprint et endurance) : les GT3 de Kunos ont
  l'année de la saison, les GT-M de RSS complètent. 9 manches sur 10.

## Où en est le lot (2026-12-14)

- **Fait** : les marques des GT RSS (§5), le sourçage (§3 et §4), la saison
  2003 (`data/gt.json`, DISC§11.4) et son texte d'époque.
- **En attente d'une réponse** : la saison 2016. Une saison livrée ne peut pas
  mêler les deux formats de manche (§4.0).

## 2. Décisions proposées

1. **Le GT historique se découpe par ère**, comme prévu dans `gt.json`
   (`set_aside` : un règlement par ère pour 1997–2009). Première ère : 2000 à
   2004, deux classes GT et N-GT ; première saison réelle : 2003. Les autres
   ères (1997–1999 en GT1 et GT2, 2005–2009 en GT1 et GT2) viendront à la
   demande.
2. **Les classes de l'ère désignent le catalogue** (`SPEC-classes.md`, section 7) :
   « GT » désigne `gt1`, « N-GT » désigne `gt2`, les noms que ces deux classes
   prendront en 2005.
3. **2016 est une seule saison de dix manches au classement général**, le
   titre que la série mettait en avant, chaque manche avec son format (sprint
   ou endurance). Si une saison ne peut pas mêler deux formats de manche, deux
   saisons (sprint 2016, endurance 2016) et pas de général : Claude Code le
   dit avant d'écrire.
4. **Les noms livrés restent neutres** (DISC§2) : « GT mondial 2003 »,
   « GT européen 2016 ». Le texte d'époque peut nommer les vrais
   championnats, organisateurs, voitures et écuries (décision du 2026-12-13).
5. **Aucun mod recommandé par son nom** (CHAMP§14.1bis) : les voitures
   viennent des classes du catalogue.

## 3. Championnat du monde GT 2003

### 3.1 Le règlement

| Point | 2003 | Source |
| --- | --- | --- |
| Classes | GT et N-GT, titres séparés (pilotes et écuries de chaque classe), les deux voitures d'une écurie marquent (BMS : 130 = 69 + 61) | Wikipedia 2003 |
| Barème | 10, 8, 6, 5, 4, 3, 2, 1 aux huit premiers de chaque classe | Wikipedia 2003 |
| Spa 24 h | la moitié du barème après 6 h et après 12 h (5, 4, 3, 2,5, 2, 1,5, 1, 0,5), recoupé sur le classement (Gollin et Cappellari : 61 = 56 + 3 + 2) | Wikipedia 2003 |
| Pole | aucun point (les totaux des champions ne comptent que les courses) | Wikipedia 2003 |
| Course | 500 km, au plus 3 heures | motorsport.com, racingsportscars (Estoril) |
| Week-end | 2 essais libres de 90 min, 2 qualifications de 45 min, grille au meilleur tour des deux ; départ lancé | motorsport.com, italiaspeed, BMS |
| Équipage | 2 pilotes, parfois 3 ; 3 ou 4 à Spa | liste d'engagés (Wikipedia 2003) |
| Lest au succès | +40/+30/+20 kg en GT, +20/+15/+10 kg en N-GT aux trois premiers, aucun lest à Spa. **La règle de retrait n'a pas été trouvée : non arbitré** | italiaspeed (présentations des manches) |
| Arrêts imposés | aucun trouvé | |
| Conduite à Spa | « trois heures consécutives au plus », une seule mention de presse : **non arbitré** | italiaspeed (Spa, 6 h) |

**L'ère 2000–2004 ne tient pas dans un règlement**, qui ne couvre donc que
2003 : six premiers marquant 10-6-4-3-2-1 de 2000 à 2002 (points doublés à Spa
en 2001, demi-points à 6 h et 12 h en 2002), huit premiers en 2003 et 2004,
onze manches en 2004.

Non confirmé : le warm-up de 15 min (aucune source lue ; il n'est pas dans les
données).

### 3.2 Le calendrier 2003

| Manche | Date | Circuit | Course | Installé |
| --- | --- | --- | --- | --- |
| 1 | 2003-04-06 | Barcelone | 500 km | oui |
| 2 | 2003-04-27 | Magny-Cours | 500 km | oui |
| 3 | 2003-05-11 | Pergusa | 500 km | non |
| 4 | 2003-05-25 | Brno | 500 km | oui |
| 5 | 2003-06-29 | Donington Park | 500 km | oui |
| 6 | 2003-07-26 | Spa-Francorchamps | 24 h | oui |
| 7 | 2003-09-07 | Anderstorp | 500 km | non |
| 8 | 2003-09-21 | Oschersleben | 500 km | oui |
| 9 | 2003-10-05 | Estoril | 500 km | oui (version 1988) |
| 10 | 2003-10-19 | Monza | 500 km | oui |

### 3.3 Le plateau

À Barcelone, 37 voitures, comptées sur la liste d'engagés :

- **GT, 18** : 5 écuries à deux voitures (Force One, Graham Nash, JMB, Lister,
  BMS) et 8 voitures seules.
- **N-GT, 19** : 6 écuries à deux voitures (Freisinger, JMB, Cirtek, Eurotech,
  RWS, TMC) et 7 voitures seules.

### 3.4 Les voitures de la bibliothèque

| Classe | Mod | Réplique de | Remarque |
| --- | --- | --- | --- |
| GT | GT Ferruccio 55 V12 (RSS) | Ferrari 550 Maranello | la voiture championne 2003 |
| GT | GT Ferruccio 57 V12 (RSS) | Ferrari 575 GTC | |
| GT | GT Tornado V12 (RSS) | Lister Storm | |
| GT | GT Vortex V10 (RSS) | Dodge (Chrysler) Viper GTS-R | marque à corriger, §5 |
| GT | GT Shadow V8 (RSS) | Saleen S7R | marque à corriger, §5 |
| GT | GT Lanzo V12 (RSS) | Lamborghini Murciélago R-GT | plus tardive |
| GT | Maserati MC12 GT1 (Kunos) | | à partir de 2004 |
| N-GT | GT-N Furiano 36 V8 (RSS) | Ferrari 360 Modena | |
| N-GT | GT-N Protech 96 F6 (RSS) | Porsche 911 GT3-RS | la voiture championne N-GT 2003 |

Les GT et GT-N de RSS n'ont pas d'année : l'assistant les range après les
voitures datées (CHAMP§14.1bis). Leur donner une année n'est pas de ce lot.

### 3.5 Le texte d'époque

Écrit dans `eras.gt.gt_world` (fr et en). Le brouillon parlait d'un championnat
du monde : en 2003 c'est le « FIA GT Championship », sans titre mondial ; le
texte dit « championnat GT de la FIA », le nom livré reste « GT mondial 2003 ».

## 4. GT européen 2016

### 4.0 Décision 3 : deux formats dans une saison

Le moteur sait mêler les deux (chaque manche a ses sessions et son barème, le
général additionne tout), mais une saison livrée n'a qu'**un** format de
week-end, que l'assistant applique à toutes les manches en ne faisant varier
que la longueur des courses. Deux issues : deux saisons (sprint 2016,
endurance 2016) sans général, ou un format par manche à ajouter aux saisons
livrées (règlement, assistant, tests), avec une limite qui resterait : une
seule liste d'engagés pour les deux coupes.

### 4.1 Le règlement

**Sprint.**

| Point | 2016 |
| --- | --- |
| Week-end | 2 essais libres de 60 à 80 min ; Q1 de 15 min (pilote 1), Q2 de 15 min (pilote 2), Q3 de 10 min pour la moitié de tête (pilote au choix de l'écurie) ; course qualificative d'une heure (départ lancé), puis course principale d'une heure |
| Grille de la course principale | le résultat de la course qualificative (format abandonné en 2018) |
| Barème, course qualificative | 8, 6, 4, 3, 2, 1, et 1 point de pole |
| Barème, course principale | 25, 18, 15, 12, 10, 8, 6, 4, 2, 1 |
| Classes | Pro, Pro-Am, Silver, Am |
| Arrêt imposé | un, avec changement de pilote, dans une fenêtre ; **ses minutes n'ont pas été trouvées : fenêtre non arbitrée** |

**Endurance.**

| Course | Barème | Pole |
| --- | --- | --- |
| 3 heures | 25, 18, 15, 12, 10, 8, 6, 4, 2, 1 | 1 |
| 1000 km | 33, 24, 19, 15, 12, 9, 6, 4, 2, 1 | 1 |
| 24 heures | 12, 9, 7, 6, 5, 4, 3, 2, 1, 0 à 6 h et à 12 h ; 25 à 1 à l'arrivée | 1 |

Classes : Pro, Pro-Am, Am. Le temps d'arrêt minimal (de l'entrée à la sortie
des stands) est fixé avant chaque épreuve ; **les valeurs 2016 n'ont pas été
trouvées : non arbitré**. Aux 24 h, un arrêt technique de 5 min au moins avant
la 22e heure (Sportscar365, 8 avril 2016).

**Communs.** Classé à 75 % de la distance du vainqueur ; un pilote ne marque
qu'après 25 minutes de conduite. **Le classement général additionne les deux
coupes**, toutes manches comptées : les 134 points de Baumann et Buhk sont tous
leurs points de course, plus la pole de Monza.

### 4.2 Le calendrier

| Manche | Date | Circuit | Format | Installé |
| --- | --- | --- | --- | --- |
| 1 | 2016-04-10 | Misano | sprint | oui |
| 2 | 2016-04-24 | Monza | 3 h | oui |
| 3 | 2016-05-08 | Brands Hatch | sprint | oui |
| 4 | 2016-05-15 | Silverstone | 3 h | oui |
| 5 | 2016-06-25 | Paul Ricard | 1000 km | non |
| 6 | 2016-07-03 | Nürburgring | sprint | oui |
| 7 | 2016-07-30 | Spa-Francorchamps | 24 h | oui |
| 8 | 2016-08-28 | Hungaroring | sprint | oui |
| 9 | 2016-09-18 | Nürburgring | 3 h | oui |
| 10 | 2016-10-02 | Barcelone | sprint | oui |

### 4.3 Le plateau

Compté sur les listes d'engagés (Wikipedia) :

- **Sprint, Misano : 39 voitures** (27 Pro, 5 Silver, 4 Pro-Am, 3 Am) : une
  écurie de six voitures, trois de trois, onze de deux, quatre voitures seules.
- **Endurance, Monza : 57 voitures** (26 Pro, 22 Pro-Am, 9 Am).

### 4.4 Les voitures de la bibliothèque

Au plateau réel : Audi R8 LMS, Ferrari 488 GT3, Lamborghini Huracán GT3,
McLaren 650S GT3, Mercedes-AMG GT3, Nissan GT-R GT3, Porsche 911 GT3 R, BMW M6
GT3, Bentley Continental GT3, Aston Martin V12 Vantage GT3, Jaguar d'Emil Frey.

| Mod | Au plateau 2016 ? |
| --- | --- |
| Audi R8 LMS 2016, Ferrari 488 GT3, Huracán GT3, 650S GT3, Mercedes-AMG GT3, GT-R GT3, 911 GT3 R 2016 (Kunos) | oui |
| Ferrari 458 GT3 (pas installée) | oui, en fin de carrière |
| SLS AMG GT3, MP4-12C GT3, R8 LMS Ultra, Z4 GT3 (Kunos) | génération précédente |
| GT-M de RSS (2020–2026) | non : voitures de remplacement pour BMW, Aston Martin, Bentley |

### 4.5 Le texte d'époque (brouillon)

> En 2016, l'organisateur réunit ses deux championnats GT3 européens en une
> seule série de dix manches : cinq week-ends de sprint, deux courses d'une
> heure à deux pilotes, et cinq courses d'endurance, dont les 24 Heures de
> Spa. Le titre général récompense les équipages qui brillent dans les deux.
> Onze constructeurs y engagent une GT3, d'Audi à Jaguar.

À vérifier avant de livrer : le nombre de constructeurs.

À relire et compléter : ce qui rend l'époque différente à courir.

## 5. À vérifier dans la bibliothèque

- **Les marques corrigées de deux GT RSS sont fausses** : la règle livrée
  `pitbox.brand.gt-vortex` range le « GT Vortex V10 » sous Lamborghini, et
  `pitbox.brand.gt-shadow` le « GT Shadow V8 » sous Dodge. Le Vortex V10 est
  la Viper GTS-R (Dodge, engagée sous le nom Chrysler en FIA GT et en FFSA
  GT) et le Shadow V8 la Saleen S7R. Décidé (Théo, 2026-12-14) : Vortex →
  Dodge, Shadow → Saleen (marque à créer si elle n'existe pas), en gardant
  l'identifiant des deux règles. Sources : <https://www.overtake.gg/tags/rss-gt/>,
  <https://www.reddit.com/r/assettocorsa/comments/np425w/what_are_the_irl_equivalents_for_the_rss_gt_pack/>.

## 6. Le lot, pour Claude Code

0. Corriger les deux règles de marque du §5, avec un test chacune.
1. Sourcer ce qui est marqué « à sourcer » ou « à confirmer » ; ce qui reste
   introuvable est déclaré non arbitré (DISC§1, solution « Ignoré ») et dit
   sur la fiche.
2. Écrire l'ère 2000–2004 et la saison 2003 (classes `gt1` et `gt2`,
   calendrier, plateau par classe), puis la saison 2016 selon la décision 3.
3. Les textes d'époque en clés i18n (fr et en), relus contre les sources.
4. Tests : nombre de manches, barèmes, longueurs par manche, plateau par
   classe, circuits retrouvés dans une bibliothèque de test.
5. `docs/README.md` et `CHANTIERS.md` : ce document y entre tant que le lot
   n'est pas fini.

## 7. Sources

- Championnat du monde GT 2003 : <https://en.wikipedia.org/wiki/2003_FIA_GT_Championship>,
  <https://www.racingyears.com/results/2003/FIA_GT>,
  <https://au.motorsport.com/gtwce-sprint/news/barcelona-friday-report/1028707/>,
  <https://www.racingsportscars.com/race/Estoril-2003-10-05.html>,
  <https://www.racingsportscars.com/race/Pergusa-2003-05-11.html>,
  <https://en.wikipedia.org/wiki/FIA_GT_Championship>,
  <https://www.scuderiaitalia.it/2003/barcellona-report.htm>,
  <http://www.italiaspeed.com/news_2003_sportscars/news_127_spa_race_6_hours.html>,
  <http://www.italiaspeed.com/news_2003_sportscars/fia_gt_monza/monza_preview.html>
- Ère 2000–2004 : les pages Wikipedia « 2000 » à « 2004 FIA GT Championship ».
- GT européen 2016 : <https://en.wikipedia.org/wiki/2016_Blancpain_GT_Series>,
  <https://en.wikipedia.org/wiki/2016_Blancpain_GT_Series_Sprint_Cup>,
  <https://en.wikipedia.org/wiki/2016_Blancpain_GT_Series_Endurance_Cup>,
  <https://www.gt-world-challenge-europe.com/images/documents/2016%20SRO%20Series-Team%20Presentation-Final.pdf>,
  <https://en.wikipedia.org/wiki/2018_Blancpain_GT_Series_Sprint_Cup>,
  <https://sportscar365.com/blancpain/new-blancpain-gt-sporting-regulations-confirmed/>,
  <https://www.gt-world-challenge-europe.com/news/681/bentley-boys-andy-soucek-and-maxime-soulet-take-surprise-win-in-misano-qualifier>
