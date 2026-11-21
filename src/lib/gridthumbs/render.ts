// Le moteur de rendu des vignettes de la grille (docs/SPEC-grille.md GRILLE§5) :
// three.js hors écran, une voiture posée dans le studio, un PNG en sortie.
//
// La file (`gridThumbs.svelte.ts`) décide **quoi** rendre et quand ; ce module
// décide **comment** l'image est faite. Les deux changent pour des raisons
// différentes — un réglage de lumière ne touche pas l'ordre de la file.
//
// **Un banc, deux clients.** La file en monte un seul, à la taille de sortie,
// gardé pour la session : un `WebGLRenderer` par carte épuiserait la limite du
// navigateur (seize contextes en pratique) dès la première rangée. L'aperçu de
// l'écran de réglages (GRILLE§6.2) en monte un second, plus petit, avec ses six
// voitures gardées en mémoire — bouger un curseur doit redessiner, jamais
// reconvertir.
//
// Ils ne peuvent pas partager le même : le rendu de la file s'étend de
// `renderer.render` à `toBlob`, qui est asynchrone, et une image dessinée entre
// les deux repartirait dans le PNG de l'autre.
import type * as ThreeModule from "three";

import type { GridTemplate } from "./gridThumbs";
import { applyFloorMirror } from "$lib/preview3d/floorMirror";
import { applyGlassRules } from "$lib/preview3d/materials";
import { placeCamera } from "./framing";
import { groundTexture, placePool, type StudioFloor } from "./floor";
import { gradeColours, gradesColours, meteredExposure } from "./look";
import { reflectChrome, reflectGlass } from "$lib/preview3d/reflections";

/** Taille de sortie (GRILLE§5.6). 16:9 parce que c'est le rapport des `preview.png`
 * d'Assetto Corsa : la grille restant mixte pour toujours (GRILLE§7), les deux
 * sources doivent occuper le même cadre sans bande noire ni recadrage. */
const WIDTH = 1024;
const HEIGHT = 576;

/**
 * Facteur de suréchantillonnage : on rend deux fois plus grand, puis on réduit.
 *
 * **Le MSAA ne suffit pas ici**, et c'est le même constat que sur l'aperçu de
 * la fiche : il échantillonne la *couverture* des triangles mais n'ombre qu'une
 * fois par texel, donc il ne peut rien contre un reflet spéculaire plus fin
 * qu'un pixel — exactement ce qui crénèle une arête de toit ou une jante. Rendre
 * en 2048×1152 puis réduire ombre quatre fois plus de points et règle les deux.
 *
 * Le coût est payé une fois par vignette, en arrière-plan, sur une image qui
 * sera servie des milliers de fois : c'est le bon endroit pour dépenser.
 */
const SUPERSAMPLE = 2;

/** L'éclairage du showroom **à 100 % du réglage `ambient`** d'un preset —
 * celui-ci la multiplie, si bien que les presets d'avant le réglage rendent
 * exactement comme avant. C'est la seule lumière de la vignette, comme dans
 * l'aperçu 3D : les trois lampes qui s'y ajoutaient ont été retirées
 * (2026-11-12), comparées à l'écran sans différence visible aux valeurs des
 * presets. L'environnement n'est pas décoratif : sans lui, une carrosserie ne
 * reflète rien et la peinture rend plate — c'est lui qui a été calibré sur les
 * photos Kunos (SPEC-preview-3d-kn5 GRILLE§8.1). */
const ENVIRONMENT = 0.55;

export interface Rig extends StudioFloor {
  renderer: ThreeModule.WebGLRenderer;
  scene: ThreeModule.Scene;
  camera: ThreeModule.PerspectiveCamera;
  sun: ThreeModule.DirectionalLight;
  /** Le receveur d'ombre, toujours là : l'ombre de contact existe même sans
   * sol visible, et c'est elle qui empêche la voiture de flotter. */
  shadow: ThreeModule.Mesh<ThreeModule.PlaneGeometry, ThreeModule.ShadowMaterial>;
  /** Le miroir, monté à la première image qui en demande un. `null` tant
   * qu'aucun preset ne reflète — c'est une seconde passe de rendu complète,
   * inutile de la payer pour un catalogue. */
  mirror: MirrorHandle | null;
  /** Le fond cuit dans l'image, et les couleurs actuellement peintes dessus —
   * pour ne repeindre son canevas que quand elles changent, plutôt qu'une fois
   * par vignette. */
  backdrop: ThreeModule.Texture | null;
  painted: string;
  /** Taille du tampon, pour le calcul de flou du miroir. */
  width: number;
  load: (url: string) => Promise<ThreeModule.Group>;
}

interface MirrorHandle {
  mesh: ThreeModule.Mesh;
  material: ThreeModule.ShaderMaterial;
  targetWidth: number;
}

let engine: Promise<Rig> | null = null;

/** Le banc de la file, monté une fois pour la session. */
function ensureEngine(): Promise<Rig> {
  engine ??= createRig(WIDTH * SUPERSAMPLE, HEIGHT * SUPERSAMPLE);
  return engine;
}

/**
 * Réduit le rendu à la taille de sortie.
 *
 * `drawImage` avec le lissage de qualité : c'est le filtre du navigateur, et il
 * est bien meilleur qu'une réduction naïve — c'est tout l'intérêt d'avoir rendu
 * plus grand.
 */
function downsample(source: HTMLCanvasElement): HTMLCanvasElement {
  const out = document.createElement("canvas");
  out.width = WIDTH;
  out.height = HEIGHT;
  const ctx = out.getContext("2d");
  if (!ctx) return source;
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(source, 0, 0, WIDTH, HEIGHT);
  return out;
}

export async function createRig(width: number, height: number): Promise<Rig> {
  {
    const THREE = await import("three");
    const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
    const { showroomEnvironment } = await import("$lib/preview3d/showroomEnvironment");

    // `preserveDrawingBuffer` : sans lui, la lecture du canevas rend une image
    // vide dès que le navigateur a eu le temps de vider le tampon entre le
    // rendu et la lecture. C'est le piège classique du rendu hors écran.
    // `alpha` : le fond reste transparent, c'est la carte qui fournit le sien
    // (GRILLE§5.6) — un dégradé en CSS suit le thème et les états sans jamais
    // demander de régénérer une image.
    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
    renderer.setPixelRatio(1);
    renderer.setSize(width, height, false);
    // Neutre et **fixe pour les 312** : une auto-exposition ramènerait une
    // voiture noire et une voiture blanche au même gris moyen, c'est-à-dire
    // qu'elle effacerait exactement la différence qu'on cherche à montrer.
    renderer.toneMapping = THREE.NeutralToneMapping;
    renderer.toneMappingExposure = 1;
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;

    const scene = new THREE.Scene();
    const pmrem = new THREE.PMREMGenerator(renderer);
    scene.environment = pmrem.fromScene(showroomEnvironment(THREE), 0.04).texture;
    scene.environmentIntensity = ENVIRONMENT;

    // Le projecteur de l'ombre de contact, **à intensité nulle** : il n'éclaire
    // rien, tout ce que la voiture reçoit vient du showroom. Il n'existe
    // que pour donner une direction de projection à three.js — `ShadowMaterial`
    // lit le masque d'ombre, pas la contribution de la lampe, donc les deux
    // sujets restent séparés.
    const sun = new THREE.DirectionalLight(0xffffff, 0);
    sun.castShadow = true;
    // La douceur se règle par la **résolution** et c'est contre-intuitif :
    // `PCFSoftShadowMap` a un noyau fixe exprimé en texels, donc moins de
    // texels = un flou plus large (mesuré sur l'aperçu de la fiche).
    sun.shadow.mapSize.set(512, 512);
    sun.shadow.bias = -0.0015;
    scene.add(sun, sun.target);

    // Les deux plans du sol, montés une fois et repositionnés à chaque voiture.
    // Leur géométrie est un carré unitaire mis à l'échelle : recréer un
    // `PlaneGeometry` par vignette allouerait trois cents tampons pour rien.
    const { poolTexture } = await import("$lib/preview3d/studioFloor");
    const plane = new THREE.PlaneGeometry(1, 1);
    const glow = poolTexture(THREE);
    const pool = new THREE.Mesh(
      plane,
      new THREE.MeshBasicMaterial({
        map: glow,
        transparent: true,
        depthWrite: false,
        // Le dégradé est déjà la valeur voulue à l'écran : le faire passer par
        // le tone mapping l'assombrirait d'un tiers.
        toneMapped: false,
      }),
    );
    pool.rotation.x = -Math.PI / 2;
    pool.renderOrder = -2;
    pool.visible = false;
    scene.add(pool);

    const ground = new THREE.Mesh(
      plane,
      new THREE.MeshBasicMaterial({
        color: 0x000000,
        map: groundTexture(THREE),
        transparent: true,
        depthWrite: false,
        toneMapped: false,
      }),
    );
    ground.rotation.x = -Math.PI / 2;
    ground.renderOrder = -4;
    ground.visible = false;
    scene.add(ground);

    const shadow = new THREE.Mesh(plane, new THREE.ShadowMaterial({ opacity: 0.35 }));
    shadow.rotation.x = -Math.PI / 2;
    shadow.receiveShadow = true;
    shadow.renderOrder = -1;
    scene.add(shadow);

    const camera = new THREE.PerspectiveCamera(22, width / height, 0.05, 500);
    const loader = new GLTFLoader();
    return {
      THREE,
      renderer,
      scene,
      camera,
      sun,
      pool,
      glow,
      discs: new Map(),
      ground,
      shadow,
      mirror: null,
      backdrop: null,
      painted: "",
      width,
      load: async (url: string) => (await loader.loadAsync(url)).scene,
    };
  }
}

/** Portée du reflet : une constante, pas un curseur.
 *
 * C'est la valeur arrêtée sur l'aperçu de la fiche (75 %), et la rouvrir ici
 * ferait un curseur de plus pour un réglage qui décide de peu. Le **flou**, en
 * revanche, est passé dans le gabarit : c'est lui qui sépare un sol laqué d'un
 * sol mouillé, et c'est ce qu'on vient régler sur un preset de vitrine. */
const MIRROR_REACH = 75;

/**
 * Monte le miroir du sol, à la première image qui en demande un.
 *
 * Une **seconde passe de rendu complète** de la scène depuis une caméra
 * symétrique : c'est la seule façon d'obtenir un reflet, une carte
 * d'environnement ne reflétant que le studio figé et jamais la voiture (mesuré
 * au banc, `floorMirror.ts`). Elle double le temps GPU d'une vignette, ce qui
 * reste négligeable devant la seconde de conversion.
 */
export async function ensureMirror(rig: Rig): Promise<MirrorHandle> {
  if (rig.mirror) return rig.mirror;
  const { Reflector } = await import("three/addons/objects/Reflector.js");
  const { floorMirrorShader } = await import("$lib/preview3d/floorMirror");
  const THREE = rig.THREE;
  const mesh = new Reflector(new THREE.PlaneGeometry(1, 1), {
    textureWidth: rig.width,
    textureHeight: Math.round((rig.width * 9) / 16),
    shader: floorMirrorShader,
  });
  const target = mesh.getRenderTarget().texture;
  // Les mipmaps servent le flou : il lit le niveau que `applyFloorMirror`
  // choisit, pour que ses 25 prises restent jointives.
  target.minFilter = THREE.LinearMipmapLinearFilter;
  target.generateMipmaps = true;
  mesh.rotation.x = -Math.PI / 2;
  const material = mesh.material as ThreeModule.ShaderMaterial;
  material.transparent = true;
  material.depthWrite = false;
  // Sous la flaque (-2) et sous l'ombre (-1) : le reflet est le sol, tout le
  // reste se pose dessus.
  mesh.renderOrder = -3;

  // Le reflet ne doit montrer **que** la voiture : sans ça, la flaque et
  // l'ombre se retrouvent dans leur propre reflet et le sol se dédouble.
  const reflect = mesh.onBeforeRender;
  mesh.onBeforeRender = function (...args: Parameters<typeof reflect>) {
    const groundShown = rig.ground.visible;
    rig.pool.visible = false;
    rig.shadow.visible = false;
    rig.ground.visible = false;
    reflect.apply(this, args);
    rig.pool.visible = true;
    rig.shadow.visible = true;
    rig.ground.visible = groundShown;
  };
  rig.scene.add(mesh);
  rig.mirror = { mesh, material, targetWidth: mesh.getRenderTarget().width };
  return rig.mirror;
}

/**
 * Pose la voiture, la caméra, les lampes et le sol, puis dessine.
 *
 * Le modèle est ajouté et retiré **par l'appelant** : la file le jette après
 * une image, l'aperçu de réglages le garde pour la suivante. Tout le reste —
 * le sol notamment, qui dépend de la taille de la voiture et de l'opacité
 * réglée — appartient à l'image et repart avec elle.
 */
export function drawModel(rig: Rig, model: ThreeModule.Group, template: GridTemplate): void {
  const { THREE, renderer, scene, camera } = rig;
  const box = new THREE.Box3().setFromObject(model);
  const center = box.getCenter(new THREE.Vector3());
  const radius = box.getSize(new THREE.Vector3()).length() / 2;

  // **Le sol se compose en trois couches**, dans cet ordre de bas en haut : le
  // reflet (le sol est laqué), la flaque (il y a un sol), l'ombre portée (la
  // voiture le touche). Un preset de catalogue n'en garde que la troisième et
  // reste entièrement détouré ; un preset de vitrine les allume toutes, et cuit
  // alors une part de son fond dans l'image — c'est le prix d'un reflet, qui
  // n'a rien à moduler sur du transparent.
  const floorY = box.min.y;
  const span = radius * 6;

  rig.shadow.position.set(center.x, floorY + radius / 300, center.z);
  rig.shadow.scale.set(span, span, 1);
  rig.shadow.material.opacity = template.shadow / 100;

  // Per preset since the ambient setting: the game's previews owe their dark
  // paint sheen to a brighter environment than ours, and no lamp reproduces
  // it — a lamp lights a side, the environment is what a body reflects.
  rig.scene.environmentIntensity = (ENVIRONMENT * template.ambient) / 100;
  reflectGlass(model, rig.scene, template.glass);
  reflectChrome(model, rig.scene, template.chrome);

  rig.pool.visible = template.floor > 0;
  placePool(rig, center, radius, floorY, span, template);
  // Opacity up to 100 %, brightness beyond: the slider went to 200 % while
  // an opacity stops at 1, so everything above 100 % did nothing — and the
  // game's floor is brighter than our pool at full opacity. Not tone mapped,
  // so a colour above 1 lights the pool as such.
  rig.pool.material.opacity = Math.min(1, template.floor / 100);
  rig.pool.material.color.setScalar(Math.max(1, template.floor / 100));

  if (rig.mirror) {
    // Le miroir suit le preset : allumé, il se pose ; éteint, il disparaît sans
    // être démonté — le remonter coûterait une cible de rendu à chaque bascule.
    rig.mirror.mesh.visible = template.reflection > 0 && template.floor > 0;
    rig.mirror.mesh.position.set(center.x, floorY + radius / 500, center.z);
    rig.mirror.mesh.scale.set(span, span, 1);
    applyFloorMirror(
      rig.mirror.material.uniforms,
      { reflection: template.reflection, reflectionBlur: template.reflectionBlur, reflectionReach: MIRROR_REACH },
      rig.mirror.targetWidth,
    );
  }

  placeCamera(THREE, camera, box, center, radius, template);
  placeShadow(rig, center, radius);
  applyBackdrop(rig, template);

  renderer.toneMappingExposure = 1;
  renderer.render(scene, camera);
  if (template.autoExposure > 0) {
    // Metered on the image just drawn, then drawn again: the exposure depends
    // on what the car turned out to look like, so it cannot be known before.
    renderer.toneMappingExposure = meteredExposure(renderer.domElement);
    renderer.render(scene, camera);
  }
}

/**
 * Pose le fond cuit (preset Officiel), ou le retire.
 *
 * **`scene.background` et non un plan dans la scène**, et c'est un correctif :
 * un plan avait été essayé, accroché à la caméra, transparent, avec
 * `renderOrder: -10` pour passer en premier. Il passait en dernier et
 * recouvrait la voiture — toutes les vignettes sortaient noires. La raison ne
 * se devine pas : three.js dessine **toute** la liste des objets opaques avant
 * la liste des transparents, et `renderOrder` ne trie qu'à l'intérieur d'une
 * liste. Un fond transparent est donc structurellement condamné à passer après
 * une voiture opaque, quel que soit son ordre de rendu.
 *
 * `scene.background` échappe entièrement à ce classement : three le dessine
 * avant tout, comme un fond, ce qu'il est. Et il rend l'image **opaque**, ce
 * que ce preset veut — c'est la seule façon qu'une vignette soit indiscernable
 * d'une `preview.png` d'origine posée à côté d'elle.
 */
function applyBackdrop(rig: Rig, template: GridTemplate): void {
  if (template.background <= 0) {
    rig.scene.background = null;
    return;
  }
  const key = `${template.matHi}|${template.matLo}`;
  if (rig.painted !== key || !rig.backdrop) {
    rig.backdrop?.dispose();
    rig.backdrop = backdropTexture(rig.THREE, template.matHi, template.matLo);
    rig.painted = key;
  }
  rig.scene.background = rig.backdrop;
}

/**
 * Le dégradé du fond : **exactement celui du mat de la carte**, peint dans
 * l'image.
 *
 * Les mêmes deux couleurs des deux côtés, et ce n'est pas une commodité : une
 * vignette qui porte son fond et une carte qui en porte un autre se voient au
 * premier coup d'œil, et c'est précisément le défaut que ce preset existe pour
 * effacer. C'est aussi pourquoi le backend fait entrer le mat dans l'empreinte
 * dès que le fond est cuit.
 *
 * Une ellipse et non un cercle : le cadre est en 16:9, un dégradé circulaire y
 * laisserait deux coins plus clairs que les deux autres.
 */
function backdropTexture(THREE: typeof ThreeModule, hi: string, lo: string): ThreeModule.Texture {
  const width = 256;
  const height = 144;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  if (ctx) {
    ctx.fillStyle = lo;
    ctx.fillRect(0, 0, width, height);
    // Le centre du dégradé est un peu au-dessus du milieu, là où se pose une
    // voiture — même géométrie que le mat CSS de la carte (`ellipse at 50% 44%`).
    ctx.save();
    ctx.translate(width / 2, height * 0.44);
    ctx.scale(width / height, 1);
    const glow = ctx.createRadialGradient(0, 0, 0, 0, 0, height * 0.76);
    glow.addColorStop(0, hi);
    glow.addColorStop(1, lo);
    ctx.fillStyle = glow;
    ctx.fillRect(-width, -height, width * 2, height * 2);
    ctx.restore();
  }
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

/** Renders one car of the queue to a PNG at the output size: load, draw on the
 * session's rig, check, reduce, grade, encode — and the model goes, whatever
 * happens. */
export async function renderThumbnail(url: string, template: GridTemplate): Promise<Blob | null> {
  const rig = await ensureEngine();
  if (template.reflection > 0 && template.floor > 0) await ensureMirror(rig);
  const model = await rig.load(url);
  // The 3D preview's glass rules (PREVIEW§8.2). Every mesh used to cast a
  // shadow here, glass included, and blended glass kept writing depth: the
  // panes shadowed the cabin and windows came out a flat grey, on thumbnails
  // only (`j8_toyota_celica_tuned`, reported on screen).
  applyGlassRules(model);
  rig.scene.add(model);

  let png: Blob | null = null;
  try {
    drawModel(rig, model, template);
    checkPlausible(rig.renderer.domElement);
    const small = downsample(rig.renderer.domElement);
    png = await toPng(gradesColours(template) ? gradeColours(small, template) : small);
  } finally {
    rig.scene.remove(model);
    disposeModel(model);
  }
  return png;
}

/** Le projecteur de l'ombre de contact, posé relativement à la voiture : un
 * mod fait deux mètres, un autre en fait quinze si son auteur s'est trompé
 * d'unité. */
function placeShadow(rig: Rig, center: ThreeModule.Vector3, radius: number): void {
  const { sun } = rig;
  // L'ombre tombe presque à la verticale, avec juste assez de décalage pour se
  // lire comme une ombre.
  sun.position.set(center.x - radius * 0.3, center.y + radius * 4, center.z + radius * 0.5);
  sun.target.position.copy(center);
  sun.target.updateMatrixWorld();
  const shadow = sun.shadow.camera;
  shadow.left = -radius;
  shadow.right = radius;
  shadow.top = radius;
  shadow.bottom = -radius;
  shadow.near = radius * 0.5;
  shadow.far = radius * 8;
  shadow.updateProjectionMatrix();
}

/** Draws a model the caller has put in the scene, and returns the canvas with
 * the preset's grade applied — what the settings preview shows. */
export function drawGraded(rig: Rig, model: ThreeModule.Group, template: GridTemplate): HTMLCanvasElement {
  drawModel(rig, model, template);
  const shot = rig.renderer.domElement;
  return gradesColours(template) ? gradeColours(shot, template) : shot;
}

/** Gives back what a rig holds on the GPU. The floor's textures live as long
 * as the rig: one per visit to the settings screen would otherwise stay there. */
export function disposeRig(rig: Rig): void {
  for (const texture of rig.discs.values()) texture.dispose();
  rig.discs.clear();
  rig.glow.dispose();
  rig.ground.material.map?.dispose();
  rig.backdrop?.dispose();
  rig.renderer.dispose();
}

/**
 * Refuse une image qui ne peut pas être ce qu'on voulait rendre.
 *
 * Deux avaries observées en développement, l'une et l'autre invisibles une fois
 * le PNG écrit — c'est bien le problème : le fichier existe, son nom est
 * valide, donc il est resservi pour toujours.
 *
 *  - **Rien du tout.** Un contexte WebGL perdu (recompilation, veille, pilote
 *    qui redémarre) rend un canevas vide, qui donne un PNG entièrement
 *    transparent : à l'écran, une carte au mat nu.
 *  - **Tout blanc.** Une voiture dont les textures ne sont pas arrivées jusqu'à
 *    la page rend en matériau par défaut, que l'éclairage du studio sature.
 *
 * Le contrôle est fait sur une réduction à 64×36 — deux mille pixels suffisent
 * à distinguer « une voiture » de « rien » ou de « un aplat », et coûtent
 * quelques dixièmes de milliseconde sur un rendu qui en a pris mille.
 *
 * Lève plutôt que de renvoyer un booléen : l'appelant ne doit **ni ranger
 * l'image, ni mémoriser un échec** — c'est un accident, pas un verdict sur le
 * mod, et la voiture doit repasser normalement à la prochaine demande.
 */
function checkPlausible(canvas: HTMLCanvasElement): void {
  const probe = document.createElement("canvas");
  probe.width = 64;
  probe.height = 36;
  const ctx = probe.getContext("2d", { willReadFrequently: true });
  // Pas de contexte 2D : on ne peut pas juger, donc on ne juge pas. Refuser par
  // précaution reviendrait à ne jamais rien produire.
  if (!ctx) return;
  ctx.drawImage(canvas, 0, 0, probe.width, probe.height);
  const { data } = ctx.getImageData(0, 0, probe.width, probe.height);
  let opaque = 0;
  let white = 0;
  let min = 255;
  let max = 0;
  for (let i = 0; i < data.length; i += 4) {
    if (data[i + 3] < 24) continue;
    opaque += 1;
    if (data[i] > 244 && data[i + 1] > 244 && data[i + 2] > 244) white += 1;
    const luma = (data[i] * 299 + data[i + 1] * 587 + data[i + 2] * 114) / 1000;
    if (luma < min) min = luma;
    if (luma > max) max = luma;
  }
  const pixels = probe.width * probe.height;
  // Le seuil est bas exprès : une monoplace vue de trois-quarts couvre peu de
  // cadre, et l'ombre de contact compte à peine. Sous 2 %, il n'y a rien.
  if (opaque < pixels * 0.02) throw new Error("rendu vide (contexte WebGL perdu ?)");
  if (white > opaque * 0.9) throw new Error("rendu saturé (textures manquantes ?)");
  // **Un fond cuit rend le contrôle du vide inopérant** : l'image est opaque
  // partout, donc « rien n'a été dessiné » ressemble à « tout va bien ». Ce qui
  // le trahit, c'est l'écart : un fond seul est un dégradé très doux, une
  // voiture y ajoute forcément des clairs et des sombres. Mesuré sur le seul
  // dégradé, l'écart reste sous une dizaine de niveaux.
  if (max - min < 12) throw new Error("rendu sans voiture (fond seul ?)");
}

function toPng(canvas: HTMLCanvasElement): Promise<Blob | null> {
  return new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
}

export function disposeModel(model: ThreeModule.Group): void {
  model.traverse((object) => {
    const mesh = object as ThreeModule.Mesh;
    if (!mesh.isMesh) return;
    mesh.geometry.dispose();
    for (const raw of Array.isArray(mesh.material) ? mesh.material : [mesh.material]) {
      const material = raw as ThreeModule.MeshStandardMaterial;
      material.map?.dispose();
      material.normalMap?.dispose();
      material.roughnessMap?.dispose();
      material.metalnessMap?.dispose();
      material.emissiveMap?.dispose();
      material.dispose();
    }
  });
}
