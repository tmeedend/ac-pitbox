# Sanctions par saison

Ce que l'app Pit Box en jeu juge, saison par saison, et comment, sous le
réglage « Penalties: period » (le défaut). Les règles et leur pourquoi sont
dans DISC§6.6 ; sous « Penalties: modern », chaque saison sanctionne comme
aujourd'hui. **Un astérisque marque une valeur non sourcée** : celle
d'aujourd'hui ou d'une saison voisine, gardée en attendant le règlement de la
saison. Toutes les disciplines, ces trois-ci comme les autres, ont le drapeau
noir pour une pénalité non purgée trois tours après son appel, et les
drapeaux jaunes faute de voiture de sécurité. Une pénalité tombée trop tard
pour être purgée coûte partout le temps de la F1 récente, sourcé pour le
Grand Prix depuis 2014 seulement. Le seuil du faux départ selon l'avance
est celui de Pit Box, réglable dans les données, jamais sourcé. En
qualification, le jeu juge seul les sorties de piste, à toute époque. Une
place gagnée hors de la piste est à rendre dans le tour partout où les
limites de piste sont jugées, en plus du compte des sorties. Les sanctions
de l'arrêt obligatoire qu'un règlement ne fixe pas sont celles de la coupe
monotype (DISC§6.1), marquées : non sourcées pour la saison.

Le tableau est **généré depuis les données livrées** et vérifié par un test
(`crates/championship/src/sanctions_table.rs`) : il ne s'écrit pas à la
main. Des saisons consécutives identiques sont regroupées.

<!-- generated: begin -->
### Grand Prix

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1950–1990 | une minute ajoutée | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | drapeaux jaunes | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1991–1992 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | drapeaux jaunes | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1993 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; dépassement : stop-go de 10 s | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1994 | stop-go de 10 s | stop-go de 10 s (limite dès la manche 4) | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; dépassement : stop-go de 10 s | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1995–2001 | stop-go de 10 s | stop-go de 10 s | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; dépassement : stop-go de 10 s | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2002–2013 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; dépassement : drive-through | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2014–2015 | drive-through, stop-go de 10 s dès 5 m* d'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; dépassement : drive-through | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2016–2019 | drive-through, stop-go de 10 s dès 5 m* d'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; dépassement : drive-through | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2020–2023 | 5 ou 10 s selon l'avance, drive-through dès 5 m* | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; dépassement : drive-through | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2024–2027 | 5 ou 10 s selon l'avance, drive-through dès 5 m* | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s | voiture de sécurité ; dépassement : drive-through | 20 s ; 30 s pour un stop-go de 10 s | aucun |

### Super Touring

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1994–1997 | stop-go de 10 s | stop-go de 10 s* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | drapeaux jaunes* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1998 | stop-go de 10 s | stop-go de 10 s | rien* | 3 avertissements, puis 30 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; dépassement : drive-through* | 20 s ; 30 s pour un stop-go de 10 s* | hors fenêtre +5 s*, trop court +20 s* |
| 1999 | stop-go de 10 s* | stop-go de 10 s* | rien* | 3 avertissements, puis 30 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité* ; dépassement : drive-through* | 20 s ; 30 s pour un stop-go de 10 s* | hors fenêtre +5 s*, trop court +20 s* |

### Série allemande

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1984–1990 | une minute ajoutée | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | drapeaux jaunes* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1991 | une minute ajoutée | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie ; dépassement : drive-through* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1992–1993 | une minute ajoutée* | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie* ; dépassement : drive-through* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1994 | stop-go de 10 s | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie ; dépassement : drive-through* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1995–1996 | stop-go de 10 s | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* ; chicane coupée : stop-go de 10 s | voiture de sécurité ; un départ anticipé à la relance disqualifie ; dépassement : drive-through* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
<!-- generated: end -->
