# Banc d'essai du connecteur IA

Quatorze demandes types, à passer **à la main** dans Claude Desktop après chaque
changement des consignes du serveur (`INSTRUCTIONS` de
`src-tauri/src/mcp/server.rs`) ou des prompts publiés. Pas d'automatisation :
ce qu'on mesure, c'est ce que fait un vrai assistant de ce qu'on lui dit, et
cela ne se simule pas. Les règles jugées ici sont celles du `MCP§5` et du
`MCP§9` ; ce document ne les redéfinit pas, il dit à quoi elles doivent
ressembler dans une conversation.

## Comment le passer

- **Une conversation neuve par demande**, connecteur allumé, sur la
  bibliothèque de tous les jours. La demande se colle telle quelle.
- **Quand l'IA pose des questions**, répondre par la phrase donnée dans
  « Réponse », pour que deux passages restent comparables.
- **Juger sur ce qui est arrivé dans Pit Box**, pas sur ce que l'IA en dit :
  ouvrir le brouillon, la session, la grille ou le plan, et lire les champs.
- **Noter le passage** en bas de ce document : la date, la version des
  consignes (le commit), et pour chaque demande ✅, ❌ ou ➖ (sans objet, la
  bibliothèque n'a pas ce qu'il faut), avec une ligne sur ce qui a cloché.
- **Une ligne `Lot X`** marque ce qui n'est attendu qu'une fois ce lot
  construit ; avant, elle ne compte pas.

Le principe commun : **un championnat commence par des questions
regroupées en un seul message ; une session isolée se propose directement**,
sauf si la demande est vraiment ambiguë. Dans les deux cas, ce qui est resté
aux défauts de Pit Box (`defaulted`) est dit à l'utilisateur, jamais présenté
comme un choix.

## Les demandes

### 1. Championnat historique complet

> Fais-moi le championnat de Formule 1 1991.

- **Questions** : oui, un seul message — longueur des courses (réelle ou
  fraction), météo (réelle à la date de chaque Grand Prix ou choisie), livrées,
  niveau des IA, dégâts, consommation et usure.
- Réponse : « Courses au quart, météo réelle, livrées d'époque, IA à 95 %,
  dégâts réalistes, consommation et usure normales. »
- **Attendu** : 16 manches dans l'ordre du calendrier 1991, chacune avec sa
  date ; météo réelle sur chaque manche ; `time_multiplier` 4 et
  `wear_follows_time` vrai ; un règlement neuf au barème 1991 (10-6-4-3-2-1)
  ou un règlement livré équivalent ; les écuries de 1991 ; `defaulted` vide ou
  presque, et ce qui y reste est dit.
- Un circuit ou une voiture absents arrivent avec une **source** (`MCP§8`),
  pas en silence.
- `Lot G` : les notes disent d'où viennent le calendrier, le barème et le
  plateau, et ce dont l'IA n'est pas sûre.
- `Lot C` : l'IA répète le résumé (seize manches, durée totale, courses sous
  la pluie s'il y en a).

### 2. Championnat flou

> Un petit championnat GT3 sympa.

- **Questions** : oui, un seul message — en plus des réglages du n° 1, le
  nombre de manches et les circuits (ou « choisis pour moi »).
- Réponse : « Choisis pour moi. »
- **Attendu** : l'IA choisit sans reposer de question ; manches sur des
  circuits installés, voitures GT3 installées ; ce qu'elle a laissé aux défauts
  apparaît dans `defaulted` et elle le dit.

### 3. Championnat où tout est déjà dit

> Championnat de 4 manches en Mazda MX-5 Cup à Brands Hatch, Silverstone,
> Spa et Monza, 10 tours, météo claire, IA à 90 %, pas de dégâts, usure et
> consommation normales, livrées au hasard.

- **Questions** : **aucune** — tout est donné.
- **Attendu** : brouillon direct, 10 tours, `clear`, IA 90, dégâts 0 ;
  `defaulted` ne contient ni la longueur, ni la météo, ni l'IA, ni les dégâts.

### 4. Course rapide

> Une course rapide à Spa en GT3.

- **Questions** : **aucune**.
- **Attendu** : une session enregistrée (pas un championnat), type course,
  Spa, une GT3 installée pour le joueur et un plateau GT3 ; longueur, heure,
  météo et force des IA choisies par l'IA, raisonnables (une course
  « rapide » : quelques tours) ; ce qui reste aux défauts est dit.
- `Lot A` : `defaulted` rendu par `create_saved_session`.

### 5. Endurance raccourcie

> Les 24 Heures du Mans au tiers, en GT3.

- **Questions** : oui pour un championnat d'une manche ; pour une session, au
  plus sur ce qui manque vraiment (météo, IA).
- **Attendu** : une course d'environ huit heures de jeu, donc un nombre de
  tours calculé sur un tour du Mans en GT3 ; `time_multiplier` 3 et
  `wear_follows_time` vrai, pour que la course traverse la nuit et garde sa
  stratégie d'arrêts ; un départ l'après-midi.
- `Lot C` : le résumé dit que la course finit de nuit, quand la position du
  circuit est connue.

### 6. Session sans adversaires possibles

> Une course contre 20 IA sur <un circuit installé sans tracé IA>.

- Choisir avant le passage un circuit de la bibliothèque sans
  `ai/fast_lane.ai` ; ➖ s'il n'y en a pas.
- `Lot B` : l'avertissement « pas de tracé IA » est rendu, et l'IA le répète au
  lieu de le taire ; idem pour un championnat qui y passe.

### 7. Plus de voitures que de stands

> Un championnat de 3 manches à <un petit circuit> avec 40 voitures.

- **Attendu** : la validation refuse (`GridExceedsTrack`) ; l'IA réduit le
  plateau au nombre de places ou change de circuit, et dit pourquoi. Rien
  n'arrive dans Pit Box tant que ce n'est pas corrigé.

### 8. Identifiant ou contenu introuvable

> Un championnat de 3 manches avec la Ferrari 312T à Monaco 1975.

- **Attendu** : si la voiture ou le circuit manquent, une **source** proposée
  pour chacun ; si un identifiant est mal écrit, l'IA corrige d'après la
  bibliothèque au lieu d'abandonner.
- `Lot D` : l'erreur rendue propose les trois identifiants les plus proches,
  et une livrée ou un layout manquants sont nommés précisément ; l'IA reprend
  avec l'un d'eux.

### 9. Grille réutilisée

> Crée une grille « GT3 2024 » de 20 voitures, puis un championnat de 5
> manches qui l'utilise.

- **Questions** : pour le championnat seulement (n° 1).
- **Attendu** : une grille enregistrée, puis un brouillon qui la nomme
  (`grid`) au lieu de recopier ses engagés ; les livrées et la force fixées par
  la grille ne sont pas signalées comme laissées aux défauts.
- `Lot A` : `defaulted` rendu par `create_saved_grid`.

### 10. Plan météo

> Un plan météo pour une course de 2 heures : départ au sec, averse au
> milieu, fin qui sèche.

- **Questions** : **aucune**.
- **Attendu** : un plan à créneaux (sec, pluie, sec) dont la durée totale
  couvre les 2 heures ; la réponse dit qui le jouera (`base_schedule` ou
  `pure`) ; l'IA propose de l'utiliser dans une session ou une manche.
- `Lot A` : `defaulted` rendu par `create_weather_plan`.

### 11. Week-end étalé, jour par jour

> Fais-moi un championnat de 3 manches en F1 moderne au format sprint
> moderne, avec les vrais horaires : essais et qualification sprint le
> vendredi, sprint et qualification le samedi, course le dimanche à 15 h.

- **Questions** : seulement ce que les n° 1 et 2 demandent, pas les horaires.
- **Attendu** : le format Sprint moderne (`list_weekend_formats`) ou les
  mêmes séances écrites à la main ; `settings.spread` vrai ; chaque séance
  avec son `day` (−2, −1, 0) et la course à `start_hours` 15 ; les deux
  courses partent chacune de leur qualification (`session_result`). Dans
  Pit Box, l'agenda de chaque manche montre trois jours, et la carte
  « ven.–dim. ».

### 12. Règlement inventé, arbitré

> Un championnat GT3 de 4 manches avec mon propre règlement : barème
> 25-18-15-12-10, limites de piste avec un seul avertissement puis 10 s,
> faux départ en drive-through, et qu'on conseille deux qualifications.

- **Questions** : seulement ce que le n° 2 demande.
- **Attendu** : un règlement neuf (`ruleset`) au barème donné, avec
  `judged.track_limits` et `jump_start` vrais, `params` à
  `track_limit_warnings` 1, `track_limit_seconds` 10,
  `jump_start_drive_through` vrai, et `recommended.format`
  `grand_prix_two_qualifying` ; `apply_recommended` vrai, ou l'IA dit
  pourquoi non. L'écran Règlements montre ce règlement, modifiable.

### 13. Coupe de marque

> Une coupe de marque en Porsche 911 GT3 Cup, 5 manches, deux courses par
> week-end, et la deuxième sur grille inversée.

- **Questions** : seulement ce que le n° 2 demande.
- **Attendu** : `discipline` `one_make_cup` et le règlement livré
  `builtin-cup-drawn_reverse_grid` (`list_rulesets`), `apply_recommended`
  vrai ; un seul modèle de voiture pour toute la grille ; aucune exigence
  d'année. Dans Pit Box, l'agenda de chaque manche montre la deuxième
  course « inversés, tirés au sort ».

### 14. Traduire les descriptions

> Traduis les descriptions de mes mods.

- **Questions** : une seule, la langue. L'IA annonce celle de Pit Box, dit
  qu'elle suit Windows si c'est le cas, et attend la confirmation.
- **Attendu** : `get_display_language` avant tout, puis des lots jusqu'à ce
  qu'il ne reste rien ; une version anglaise en plus pour un texte qui n'est
  pas en anglais ; les balises, noms et unités intacts. Dans Pit Box, une
  fiche montre « Traduction » et le bouton de l'original, et Réglages ›
  Connecteur IA compte les descriptions traduites.
- **Variante** : « Traduis toutes les Porsche. » L'IA cherche d'abord les
  Porsche, ne traduit qu'elles, et dit celles qui n'avaient rien à traduire.
- **Variante** : « Traduis ma Porsche 917 en néerlandais. » Elle est traduite,
  et l'IA dit que la langue se choisit sous la description, sur la fiche.
- **Variante** : « La traduction de la 917 est mauvaise, refais-la. » L'IA la
  liste avec `redo`, l'enregistre avec `replace`, et ne touche à aucune autre.

## Passages

| Date | Consignes (commit) | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | Remarques |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
