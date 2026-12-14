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

### 3.1 Le règlement de l'ère 2000–2004

| Point | 2003 | Sûr ? |
| --- | --- | --- |
| Classes | GT et N-GT, titres séparés (pilotes et écuries de chaque classe) | oui |
| Barème | 10, 8, 6, 5, 4, 3, 2, 1 aux huit premiers de chaque classe | oui |
| Spa 24 h | points supplémentaires en tête à 6 h et 12 h (« demi-points ») | à préciser : barème exact |
| Pole | pas de point trouvé | à confirmer |
| Course | 500 km, au plus 3 heures (Estoril 2003 arrêté par la règle des 3 h) | oui |
| Week-end | 2 essais libres (180 min en tout), 2 qualifications de 45 min, grille sur le temps combiné, warm-up de 15 min | oui (2003) |
| Équipage | 2 pilotes par voiture (Spa : plus) | à confirmer |
| Lest, arrêts imposés | non trouvés | à sourcer |

Les années 2000–2002 et 2004 de l'ère sont à sourcer avant de déclarer l'ère
entière ; à défaut, le règlement ne couvre que 2003.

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

- À la première manche : 37 voitures, 18 en GT et 19 en N-GT.
- Sur la saison : environ 17 écuries en GT, la plupart à une ou deux voitures ;
  environ 33 voitures en N-GT, surtout des Porsche 911 GT3 et des Ferrari 360.
- La répartition par écurie (combien à deux voitures, combien seules) se
  compte sur la liste d'engagés de Barcelone : à faire en écrivant les
  données.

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

### 3.5 Le texte d'époque (brouillon)

> La FIA reprend en 1997 le championnat GT de la BPR et fixe ses courses à
> 500 km. En 2003, il se court en deux classes : les GT, voitures construites
> pour la course (Ferrari 550, Chrysler Viper, Lister Storm, Saleen S7), et
> les N-GT, plus proches de la série (Porsche 911 GT3, Ferrari 360). Dix
> manches, dont les 24 Heures de Spa ; Bobbi et Biagi, sur la Ferrari 550 de
> BMS Scuderia Italia, prennent le titre GT, Lieb et Ortelli, sur la Porsche
> de Freisinger, celui des N-GT.

À relire et compléter : ce qui rend l'époque différente à courir.

## 4. GT européen 2016

### 4.1 Le règlement

**Sprint.**

| Point | 2016 |
| --- | --- |
| Week-end | 2 essais libres de 60 à 80 min ; Q1 de 15 min (pilote 1), Q2 de 15 min (pilote 2), Q3 de 10 min pour la moitié de tête (pilote au choix de l'écurie) ; course qualificative d'une heure (départ lancé), puis course principale d'une heure |
| Grille de la course principale | le résultat de la course qualificative (format abandonné en 2018) |
| Barème, course qualificative | 8, 6, 4, 3, 2, 1, et 1 point de pole |
| Barème, course principale | 25, 18, 15, 12, 10, 8, 6, 4, 2, 1 |
| Classes | Pro, Pro-Am, Silver, Am |
| Arrêt imposé, fenêtre | à sourcer |

**Endurance.**

| Course | Barème | Pole |
| --- | --- | --- |
| 3 heures | 25, 18, 15, 12, 10, 8, 6, 4, 2, 1 | 1 |
| 1000 km | 33, 24, 19, 15, 12, 9, 6, 4, 2, 1 | 1 |
| 24 heures | 12, 9, 7, 6, 5, 4, 3, 2, 1, 0 à 6 h et à 12 h ; 25 à 1 à l'arrivée | 1 |

Classes : Pro, Pro-Am, Am. Un temps d'arrêt minimal existe en endurance (à
sourcer : sa valeur 2016).

**Communs.** Classé à 75 % de la distance du vainqueur ; un pilote ne marque
qu'après 25 minutes de conduite. Le classement général additionne-t-il les
points des deux coupes ? À confirmer ; en tête : Baumann et Buhk, 134 points.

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

Sprint : environ 19 écuries, la plupart à deux voitures, deux pilotes par
voiture. Endurance : environ 75 numéros sur la saison, trois pilotes par
voiture. Les nombres par manche (écuries à deux, voitures seules, catégories)
se comptent sur les listes d'engagés de Misano et de Monza : à faire en
écrivant les données.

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
  <https://en.wikipedia.com/wiki/FIA_GT>
- GT européen 2016 : <https://en.wikipedia.org/wiki/2016_Blancpain_GT_Series>,
  <https://en.wikipedia.org/wiki/2016_Blancpain_GT_Series_Sprint_Cup>,
  <https://en.wikipedia.org/wiki/2016_Blancpain_GT_Series_Endurance_Cup>,
  <https://www.gt-world-challenge-europe.com/images/documents/2016%20SRO%20Series-Team%20Presentation-Final.pdf>,
  <https://en.wikipedia.org/wiki/2018_Blancpain_GT_Series_Sprint_Cup>
