# Pit Box — jouer de la musique depuis YouTube : recherche

*Essai mené le 2026-11-27 sur la branche `youtube-poc` (banc
`YoutubePocToast.svelte`, commandes `commands/youtube_poc.rs`), dans une
installation à part (`tauri.poc.conf.json`, identifiant `com.pitbox.app.poc`).
Le code de l'essai est jetable ; ce document en garde les résultats.*

## La seule voie : le lecteur intégré officiel

**Extraire l'audio est écarté** (yt-dlp ou équivalent) : les conditions de
YouTube interdisent de séparer l'audio de la vidéo et de télécharger le
contenu, il faudrait embarquer un exécutable que YouTube casse régulièrement,
et le dépôt est public.

**Le lecteur intégré (IFrame Player API)** est autorisé, à ses conditions :
**visible, au moins 200×200 px, jamais masqué ni recouvert**, pendant toute la
lecture. Il ne peut donc pas jouer en fond, caché : d'où le mini-lecteur dans
la pile des toasts.

## Ce que l'essai a établi

| Question | Réponse | Comment |
|---|---|---|
| YouTube joue-t-il dans Pit Box en dev (`http://localhost`) ? | **Oui** | vidéo, playlist et « Mix » lues |
| Et dans l'app construite (`http://tauri.localhost`) ? | **Oui** | playlist lue depuis l'exécutable `release` ; aucune erreur 153 (celle d'une origine refusée) |
| Titre suivant, pause, reprise | **Oui** | `nextVideo`, `pauseVideo`, `playVideo` |
| Volume, donc fondus | **Oui**, mais **en différé** | un fondu de 3 s pas à pas s'entend ; `getVolume()` juste après rendait 7 puis 3 au lieu de 100. Pit Box doit retenir le volume qu'il demande, jamais le relire |
| Vidéo qui refuse l'intégration | **Repérée** : erreur 150 (ou 101) | `nextVideo` passe à la suivante |
| Connexion à un compte Google | **Oui**, dans une fenêtre de l'app | elle partage le profil WebView2 de la fenêtre principale, donc ses cookies |
| Savoir qu'on est connecté | **Oui** | `cookies_for_url("https://www.youtube.com/")` : `SID`, `__Secure-3PSID` ou `LOGIN_INFO` (22 cookies une fois connecté, 0 sinon) |
| Publicités | **Aucune vue** une fois connecté avec un compte Premium | constaté à l'écran par l'utilisateur ; le lecteur ne signale pas une pub, rien dans le journal ne peut le prouver |

## Pièges payés

- **Une fenêtre créée depuis une commande Tauri synchrone reste blanche**
  sous Windows : elle se bloque avec le fil principal. La commande qui ouvre
  la connexion, et celle qui lit les cookies, sont `async`.
- **La connexion se termine sur YouTube** (`continue=` de l'adresse Google) :
  le premier chargement fini sur `youtube.com` (`on_page_load`) dit que c'est
  fait, et ferme la fenêtre. Déjà connecté, Google y va tout droit.
- **Une playlist « Mix » (`list=RD…`) ne commence pas par la vidéo de
  l'adresse** : elle est générée pour chacun, et `loadPlaylist` a démarré sur
  un autre titre. Lancer d'abord la vidéo demandée, puis la playlist.
- **Un direct, ou un clip de label, refuse souvent l'intégration** (le direct
  « lofi » de l'essai : erreur 150). Ce n'est pas un défaut de Pit Box.
- **Les données de l'essai, lancé depuis l'app Claude, atterrissent dans un
  dossier virtualisé** (`…\Packages\Claude_…\LocalCache\`), et la version
  construite lancée à part dans le vrai dossier : deux profils, deux
  connexions. `shadowdir.rs` le signale déjà au démarrage.

## Ce qui n'a pas été vérifié

- Une vidéo qui refuse l'intégration **au milieu d'une playlist** : le saut a
  été vu sur une vidéo seule.
- Le comportement **sans compte Premium** : fréquence des pubs, et si elles
  coupent un fondu.
- Le lecteur **en mode Big Picture** et à la manette.

## Ce qui en découle pour l'implémentation

- Un **chapitre** ne se lit pas : le lecteur ne les expose pas (ils viennent
  de la description). Ce qui se fait : un **début et une fin** en secondes
  (`startSeconds`/`endSeconds`), et la boucle relancée par Pit Box à la fin
  du passage.
- Les boutons de lecture du banc sont inutiles dans la vraie version : les
  contrôles du lecteur couvrent l'utilisateur, Pit Box pilote le reste.
- Le mini-lecteur : **dans la pile des toasts, visible en permanence pendant
  qu'il joue, sa croix coupe la musique** ; une vidéo bloquée est sautée
  (décisions de l'utilisateur, 2026-11-27).
