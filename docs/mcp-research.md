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

**Le distant est écarté** (`MCP§10`). L'atteindre demande trois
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

## 4. Pour implémenter (relevé du 2026-11-28, second passage)

Fait après la spec, sur les sources primaires (dépôts, docs.rs, sources du
bundler de Tauri). Rien n'a encore été exécuté : ce sont des lectures.

**Le protocole vient de changer.** La révision MCP **2026-07-28** est finale et
rend le protocole sans état : plus de poignée de main `initialize` /
`notifications/initialized`, la version voyage dans le `_meta` de chaque
requête, une méthode `server/discover` devient obligatoire, `ping`
disparaît, et `tools/list` porte des champs de cache. Un serveur qui veut
parler aux clients d'avant comme à ceux d'après répond aux deux. **C'est ce
qui écarte un JSON-RPC écrit à la main** : il faudrait suivre deux
générations du protocole, alors que le SDK officiel le fait déjà.

**Le SDK Rust `rmcp`** (3.12.0, publié le 2026-11-26, une version par semaine
environ : épingler la version exacte) implémente la 2026-07-28 et reste
compatible avec la 2025-11-25 et avant. Fonctions `server` et `macros` par
défaut, **`transport-io` à ajouter** pour le stdio. Dépendances : tokio
(déjà là par Tauri), schemars 1, jiff, indexmap, sha2 ; rien d'HTTP ni d'OAuth
sans les fonctions correspondantes. Les outils se déclarent par macros
(`#[tool_router]`, `#[tool(...)]`), annotations comprises. **Piège** : une
annotation non posée vaut `destructive_hint = true` et
`open_world_hint = true` ; les poser toutes, explicitement. `rmcp` sert
n'importe quel flux asynchrone, pas seulement le stdio : le protocole peut
donc tourner **dans Pit Box, sur le tube**, et le pont rester un relais
d'octets qui ne connaît aucune version du protocole.

**Le paquet `.mcpb` d'un exécutable natif** : `server.type: "binary"`,
`entry_point` et `mcp_config.command` vers
`${__dirname}/server/pitbox-mcp.exe`, `compatibility.platforms: ["win32"]`.
Seul le manifeste est obligatoire à côté de l'exe. **`manifest_version`** :
la spec dit « 0.3 » et donne un exemple en « 0.4 », elle se contredit ;
trancher avec `mcpb validate`. Une signature existe (`mcpb sign`), mais
rien ne dit que Claude Desktop la vérifie. Mettre à jour = installer un
`.mcpb` de version plus haute, même `name`.

**L'appli de bureau ChatGPT** accepte bien un serveur stdio (Réglages › MCP
servers › Add server › STDIO, puis redémarrage). Configuration partagée avec
Codex dans `~/.codex/config.toml`, table `[mcp_servers.<nom>]` (`command`,
`args`, `env`, `startup_timeout_sec` à 10 s par défaut, `tool_timeout_sec`
à 60 s). Le chemin Windows (`%USERPROFILE%.codex`) est déduit, pas écrit.
Aucune restriction de plan trouvée dans la doc officielle ; les
administrateurs d'une offre Business peuvent fermer les serveurs locaux.
**Le délai de démarrage de 10 s compte** : le pont qui doit ouvrir Pit Box
fermé (MCP§3) doit répondre avant, ou le client abandonne.

**Gemini CLI** : `~/.gemini/settings.json` (chemin Windows déduit), clé
`mcpServers`, `command`, `args`, `timeout`. Pas de souligné dans le nom du
serveur (`pitbox`, pas `pit_box`) ; un serveur stdio ne se connecte que dans
un dossier de confiance.

**Le tube nommé n'est pas privé par défaut.** Créé sans descripteur de
sécurité (ce que fait `ServerOptions::create` de tokio), un tube donne la
**lecture à Everyone et au compte anonyme**. Il faut donc un DACL explicite,
réservé au SID de l'utilisateur (SDDL `D:P(A;;GA;;;<SID>)`), passé par
`create_with_security_attributes_raw` à chaque instance ; garder
`reject_remote_clients` (actif par défaut) et `first_pipe_instance(true)`.
**Contre l'usurpation** (un autre programme qui crée le tube le premier) : le
SID dans le nom du tube, et côté pont `GetNamedPipeServerProcessId` puis le
chemin de l'image du processus, qui doit être le `pitbox.exe` voisin du pont ;
ouvrir le tube en `SECURITY_IDENTIFICATION`, pour qu'un faux serveur ne
puisse pas emprunter l'identité du pont. La doc de
`GetNamedPipeServerProcessId` est ambiguë sur le côté qui l'appelle : à
essayer.

**L'empaquetage** : un second binaire du paquet principal (`src/bin/`) est
copié par l'installateur NSIS à côté de `pitbox.exe` (lu dans les sources du
bundler, pas documenté) ; `bundle.externalBin` fait de même pour un binaire
d'une autre crate, nommé avec le triplet de la cible. **Piège ouvert**
(tauri#15134) : une réinstallation peut échouer à remplacer un exécutable en
cours d'exécution — et Claude Desktop garde le pont lancé. Un pont minuscule
et stable, sans protocole dedans, limite les dégâts : une ancienne version
continue de marcher avec un Pit Box plus récent.

**Restent à vérifier en vrai** : la version du protocole qu'envoie chaque
client aujourd'hui (journaliser la première requête), le `manifest_version`,
les chemins Windows de ChatGPT et Gemini CLI, et l'emplacement réel du pont
après une installation NSIS.

**Les prompts (relevé du 2026-12-05).** rmcp 3.12 les sert
(`list_prompts`, `get_prompt`). Claude Desktop les propose dans le menu
d'ajout de la zone de saisie, mais aucune doc d'Anthropic ne le décrit : on ne
le sait que par des guides tiers et des tickets. L'un d'eux, ouvert le
2026-07-28 et sans réponse, affirme que les prompts d'un serveur local
(stdio, notre pont) ne s'attachent pas (« Failed to attach prompt »), alors
que ceux d'un serveur distant marchent. Ce n'est confirmé par personne. Pit
Box les publie quand même : un client qui ne sait pas les afficher les ignore,
et les consignes du connecteur restent le filet. **À essayer en vrai.**

## Sources

- OpenAI — [Connecting custom MCP servers in ChatGPT](https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt)
- OpenAI — [Model Context Protocol (appli de bureau, Codex)](https://learn.chatgpt.com/docs/extend/mcp.md)
- OpenAI — [Desktop-only plugins](https://developers.openai.com/plugins/deploy/desktop-only)
- OpenAI — [Add custom MCP server](https://developers.openai.com/api/docs/guides/custom-mcp-server)
- Google — [Connect & manage custom apps for Gemini Apps](https://support.google.com/gemini/answer/17209137?hl=en)
- Google — [Gemini CLI : serveurs MCP](https://github.com/google-gemini/gemini-cli/blob/HEAD/docs/tools/mcp-server.md)
- Anthropic — [Build a desktop extension with MCPB](https://claude.com/docs/connectors/building/mcpb)
- Anthropic — [Add a connector that isn't in the directory](https://claude.com/docs/connectors/custom/add-unlisted)
- MCP — [Spécification 2026-07-28, changements](https://modelcontextprotocol.io/specification/2026-07-28/changelog.md) ; [SEP-2575, MCP sans état](https://modelcontextprotocol.io/seps/2575-stateless-mcp.md)
- MCPB — [MANIFEST.md](https://github.com/modelcontextprotocol/mcpb/blob/main/MANIFEST.md), [CLI.md](https://github.com/modelcontextprotocol/mcpb/blob/main/CLI.md)
- rmcp — [dépôt](https://github.com/modelcontextprotocol/rust-sdk), [crates.io](https://crates.io/crates/rmcp), [annotations](https://docs.rs/rmcp/latest/rmcp/model/struct.ToolAnnotations.html)
- OpenAI — [référence du fichier de configuration](https://learn.chatgpt.com/docs/config-file/config-reference), [configuration gérée](https://learn.chatgpt.com/docs/enterprise/managed-configuration)
- Google — [configuration de Gemini CLI](https://github.com/google-gemini/gemini-cli/blob/main/docs/reference/configuration.md)
- Microsoft — [sécurité des tubes nommés](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights), [GetNamedPipeServerProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getnamedpipeserverprocessid)
- tokio — [ServerOptions des tubes nommés](https://docs.rs/tokio/latest/tokio/net/windows/named_pipe/struct.ServerOptions.html)
- Tauri — [sidecar](https://v2.tauri.app/develop/sidecar/), [tauri#15134](https://github.com/tauri-apps/tauri/issues/15134)
- Claude Desktop et les prompts — [ticket « Failed to attach prompt »](https://claudeissues.com/issue/82045-bug-claude-desktop-prompts-from-local-stdio-mcp-servers-fail-to-attach-remote-mc), [guide Portkey](https://portkey.ai/docs/integrations/mcp-clients/claude)
