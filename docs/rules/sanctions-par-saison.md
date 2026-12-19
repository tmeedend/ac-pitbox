# Sanctions par saison

Ce que l'app Pit Box en jeu juge, saison par saison, et comment, sous le
réglage « Penalties: period » (le défaut). Les règles et leur pourquoi sont
dans DISC§6.6 ; sous « Penalties: modern », chaque saison sanctionne comme
aujourd'hui. Une case « non » sous *Sourcé* garde les sanctions d'aujourd'hui
en attendant le règlement de la saison.

Le tableau est **généré depuis les données livrées** et vérifié par un test
(`crates/championship/src/sanctions_table.rs`) : il ne s'écrit pas à la
main. Des saisons consécutives identiques sont regroupées.

<!-- generated: begin -->
### Grand Prix

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Drapeau noir | Neutralisation | Sourcé |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1950–1990 | une minute ajoutée | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | oui | drapeaux jaunes | oui |
| 1991–1992 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | oui | drapeaux jaunes | oui |
| 1993 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | oui | voiture de sécurité | oui |
| 1994 | stop-go de 10 s | stop-go de 10 s (limite dès la manche 4) | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | oui | voiture de sécurité | oui |
| 1995–2001 | stop-go de 10 s | stop-go de 10 s | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | oui | voiture de sécurité | oui |
| 2002–2013 | drive-through | drive-through | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | oui | voiture de sécurité | oui |
| 2014–2015 | drive-through | selon l'excès | amende de 100 € par km/h, 1000 € au plus | place gagnée à rendre, sinon la sanction du faux départ | oui | voiture de sécurité | oui |
| 2016–2019 | drive-through | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s | oui | voiture de sécurité | oui |
| 2020–2027 | 5 ou 10 s selon l'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s | oui | voiture de sécurité | oui |

### Super Touring

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Drapeau noir | Neutralisation | Sourcé |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1994–1997 | stop-go de 10 s | drive-through | rien | 3 avertissements, puis 5 s | non | aucune | non |
| 1998 | stop-go de 10 s | stop-go de 10 s | rien | 3 avertissements, puis 30 s | non | voiture de sécurité | oui |
| 1999 | stop-go de 10 s | stop-go de 10 s | rien | 3 avertissements, puis 30 s | non | voiture de sécurité | non |

### Série allemande

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Drapeau noir | Neutralisation | Sourcé |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1984–1990 | une minute ajoutée | drive-through | rien | 3 avertissements, puis 5 s | non | drapeaux jaunes | oui |
| 1991 | une minute ajoutée | drive-through | rien | 3 avertissements, puis 5 s | non | voiture de sécurité ; un départ anticipé à la relance disqualifie | oui |
| 1992–1993 | une minute ajoutée | drive-through | rien | 3 avertissements, puis 5 s | non | voiture de sécurité ; un départ anticipé à la relance disqualifie | non |
| 1994 | stop-go de 10 s | drive-through | rien | 3 avertissements, puis 5 s | non | voiture de sécurité ; un départ anticipé à la relance disqualifie | oui |
| 1995–1996 | stop-go de 10 s | drive-through | rien | 3 avertissements, puis 5 s ; chicane coupée : stop-go de 10 s | non | voiture de sécurité ; un départ anticipé à la relance disqualifie | oui |
<!-- generated: end -->
