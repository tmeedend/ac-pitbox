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
limites de piste sont jugées, en plus du compte des sorties.

Le tableau est **généré depuis les données livrées** et vérifié par un test
(`crates/championship/src/sanctions_table.rs`) : il ne s'écrit pas à la
main. Des saisons consécutives identiques sont regroupées.

<!-- generated: begin -->
### Grand Prix

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 1950–1990 | une minute ajoutée | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | drapeaux jaunes | 20 s ; 30 s pour un stop-go de 10 s* |
| 1991–1992 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | drapeaux jaunes | 20 s ; 30 s pour un stop-go de 10 s* |
| 1993 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 1994 | stop-go de 10 s | stop-go de 10 s (limite dès la manche 4) | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 1995–2001 | stop-go de 10 s | stop-go de 10 s | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 2002–2006 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 2007–2008 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité, voie des stands fermée jusqu'au regroupement | 20 s ; 30 s pour un stop-go de 10 s* |
| 2009–2013 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 2014–2015 | drive-through, stop-go de 10 s dès 5 m* d'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s |
| 2016–2019 | drive-through, stop-go de 10 s dès 5 m* d'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s |
| 2020–2023 | 5 ou 10 s selon l'avance, drive-through dès 5 m* | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s |
| 2024–2027 | 5 ou 10 s selon l'avance, drive-through dès 5 m* | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s |

### Super Touring

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 1994–1997 | stop-go de 10 s | stop-go de 10 s* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | drapeaux jaunes* | 20 s ; 30 s pour un stop-go de 10 s* |
| 1998 | stop-go de 10 s | stop-go de 10 s | rien* | 3 avertissements, puis 30 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 1999 | stop-go de 10 s* | stop-go de 10 s* | rien* | 3 avertissements, puis 30 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité* | 20 s ; 30 s pour un stop-go de 10 s* |

### Série allemande

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 1984–1990 | une minute ajoutée | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | drapeaux jaunes* | 20 s ; 30 s pour un stop-go de 10 s* |
| 1991 | une minute ajoutée | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie | 20 s ; 30 s pour un stop-go de 10 s* |
| 1992–1993 | une minute ajoutée* | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie* | 20 s ; 30 s pour un stop-go de 10 s* |
| 1994 | stop-go de 10 s | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie | 20 s ; 30 s pour un stop-go de 10 s* |
| 1995–1996 | stop-go de 10 s | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* ; chicane coupée : stop-go de 10 s | voiture de sécurité ; un départ anticipé à la relance disqualifie | 20 s ; 30 s pour un stop-go de 10 s* |

### GT mondial

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 1997 | stop-go de 10 s* | stop-go de 10 s* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes* | 20 s ; 30 s pour un stop-go de 10 s* |
| 1998 | stop-go de 10 s* | stop-go de 10 s* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 2003 | drive-through, stop-go de 10 s dès 5 m* d'avance* | drive-through* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |

### American open-wheel

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| American open-wheel — season | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité, voie des stands fermée jusqu'au regroupement | 20 s ; 30 s pour un stop-go de 10 s* |
| American open-wheel — 500 miles | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through* | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement | 20 s ; 30 s pour un stop-go de 10 s* |

### Stock car

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| Stock car — short oval | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through* | rien* | rien de compté | drapeaux jaunes* | 20 s ; 30 s pour un stop-go de 10 s* |
| 1975–2013 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through* | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord | 20 s ; 30 s pour un stop-go de 10 s* |
| 2014–2016 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord | 20 s ; 30 s pour un stop-go de 10 s* |
| 2017–2025 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord ; voie fermée 2 tours avant la fin d'une étape, ouverte à la pause | 20 s ; 30 s pour un stop-go de 10 s* |
| 2026 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord ; voie fermée 2 tours avant la fin d'une étape, ouverte à la pause ; une neutralisation à 10 tours ou moins de la fin d'une étape la termine | 20 s ; 30 s pour un stop-go de 10 s* |

### GT européen

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 2016 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |

### Prototypes d'endurance

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 1982–1990 | une minute ajoutée* | aucune limite* | aucune limite* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes | 20 s ; 30 s pour un stop-go de 10 s* |
| 1991–1992 | stop-go de 10 s* | aucune limite* | aucune limite* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes | 20 s ; 30 s pour un stop-go de 10 s* |
| 2014–2016 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 2024 | 5 ou 10 s selon l'avance, drive-through dès 5 m** | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |

### Sport-prototypes historiques

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 1962–1981 | une minute ajoutée* | aucune limite* | aucune limite* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes | 20 s ; 30 s pour un stop-go de 10 s* |

### Formules de promotion

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Pénalité tombée trop tard |
| --- | --- | --- | --- | --- | --- | --- |
| 2005–2016 | drive-through, stop-go de 10 s dès 5 m* d'avance* | drive-through* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 2016–2020 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
| 2021 | 5 ou 10 s selon l'avance, drive-through dès 5 m** | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité | 20 s ; 30 s pour un stop-go de 10 s* |
<!-- generated: end -->
