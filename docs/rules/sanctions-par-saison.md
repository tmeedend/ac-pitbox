# Sanctions par saison

Ce que l'app Pit Box en jeu juge, saison par saison, et comment, sous le
réglage « Penalties: period » (le défaut). Les règles et leur pourquoi sont
dans DISC§6.6 ; sous « Penalties: modern », chaque saison sanctionne comme
aujourd'hui. **Un astérisque marque une valeur non sourcée** : celle
d'aujourd'hui ou d'une saison voisine, gardée en attendant le règlement de la
saison. Toutes les disciplines, ces trois-ci comme les autres, ont le drapeau
noir pour une pénalité non purgée dans le délai de la saison, le tour de
l'appel compris (« immédiat » : aucune pénalité ne se purgeait en course ;
« voiture plus comptée » : elle n'est pas disqualifiée, mais n'est
classée que si elle purge ensuite, moins les tours bouclés entre-temps),
et les drapeaux jaunes faute de voiture de sécurité. Une pénalité tombée trop
tard pour être purgée coûte le temps que donne le règlement de la saison ;
sans règlement lu, celui de la F1 récente, avec un astérisque. Le seuil du faux départ selon l'avance
est celui de Pit Box, réglable dans les données, jamais sourcé. En
qualification, le jeu juge seul les sorties de piste, à toute époque. Une
place gagnée hors de la piste est à rendre dans le tour partout où les
limites de piste sont jugées, en plus du compte des sorties. Les sanctions
de l'arrêt obligatoire qu'un règlement ne fixe pas sont celles de la coupe
monotype (DISC§6.1), marquées : non sourcées pour la saison. La vitesse sous
voiture de sécurité est sourcée pour le Grand Prix récent, où elle est de 30 à
40 % sous le rythme normal, et circuit par circuit pour le stock-car ; ailleurs
elle est empruntée au Grand Prix, donc marquée.

Le tableau est **généré depuis les données livrées** et vérifié par un test
(`crates/championship/src/sanctions_table.rs`) : il ne s'écrit pas à la
main. Des saisons consécutives identiques sont regroupées.

<!-- generated: begin -->
### Grand Prix

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1950–1990 | une minute ajoutée | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | drapeaux jaunes | immédiat* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1991–1992 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | drapeaux jaunes | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1993 | stop-go de 10 s | aucune limite | aucune limite | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : stop-go de 10 s | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1994 | stop-go de 10 s | stop-go de 10 s (limite dès la manche 4) | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : stop-go de 10 s | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1995–1997 | stop-go de 10 s | stop-go de 10 s | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : stop-go de 10 s | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1998–2001 | stop-go de 10 s | stop-go de 10 s | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : stop-go de 10 s | après 3 tours | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2002–2006 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2007 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende, sans montant | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité, voie des stands fermée jusqu'au regroupement ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2008 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende de 250 $ US par km/h | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité, voie des stands fermée jusqu'au regroupement ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, sans purger sous elle | 25 s | aucun |
| 2009 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende de 200 € par km/h | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, sans purger sous elle | 25 s | aucun |
| 2010–2013 | drive-through, stop-go de 10 s dès 5 m* d'avance | drive-through | amende de 200 € par km/h | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, sans purger sous elle | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2014 | drive-through, stop-go de 10 s dès 5 m* d'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, sans purger sous elle | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2015 | drive-through, stop-go de 10 s dès 5 m* d'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | place gagnée à rendre, sinon la sanction du faux départ | voiture de sécurité ; tour 35 % plus long ; virtuelle pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, sans purger sous elle | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2016–2019 | drive-through, stop-go de 10 s dès 5 m* d'avance | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; tour 35 % plus long ; virtuelle pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2020–2023 | 5 ou 10 s selon l'avance, drive-through dès 5 m* | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; tour 35 % plus long ; virtuelle pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle | 20 s ; 30 s pour un stop-go de 10 s | aucun |
| 2024–2027 | 5 ou 10 s selon l'avance, drive-through dès 5 m* | selon l'excès | amende de 100 € par km/h, 1000 € au plus | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s | voiture de sécurité ; tour 35 % plus long ; virtuelle pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle | 20 s ; 30 s pour un stop-go de 10 s | aucun |

### Super Touring

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1994–1997 | stop-go de 10 s | stop-go de 10 s* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | drapeaux jaunes* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1998 | stop-go de 10 s | stop-go de 10 s | rien* | 3 avertissements, puis 30 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | hors fenêtre +5 s*, trop court +20 s* |
| 1999 | stop-go de 10 s* | stop-go de 10 s* | rien* | 3 avertissements, puis 30 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité* ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | hors fenêtre +5 s*, trop court +20 s* |

### Série allemande

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1984–1990 | une minute ajoutée | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | drapeaux jaunes* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1991 | une minute ajoutée | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1992–1993 | une minute ajoutée* | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie* ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1994 | stop-go de 10 s | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité ; un départ anticipé à la relance disqualifie ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1995–1996 | stop-go de 10 s | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* ; chicane coupée : stop-go de 10 s | voiture de sécurité ; un départ anticipé à la relance disqualifie ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |

### GT mondial

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1997 | stop-go de 10 s* | stop-go de 10 s* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1998 | stop-go de 10 s* | stop-go de 10 s* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2003 | drive-through, stop-go de 10 s dès 5 m* d'avance* | drive-through* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |

### American open-wheel

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| American open-wheel — season | 5 ou 10 s selon l'avance, drive-through dès 5 m** | drive-through* | rien* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s* | voiture de sécurité, voie des stands fermée jusqu'au regroupement ; tour 35 % plus long* ; dépassement : drive-through | après 2 tours hors voiture de sécurité, sans purger sous elle ; voiture plus comptée | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| American open-wheel — 500 miles | 5 ou 10 s selon l'avance, drive-through dès 5 m** | drive-through* | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement ; tour 35 % plus long* ; dépassement : drive-through | après 2 tours hors voiture de sécurité, sans purger sous elle ; voiture plus comptée | 20 s ; 30 s pour un stop-go de 10 s* | aucun |

### Stock car

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Stock car — short oval | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through* | rien* | rien de compté | drapeaux jaunes* | après 3 tours* ; voiture plus comptée* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1975–2003 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through* | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord ; à la vitesse publiée du circuit ; dépassement : pass-through | après 3 tours ; voiture plus comptée* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2004–2013 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through* | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord ; à la vitesse publiée du circuit ; dépassement : pass-through | après 3 tours* ; voiture plus comptée* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2014–2016 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord ; à la vitesse publiée du circuit ; dépassement : pass-through | après 3 tours* ; voiture plus comptée | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2017–2025 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord ; à la vitesse publiée du circuit ; dépassement : pass-through ; voie fermée 2 tours avant la fin d'une étape, ouverte à la pause | après 3 tours* ; voiture plus comptée | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2026 | 5 ou 10 s selon l'avance, pass-through dès 5 m** | pass-through | rien* | rien de compté | voiture de sécurité, voie des stands fermée jusqu'au regroupement, puis ouverte au tour du leader d'abord ; à la vitesse publiée du circuit ; dépassement : pass-through ; voie fermée 2 tours avant la fin d'une étape, ouverte à la pause ; une neutralisation à 10 tours ou moins de la fin d'une étape la termine | après 3 tours* ; voiture plus comptée* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |

### GT européen

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2016 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | hors fenêtre +5 s*, trop court +20 s* |
| 2016 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |

### Prototypes d'endurance

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1982–1990 | une minute ajoutée* | aucune limite* | aucune limite* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes | immédiat* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 1991–1992 | stop-go de 10 s* | aucune limite* | aucune limite* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2014–2016 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité ; tour 35 % plus long* ; à 80 km/h sans regroupement pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2024 | 5 ou 10 s selon l'avance, drive-through dès 5 m** | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 10 s | voiture de sécurité ; tour 35 % plus long* ; à 80 km/h sans regroupement pour un incident court, voie des stands fermée, la vraie au-delà de 30 s* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |

### Sport-prototypes historiques

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1962–1981 | une minute ajoutée* | aucune limite* | aucune limite* | place gagnée à rendre, sinon la sanction du faux départ* | drapeaux jaunes | immédiat* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |

### Formules de promotion

| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2005–2011 | drive-through, stop-go de 10 s dès 5 m* d'avance* | drive-through* | amende, sans montant* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours* | 20 s ; 30 s pour un stop-go de 10 s* | hors fenêtre +5 s*, trop court +20 s* |
| 2012–2014 | drive-through, stop-go de 10 s dès 5 m* d'avance* | drive-through* | amende de 200 € par km/h* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité ; tour 35 % plus long* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2015–2016 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | place gagnée à rendre, sinon la sanction du faux départ* | voiture de sécurité ; tour 35 % plus long* ; virtuelle pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2016–2020 | drive-through, stop-go de 10 s dès 5 m* d'avance* | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; tour 35 % plus long* ; virtuelle pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
| 2021 | 5 ou 10 s selon l'avance, drive-through dès 5 m** | selon l'excès* | amende de 100 € par km/h, 1000 € au plus* | 3 avertissements, puis 5 s* ; place gagnée à rendre, sinon 5 s | voiture de sécurité ; tour 35 % plus long* ; virtuelle pour un incident court, la vraie au-delà de 30 s* ; dépassement : drive-through* | après 3 tours hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle* | 20 s ; 30 s pour un stop-go de 10 s* | aucun |
<!-- generated: end -->
