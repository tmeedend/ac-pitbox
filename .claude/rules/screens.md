---
paths:
  - "src/lib/components/**"
  - "src/lib/shell/**"
  - "src/routes/**"
---

# Carte des écrans

Chargé à la demande avec les composants, la coquille et les routes.

`AppShell.svelte` est la coquille : **rail de navigation** (`NavRail.svelte`,
ce qui n'appartient pas à la session) + **colonne de session**
(`shell/session/SessionColumn.svelte`, la session elle-même, dont chaque partie
mène à son écran) + aiguillage sur `nav.section` (`src/lib/shell/nav.svelte.ts`).
Les trois territoires et leur frontière étanche sont au §7.2 du SPEC. Ce qui
tourne en fond pour toute l'app (glisser-déposer, manette, suivi des lots,
mises à jour…) se démarre dans `src/lib/shell/shellServices.ts`, pas par un
`onMount` de plus dans la coquille.

Le rail n'a qu'**une entrée pour la session**, seule au-dessus du filet :
`Voitures et circuits` (cible interne `session`) couvre `cars`, `tracks`, `driver` et `race` (`SESSION_ZONE` de
`nav.svelte.ts`) et ramène à la dernière bibliothèque consultée. **La colonne de
session n'est affichée que sur ces quatre écrans** ; c'est sa carte (voiture,
circuit, ligne pilote) qui dit lequel est ouvert (§7.2).

| Section | Composant | Note |
| --- | --- | --- |
| `cars` / `tracks` | `library/Library.svelte` | **rendu deux fois**, prop `kind` — persistance suffixée par type ; atteint par l'entrée `Voitures et circuits` ou les cartes de la colonne |
| `driver` | `driver/DriverScreen.svelte` | galerie des mannequins + panneau d'essayage |
| `apps` | `inventory/Apps.svelte` | écran à part entière depuis la refonte (§3.2) |
| `others` | `inventory/Inventory.svelte` | **l'inventaire des compléments** — cinq sources en une liste (§7bis) |
| `race` | `launch/Launch.svelte` | |
| `championships` | `championship/Championships.svelte` | la liste, un championnat par-dessus (`nav.openFull`), une manche par-dessus lui (`nav.openPack`) ; caché dans les builds livrés |
| `online` | `online/Online.svelte` | hors zone session : la colonne est masquée, le panneau du serveur choisit la voiture et rejoint (§7.2) |
| `rules` / `brands` / `categories` / `classes` / `countries` | `workshop/Workshop.svelte` | entrée **Classement**, cinq onglets (`classes` : le catalogue des classes en lecture seule, `Classes.svelte`) — l'onglet EST la section, pas un état local |
| `import` / `profiles` / `maintenance` / `gamefolder` | `workshop/Workshop.svelte` | entrée **Fichiers**, même écran, mêmes règles (`tabGroupOf` de `nav.svelte.ts`) ; l'onglet Dossier du jeu est `gamestate/GameFolder.svelte` |
| `settings` / `about` | `settings/Settings` / `settings/About` | |

**Les trois écrans transversaux ont disparu** (Add-ons voiture, Add-ons
circuit, l'ancien fourre-tout) : ils classaient par mécanique d'installation,
et leur contenu est dans l'inventaire. `Transversal.svelte`, `OtherMods.svelte`
et `LayersSection.svelte` sont supprimés — la fiche d'un mod « autre »
(`OtherModDetail`) vit par-dessus l'inventaire.

Deux pièges du regroupement : l'onglet de Classement ou de Fichiers étant
`nav.section`, un `requestSection("import")` posé ailleurs (glisser-déposer
global, rapport d'import) atterrit au bon endroit — ne pas le remplacer par un
état local ; et `RulesEditor` reste le seul onglet à gérer son propre
défilement (`noPad`), d'où le mode `full` de `Workshop`.

**Les fiches s'empilent**, et l'empilement est plat : `DetailPage` rend
`LayerDetail` (une couche) ou `OtherModDetail` (un mod greffé) **à sa place**
quand l'une d'elles est ouverte, `Library` rend `PackDetail` par-dessus
`DetailPage`, et `Inventory` rend `OtherModDetail`/`SoundDetail` par-dessus sa
liste. Le retour ferme la fiche du dessus, jamais l'écran entier. La fiche
d'une voiture se pose aussi par-dessus **n'importe quel écran** sans le démonter
(`openCarPage`, `nav.overCar`, rendue par `AppShell`), pour la regarder sans
toucher à la session.

**Une seule fiche** : `DetailPage.svelte`, la page pleine, ouverte par
`Library` au double-clic sur une carte ou une ligne (`nav.openFull`). Le
panneau latéral compact qui la doublait a été retiré — il montrait moins, et
toute évolution de fiche était à faire deux fois. Les blocs extraits de la
fiche vivent dans `components/detail/` (la scène dans `DetailMainTab`,
`SheetIdentity`, `SelectionGrid` ; `FicheHeader` pour les autres types) ; `components/ui/Pencil.svelte` est partagé par les cinq types.

Hors aiguillage : `NavRail`, `TitleBar`, `SessionColumn`, `ImportOverlay` (les
modales d'arbitrage) et `ShellToasts` (la pile de notifications : une
notification nouvelle s'ajoute là, pas dans la coquille) — tous dans
`AppShell` —, `SetupWizard` (dans `routes/+page.svelte`, première
configuration), `BulkEditPanel` / `ContextMenu` (dans `Library`),
`OpponentPicker` / `NamedListDialog` (sessions et grilles enregistrées) /
`SteamPrompt` (dans `Launch`).
