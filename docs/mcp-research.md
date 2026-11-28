# Connecteur MCP — recherche préalable

Relevé du 2026-11-28, avant toute ligne de code, pour la spec `SPEC-mcp.md`
(`MCP§`). La question : **comment ChatGPT, Gemini et Claude atteignent-ils un
serveur MCP qui tourne sur le PC Windows d'un joueur ?** C'est elle qui décide
de l'architecture : serveur embarqué, exécutable à part, ou tunnel vers
Internet.

Sources lues : la documentation des trois éditeurs (liens en fin de document),
recoupée avec des guides tiers quand l'officiel se taisait. Aucune page ne
porte de date absolue ; l'aide d'OpenAI disait « mise à jour il y a deux
jours ». **Ces offres bougent tous les mois** : ce relevé est à refaire avant
d'implémenter, au moins pour la colonne ChatGPT.

## 1. Le tableau

| | Local (stdio, sur le PC) | Distant (HTTPS) | Authentification du distant | Restrictions |
| --- | --- | --- | --- | --- |
| **Claude Desktop** | **oui** : paquet `.mcpb` (zip + `manifest.json`), installé d'un double-clic ; Windows (`win32`) supporté | oui, ajouté par URL (Réglages › Connecteurs) | OAuth (CIMD, DCR ou client fourni), ou « sans connexion » + en-têtes fixes (bêta, certaines organisations) | URL : tous les plans, un seul connecteur personnalisé en Free |
| **ChatGPT, appli de bureau** | **oui** : Réglages › MCP servers › Add server, STDIO ou Streamable HTTP ; configuration partagée avec Codex (`~/.codex/config.toml`, table `[mcp_servers.<nom>]`) | — | jeton porteur, OAuth (CIMD, DCR), en-têtes | non précisé sur la page |
| **ChatGPT, web** | non | **oui, et seulement ça** : « public HTTPS MCP endpoint URL », ajouté depuis Plugins | OAuth, aucune, ou mixte | MCP complet : Business, Enterprise, Edu ; Pro : lecture seule ; pas sur mobile |
| **Gemini, appli** (gemini.google.com) | non | **oui, et seulement ça** : « Custom apps », URL d'un serveur conforme à la spec MCP | **OAuth**, DCR par défaut, identifiants saisis à la main sinon | **États-Unis, 18 ans et plus, compte personnel, historique activé, anglais** |
| **Gemini CLI** | **oui** (stdio) | oui (SSE, Streamable HTTP) | OAuth, clé dans un en-tête | outil en ligne de commande, pas l'appli grand public |

Trois constats décident de tout :

1. **Claude Desktop et l'appli de bureau ChatGPT savent lancer un serveur local
   en stdio.** Le serveur est un processus enfant de l'appli d'IA, sur le PC,
   sans port ouvert ni compte. C'est le chemin le plus sûr et le plus simple.
2. **Les versions web de ChatGPT et Gemini n'atteignent qu'une URL publique en
   HTTPS**, appelée depuis le nuage de l'éditeur. `localhost` ne marche pas :
   le PC devrait être exposé à Internet, par un tunnel.
3. **L'appli Gemini grand public exige OAuth et n'est ouverte qu'aux
   États-Unis.** Un utilisateur en France ne peut pas ajouter de connecteur
   personnalisé à Gemini du tout, quelle que soit l'architecture de Pit Box.

## 2. Ce qui en découle pour Pit Box

**Le lot 1 vise le stdio.** Un même petit exécutable sert Claude Desktop (par
un `.mcpb`), l'appli de bureau ChatGPT, Gemini CLI et tout autre client local.
Aucun port réseau, aucun secret, aucun compte : c'est l'appli d'IA qui lance le
processus, avec les droits de l'utilisateur.

**Un pont, pas un second Pit Box.** L'exécutable lancé par l'appli d'IA relaie
vers Pit Box ouvert, par un canal local réservé à l'utilisateur Windows courant
(tube nommé). La base reste à un seul écrivain, l'écran voit le brouillon
arriver tout de suite, et l'interrupteur de Pit Box suffit à tout couper.

**Le distant reste une question ouverte** (`MCP§10`). L'atteindre demande trois
choses que Pit Box n'a pas : une adresse publique (tunnel), un serveur
d'autorisation OAuth (Gemini l'exige, ChatGPT le recommande), et l'acceptation
qu'une requête venue d'Internet arrive sur le PC. Pour un utilisateur en
dehors des États-Unis, Gemini resterait fermé malgré tout ça.

## 3. Pistes écartées

- **Le serveur HTTP embarqué dans Pit Box, écoutant sur `localhost`.** Inutile
  pour les clients web (ils appellent depuis leur nuage), et pour les clients de
  bureau le stdio fait la même chose sans port ouvert. Un port local s'ouvre à
  tout processus de la machine et à toute page web qui tenterait une requête
  vers `127.0.0.1` : une surface d'attaque sans bénéfice.
- **Le stdio servi par `pitbox.exe` lui-même** (`pitbox.exe --mcp`). Le binaire
  de Tauri est une application fenêtrée avec une instance unique : le relancer
  en serveur stdio croise le plugin d'instance unique et charge toute la pile
  web pour relayer des lignes JSON. Un exécutable séparé, minuscule, est plus
  sûr. À confirmer à l'implémentation.
- **Lire `overlay.sqlite` directement depuis le serveur MCP**, sans passer par
  l'app. Deux écrivains sur la même base, un écran qui ne voit pas le brouillon
  arriver, et la validation qui dépend de la bibliothèque telle que l'app la
  calcule (couches, versions actives). Écarté.
- **Un tunnel fourni par Pit Box** (compte chez un fournisseur de tunnel,
  jeton embarqué). Un jeton dans le dépôt public serait brûlé ; un compte au nom
  du projet ferait passer le trafic de tous les utilisateurs par un tiers. Si le
  distant se fait un jour, le tunnel est celui de l'utilisateur.
- **Le « Secure MCP Tunnel » d'OpenAI.** Il relie un serveur privé aux produits
  OpenAI sans l'exposer, mais sa page d'accès n'a pas été lue et les guides
  tiers le disent réservé aux entreprises. À vérifier si le distant revient.
- **Le « Developer Mode » de ChatGPT.** Remplacé par l'ajout depuis Plugins :
  l'aide dit qu'il n'est plus nécessaire de l'activer. Les guides qui en parlent
  sont antérieurs.
- **Distribuer le `.mcpb` par l'annuaire d'Anthropic.** L'annuaire n'accepte
  plus de paquets `.mcpb`. Pit Box pose le fichier lui-même (MCP§3).

## 4. À vérifier à l'implémentation

- La forme exacte du `manifest.json` d'un `.mcpb` pour un **exécutable natif**
  (le type de serveur `binary` de la spec MCPB) : la page lue ne le détaille
  pas, la spec du manifeste sur GitHub n'a pas été relue.
- La disponibilité du MCP local dans l'appli de bureau ChatGPT selon le plan :
  la page qui décrit l'ajout en stdio ne parle pas de plan, l'aide générale
  réserve le MCP complet aux offres Business et au-delà. Les deux ne disent pas
  la même chose.
- Ce que chaque client fait d'un outil qui écrit (confirmation demandée à
  l'utilisateur ou non). Claude et ChatGPT distinguent les outils de lecture
  et d'écriture par leurs annotations MCP (`readOnlyHint`, `destructiveHint`) :
  à poser correctement, sans s'y fier pour la sécurité (MCP§7).

## Sources

- OpenAI — [Connecting custom MCP servers in ChatGPT](https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt)
- OpenAI — [Model Context Protocol (appli de bureau, Codex)](https://learn.chatgpt.com/docs/extend/mcp.md)
- OpenAI — [Desktop-only plugins](https://developers.openai.com/plugins/deploy/desktop-only)
- OpenAI — [Add custom MCP server](https://developers.openai.com/api/docs/guides/custom-mcp-server)
- Google — [Connect & manage custom apps for Gemini Apps](https://support.google.com/gemini/answer/17209137?hl=en)
- Google — [Gemini CLI : serveurs MCP](https://github.com/google-gemini/gemini-cli/blob/HEAD/docs/tools/mcp-server.md)
- Anthropic — [Build a desktop extension with MCPB](https://claude.com/docs/connectors/building/mcpb)
- Anthropic — [Add a connector that isn't in the directory](https://claude.com/docs/connectors/custom/add-unlisted)
