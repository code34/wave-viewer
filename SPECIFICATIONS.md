# Wave Viewer — Spécifications fonctionnelles et techniques

**Cible** — Application Windows x64 en Rust pour la synthèse visuelle modulaire en temps réel et l’export MP4.  
**Statut** — Cahier des charges de conception. Les fonctionnalités et les débits décrits sont des objectifs à tester.  
**Référence** — [Projet Wave Viewer](README.md) · [Licence MIT](LICENSE)

## 1. Contrat utilisateur

L’utilisateur ouvre un WAV local, construit un circuit graphique en reliant des modules, joue des effets sur des pads, programme une séquence et exporte son mix visuel sur toute la durée du morceau. Le logiciel fonctionne hors ligne, sans compte, service distant ni coût par rendu.

**Le pixel est la matière travaillée. Le son reste intact.** L’analyse extrait des commandes pour l’image. Aucun câble, effet, pad, paramètre ou événement d’automation ne peut modifier le signal destiné à l’écoute ou à l’export.

Un seul programme regroupe l’éditeur, le moniteur et l’export. Le projet reste spécialisé dans la création de clips. Le premier lancement propose un circuit complet et modifiable qui fonctionne dès le chargement du WAV.

### Parcours de référence

1. Charger le morceau, contrôler sa durée et écouter un passage.
2. Partir d’un circuit vide ou du préréglage **Immersion**. Suivre une commande depuis sa source jusqu’au pixel avec une sonde.
3. Débrancher l’enveloppe des graves, la remplacer par un oscillateur, puis mélanger les deux. Voir immédiatement les différences sans interruption du son.
4. Programmer une boucle de 16 pas, jouer des pads par-dessus et enregistrer les mouvements de potentiomètres.
5. Corriger la prise sur la chronologie, sauvegarder, rouvrir et rejouer le projet.
6. Exporter une plage de contrôle ou le morceau entier. Le moniteur et l’export utilisent le même circuit.

## 2. Séparation des chemins audio et vidéo

```mermaid
flowchart TD
    W[WAV en lecture seule] --> P[Échantillons source]
    P --> L[Lecture audio]
    P --> A[Analyse en lecture seule]
    P --> E[Encodage audio]
    L -->|Horloge| T[Transport]
    T --> S[Pads et séquenceur]
    A --> C[Commandes visuelles]
    S --> C
    C --> G[Calcul et rendu GPU]
    G --> M[Moniteur]
    G --> V[Encodage vidéo]
    E --> X[Conteneur MP4]
    V --> X
```

- **Import** — Lire le format, la fréquence, les canaux, le nombre de trames audio et les blocs WAV facultatifs. Prendre en charge au minimum le PCM 16 bits mono et stéréo à 44,1 et 48 kHz. Cibles complémentaires proposées pour les sources studio, PCM 24/32 bits et flottant 32 bits.
- **Lecture** — Le transport gère lecture, pause, arrêt, recherche et boucle de travail. Utiliser la position des échantillons effectivement joués comme horloge. Les calculs GPU, l’écriture disque et la compilation du graphe ne doivent jamais bloquer la lecture.
- **Analyse** — Fenêtrage, gain de mesure, filtrage, réduction mono éventuelle et normalisation agissent sur des données de travail distinctes. Conserver les canaux originaux pour la lecture et l’export. Évaluer les énergies par canal pour éviter l’annulation de canaux en opposition de phase.
- **Export** — Aucun changement créatif de volume, de dynamique, de tempo, de hauteur, d’égalisation ou de position stéréo. L’encodage AAC est avec pertes. Il ne garantit pas l’identité numérique avec le PCM. Le fichier WAV reste inchangé.
- **Protection** — Interdire toute destination qui désigne le fichier source. Un projet ou un préréglage ne peut pas rediriger l’audio vers un module graphique.

## 3. Poste de travail

| Zone | Commandes et informations |
|---|---|
| Bandeau supérieur | Fichier, projet, position, durée, tempo, division, boucle, lecture, arrêt, prise, export et indicateurs de charge |
| Palette gauche | Modules classés par famille, recherche, description, connecteurs et unités |
| Plan central | Schéma logique navigable, déplacement et zoom, prises, câbles, groupes, sous-circuits et sondes |
| Inspecteur droit | Paramètres du module sélectionné, valeur de base, modulation, valeur résultante, plage, unité et remise à zéro |
| Moniteur détachable | Prévisualisation réelle, plein écran, deuxième écran, choix d’un point de mesure intermédiaire ou de la sortie finale |
| Partie basse | 16 pads assignables, séquenceur multipiste, formes d’onde, position de lecture et courbes d’automation |
| Diagnostic | Cadence effective, temps par image, mémoire GPU, images manquées et état de l’encodeur quand mesurables |

Les prises d’entrée sont à gauche et les sorties à droite. Chaque connexion porte un sens, un nom de port et un code visuel qui reste compréhensible sans distinguer les couleurs. L’utilisateur peut isoler le chemin d’un signal, suivre ses dépendances et lire les valeurs en direct. Les moniteurs affichent des mesures réelles ou une indication d’indisponibilité.

### Câblage et édition

- Brancher par glisser-déposer ou par sélection successive de deux prises. Déplacer une extrémité, débrancher, dupliquer, supprimer et annuler ou rétablir les actions.
- Une sortie alimente plusieurs entrées. Une entrée simple admet une source. Les mélanges utilisent un opérateur explicite. Afficher la connexion qui sera remplacée.
- Signaler avant validation les types incompatibles, les entrées obligatoires absentes et les cycles instantanés. Conserver le dernier circuit valide pendant une modification incomplète.
- Chaque réglage modulable expose une prise, un potentiomètre et une saisie numérique précise. Montrer la plage, la polarité, le facteur de modulation et l’unité. Vérifier les bornes après modulation.
- Ouvrir un module composé pour examiner son schéma interne. Encapsuler une sélection, publier les ports et paramètres utiles, nommer puis sauvegarder le composant pour le réutiliser dans un autre circuit.
- Un module graphique désactivé transmet son entrée lorsque les types le permettent. Un générateur désactivé fournit son état neutre documenté.

## 4. Signaux et logique d’exécution

| Type | Contenu | Exemple |
|---|---|---|
| Source d’analyse | Vue immuable de l’audio, accessible uniquement aux analyseurs | WAV vers FFT |
| CV | Commande continue unipolaire, bipolaire ou exprimée dans une unité déclarée | Énergie vers amplitude |
| Gate | État maintenu pendant un intervalle | Pad maintenu vers enveloppe |
| Trigger | Événement horodaté avec intensité | Attaque vers onde de choc |
| Champ | Texture de scalaires ou vecteurs | Vitesse, pression, masque, profondeur |
| Géométrie | Sommets, attributs et topologie | Grille vers déformation |
| Image | Texture couleur avec transparence et espace colorimétrique déclaré | Bloom vers composition |

Chaque port déclare type, unité, domaine, caractère obligatoire et valeur déconnectée. Les conversions passent par des modules identifiables. Un trigger doit rester détectable entre deux rafraîchissements vidéo. Un gate produit des fronts d’ouverture et de fermeture distincts.

L’éditeur valide le graphe, ordonne les dépendances et prépare un plan d’exécution avant de le substituer à une frontière d’image. Une rétroaction doit traverser une mémoire explicite qui lit l’état précédent et écrit dans une autre ressource. Refuser toute boucle sans délai et indiquer les modules impliqués.

### Exemple de sous-circuit de déformation

```mermaid
flowchart TD
    B[Graves] --> F[Lissage 80 ms]
    O[LFO 0,25 Hz] --> G[Gain 0,35]
    F --> A[Addition]
    G --> A
    K[Attaque grave] --> E[Enveloppe]
    E --> A
    A --> C[Limitation de 0 à 2]
    C --> D[Amplitude du déplacement]
    M[Maillage] --> D
    D --> R[Rendu de la surface]
```

Les valeurs du schéma sont des réglages de départ. Le potentiomètre fixe la valeur de base. La commande reçue, multipliée par sa profondeur signée, s’y ajoute avant limitation. Les modes multiplicatifs passent par un opérateur dédié.

## 5. Catalogue fonctionnel cible

| Famille | Modules et réglages attendus |
|---|---|
| Mesure audio | FFT, RMS, filtres passe-bande, phase, corrélation stéréo, flux spectral, seuil et durée de réarmement |
| Sources de commande | LFO sinus, triangle, rampe, impulsion, bruit blanc et bruit cohérent, fréquence, phase, amplitude, rapport cyclique et réinitialisation |
| Logique | AND, OR, XOR, NOT, comparateur à hystérésis, compteur, bascule, multiplexeur |
| Calcul | Addition, soustraction, multiplication, division protégée, puissance, valeur absolue, sinus, cosinus, inversion, limitation, interpolation et mélange pondéré |
| Temps | ADSR, attaque et relâchement, échantillonnage et maintien, intégrateur, dérivateur, délai, inertie et mémoire d’image |
| Génération | Pixels, grille, maillage, sphère, spline, champ vectoriel, fractales et particules |
| Géométrie | Translation, rotation, échelle, torsion, subdivision, déplacement, morphing et turbulence |
| Dynamique | Diffusion, attraction, répulsion, fragmentation, fusion, gravité, collisions, propagation d’ondes, advection et fluides |
| Matière et lumière | Émission, transparence, rugosité, métal, verre, réfraction, éclairage ponctuel, directionnel, ambiant et volumétrique |
| Optique | Glow, bloom HDR, flares anamorphiques, poussières, profondeur de champ, flou de mouvement, aberration chromatique et distorsion |
| Composition | Mélange alpha, addition, multiplication, masques, profondeur, feedback avec atténuation, rotation et zoom |
| Instrumentation | Oscilloscope CV, spectre, spectrogramme, enveloppe, histogramme, inspection de champ et prévisualisation intermédiaire |
| Sorties | Moniteur autonome et sortie vidéo vers l’encodeur |

Chaque module documente son comportement à vide, son état initial, son coût mesuré si disponible et la façon de le réinitialiser. Les divisions par zéro et les valeurs non finies sont contenues localement avec diagnostic.

Les sorties sub, graves, médiums et aigus ont des limites réglables. La taille FFT, la fenêtre, le recouvrement, la sensibilité et les constantes temporelles sont configurables. Les détecteurs de kick, de caisse claire ou de voix fournissent des estimations issues du mix. Distinguer une bande médium d’une piste vocale isolée. Afficher les événements sur la chronologie pour permettre leur correction.

## 6. Synthèse de matière visuelle

Le pixel final résulte de l’échantillonnage de plusieurs états. La grille de sortie reste fixe. Pour produire du mouvement, les opérateurs déplacent des coordonnées, transportent des champs ou projettent une géométrie.

| Donnée | Représentation envisagée | Usage |
|---|---|---|
| Couleur et alpha | RGBA linéaire en virgule flottante | Composition et émission |
| Position et relief | Coordonnées UV, déplacement XY, profondeur Z | Plis, perspective, réfraction |
| Vitesse | Champ vectoriel XY | Transport de matière et inertie |
| Énergie | Champ scalaire | Excitation et dissipation locales |
| Historique | Textures alternées ou tampon circulaire | Traînées, feedback et propagation |

Allouer uniquement les ressources nécessaires au circuit. Conserver les hautes lumières en précision flottante jusqu’au traitement final. Prévoir une précision interne 16 ou 32 bits selon le calcul. Un rendu HDR interne n’implique pas une sortie vidéo HDR.

### Préréglage de référence « Immersion »

Une seule surface lumineuse évolue pendant tout le morceau. Elle remplit le cadre, y compris lors des rotations et des déformations maximales. La caméra suit les plis à proximité. Aucun changement de scène automatique ne remplace la matière.

| Source | Traitement | Action visible |
|---|---|---|
| Sub et graves | Lissage, gain et inertie | Soulèvement et contraction des fibres |
| Attaques graves | Impulsion avec position et rayon | Onde locale dont la propagation persiste après l’impact |
| Attaques médium-aiguës | Enveloppe brève | Torsion, rupture locale et flare |
| Médiums | Modulation lente et bruit cohérent | Épaisseur, ramifications et évolution du relief |
| Aigus | Enveloppe rapide | Scintillement et vitesse des poussières |
| Énergie sur plusieurs secondes | Intégration et limitation | Densité, mouvement de caméra et évolution chromatique |

Les ondes peuvent se croiser et interférer. Régler vitesse, amortissement et rayon. Le feedback conserve la mémoire des images précédentes. Les transitions chromatiques varient localement. Les poussières utilisent plusieurs profondeurs, des vitesses distinctes et une parallaxe. Les flares suivent les zones lumineuses.

**Défaut à corriger** — Des points parasites ont été signalés sur les bords du prototype. Leur cause reste à diagnostiquer. Tester séparément maillage, particules, convolution et feedback. Prévoir une marge de rendu réglable suivie d’un recadrage, dimensionnée selon les déplacements et rayons de filtrage. Essayer 20 % de marge, puis ajuster d’après les tests. Empêcher la lecture de la ligne voisine au bord d’une texture. Atténuer les particules sortantes. Contrôler les quatre côtés après encodage, avec et sans anticrénelage temporel.

## 7. Pads, séquenceur et automation

### Jeu en direct

Présenter 16 pads assignables sous le schéma. Chaque pad peut piloter plusieurs entrées de plusieurs modules. Montrer son nom, son mode, ses destinations et ses états armé, en attente, actif ou relâché.

| Mode | Comportement |
|---|---|
| Momentané | Maintenir le gate pendant l’appui |
| Bascule | Alterner entre deux états |
| Impulsion | Émettre un événement unique |
| Enveloppe | Déclencher une ADSR avec durée et relâchement |
| Instantané | Rappeler un ensemble de paramètres |
| Morphing | Interpoler entre deux configurations pendant une durée choisie |
| Séquence | Lancer ou arrêter un motif programmé |

Déclenchement immédiat, au prochain temps ou à la prochaine mesure. Affectations possibles pour la première banque — onde, fractale, morphing, vortex, flare, poussières, glitch, bloom, inversion, feedback, zoom, gel, rupture, pulsation, distorsion et noir. Le gel et le noir laissent l’audio poursuivre sa lecture.

### Programmation

- Séquenceur multipiste de 16, 32 ou 64 pas. Tempo, signature, division, origine de grille et longueur de boucle réglables. Ne pas imposer un tempo identique à tous les WAV.
- Chaque piste choisit sa destination, sa longueur, sa division rythmique et sa probabilité de déclenchement. Chaque pas peut porter une intensité, une durée et une valeur de commande.
- Programmer plusieurs boucles de longueurs différentes, des courbes continues et des transitions entre configurations. Permettre l’écoute en boucle d’une plage et l’édition des événements.
- Modes **direct**, **programmé** et **hybride**. Dans ce dernier, combiner les impulsions et définir explicitement la priorité des valeurs concurrentes. Par défaut proposé, la manipulation manuelle prend la main puis rejoint progressivement la courbe au relâchement.
- Enregistrer les appuis et relâchements, les paramètres, rappels, changements de câblage et opérations de séquenceur sur l’horloge audio. Conserver l’état de départ, les graines aléatoires et l’ordre des événements simultanés.
- Rejouer, déplacer, corriger ou supprimer une action sans refaire la performance. Une recherche temporelle doit reconstruire l’état des simulations depuis le début ou un point de reprise valide.
- Extension MIDI prévue pour affecter par apprentissage les notes, vélocités, potentiomètres et faders physiques aux mêmes commandes visuelles. Aucun contrôleur requis pour utiliser le logiciel.

## 8. Architecture Rust et GPU

Un exécutable Windows et une bibliothèque Rust interne dédiée à Wave Viewer. Cible matérielle de référence, NVIDIA RTX 2070 avec 8 Go de VRAM. Les performances devront être mesurées sur la carte réelle.

| Module Rust proposé | Responsabilité |
|---|---|
| `wav`, `transport` | Lecture immuable, position en échantillons, périphérique de lecture |
| `analysis` | FFT, mesures, détection et cache indépendant de la cadence vidéo |
| `patch` | Types de ports, validation, sous-circuits et plan d’exécution |
| `control` | CV, logique, enveloppes, pads, séquences et automation |
| `gpu` | Interfaces Vulkan, allocation, commandes, barrières et synchronisation |
| `visual` | Calcul par shaders, champs, géométrie, composition et post-traitement |
| `ui`, `project` | Éditeur de circuits, instrumentation, sérialisation et migrations |
| `export` | Horodatage, transfert des images, encodage, multiplexage et vérification |

### Contrat Rust indicatif

```rust
pub type SampleIndex = u64;

pub enum PortKind {
    AnalysisSource, Cv, Gate, Trigger, Field, Geometry, Image,
}

pub struct Trigger {
    pub sample: SampleIndex,
    pub strength: f32,
}

pub struct FrameTime {
    pub frame: u64,
    pub first_sample: SampleIndex,
    pub end_sample_exclusive: SampleIndex,
}

pub trait Analyzer {
    fn analyze(&mut self, pcm: &[f32], sample_rate: u32, channels: u16);
}

pub trait VisualOperator {
    type Inputs;
    type Outputs;
    fn reset(&mut self, seed: u64);
    fn process(&mut self, time: &FrameTime, inputs: &Self::Inputs) -> Self::Outputs;
}
```

Les entrées et sorties des opérateurs visuels sont limitées par le registre des ports. Aucune référence au périphérique sonore ou au tampon audio de sortie ne leur est fournie. Isoler les appels système et les blocs Rust non sûrs dans des interfaces vérifiables.

### Arbitrages techniques

- Privilégier les traitements développés en Rust dans le projet, dont les mathématiques, la lecture WAV, les commandes et l’analyse. Réduire les dépendances Cargo. L’absence totale de dépendances reste une préférence à confronter au coût de maintenance.
- Piste privilégiée pour la bibliothèque graphique interne, Vulkan natif avec interfaces Rust minimales et shaders compilés en SPIR-V. Précompiler les shaders distribués pour éviter un SDK à installer chez l’utilisateur. Le pilote reste nécessaire.
- Exécuter les transformations parallèles et les traitements de textures sur le GPU. Réutiliser les allocations, borner la mémoire des historiques et limiter les copies vers le CPU. Séparer lecture audio, préparation des commandes, rendu et encodage par des files bornées.
- Cible d’encodage vidéo NVIDIA NVENC. Le choix entre intégration native et FFmpeg local avec NVENC reste ouvert. Traiter séparément l’encodage audio et le multiplexage MP4. Documenter les composants distribués et leurs licences.
- En cas de surcharge en direct, préserver l’horloge audio et réduire la qualité de prévisualisation ou sauter une présentation. Pendant l’export hors temps réel, attendre le calcul de chaque image. Ne jamais accélérer le morceau pour compenser une machine lente.

## 9. Projet et reproductibilité

Le projet sauvegarde la référence au WAV, son empreinte, les versions du format et des modules, le graphe complet, les positions, les paramètres, les ports, les câbles, les sous-circuits, les pads, les motifs, le tempo, les automations, les graines et le profil d’export. Un format JSON versionné est proposé. Les préréglages sont réutilisables indépendamment du morceau.

Signaler les fichiers déplacés et proposer une relocalisation. Avertir si l’empreinte diffère. Ne jamais supprimer silencieusement les modules inconnus. Préserver une sauvegarde récupérable en cas d’échec d’écriture.

La simulation utilise un pas temporel indépendant de la cadence d’affichage. La même prise doit reproduire les mêmes événements aux mêmes instants. Vérifier les rendus sur une configuration identique avec une tolérance documentée pour les calculs flottants. L’identité binaire entre pilotes différents n’est pas présumée.

## 10. Prévisualisation et export MP4

| Paramètre | Cible |
|---|---|
| Résolution | 1280 × 720, 1920 × 1080 ou 3840 × 2160, en indiquant la résolution de calcul réelle |
| Cadence | 30 ou 60 images/s, 120 en option selon le profil |
| Vidéo | H.264 par défaut, HEVC en option, débit ou qualité réglable |
| Audio | AAC stéréo 320 kbit/s proposé pour une source stéréo, sans traitement créatif |
| Durée | Morceau entier par défaut, plage sélectionnée pour un essai |
| Qualité | Anticrénelage, suréchantillonnage, marge, précision et qualité des effets réglables |
| Retour utilisateur | Progression, durée estimée, annulation, erreurs, chemin et bilan du fichier |

Pour une fréquence audio **S**, une cadence **F** et **N** trames audio, calculer le début de l’image **i** à l’indice entier `floor(i × S / F)`. Utiliser des intervalles semi-ouverts pour traiter chaque événement une fois. Générer `ceil(N × F / S)` images et limiter la présentation finale à la durée du son. Éviter les additions successives de durées arrondies. Compenser le retard d’analyse et le délai d’encodeur lors de l’horodatage.

Le profil de référence vise 1080p60 natif. Le temps réel à cette qualité reste à mesurer selon la complexité du circuit. Proposer une prévisualisation plus légère sans modifier la prise. Écrire dans un fichier temporaire, vérifier les pistes et finaliser uniquement après succès. Décrire clairement les solutions disponibles si le GPU, la mémoire, le codec ou l’espace disque sont insuffisants.

## 11. Recette et critères de livraison

| Test | Résultat attendu |
|---|---|
| Intégrité audio | Empreinte du WAV identique avant et après. Avec les mêmes réglages d’encodeur, comparer les pistes audio décodées de deux exports aux circuits visuels radicalement différents. Elles doivent coïncider. |
| Câblage | Une sortie pilote plusieurs entrées compatibles. Une image vers un CV et une boucle instantanée sont refusées. Une boucle avec mémoire fonctionne. |
| Schéma interne | Ouvrir, modifier, encapsuler, sauvegarder et recharger un sous-circuit conserve ses ports et son comportement. |
| Réactivité | Utiliser un WAV de test comportant silence, impulsions et bandes isolées. Vérifier à la sonde les déclenchements et les réactions distinctes de chaque destination. |
| Temps réel | Jouer et recâbler pendant la lecture. Aucune rupture audio. Mesurer la latence des pads et publier cadence, temps par image et mémoire sur le matériel testé. |
| Séquenceur | Combiner des boucles de longueurs différentes avec des pads quantifiés. Vérifier les fronts, durées et probabilités reproductibles après réouverture. |
| Automation | Rejouer une prise avec gel, noir, changement de câble et courbe continue. Comparer les événements en lecture normale, après recherche et en export. |
| Bords | Examiner les quatre côtés et les coins à amplitude maximale, isoler les couches, vérifier le fichier encodé et exclure les points parasites fixes ou les coutures. |
| Synchronisation | Avec des impulsions de référence au début, au milieu et à la fin, vérifier un écart inférieur ou égal à une image après compensation, sans dérive cumulative. |
| Export complet | Pour un WAV de 257,2 s, obtenir 7 716 images à 30 images/s ou 15 432 à 60 images/s. Décoder intégralement le MP4, vérifier durée, dimensions, cadence, canaux et fin du son. |
| Robustesse | Tester WAV tronqué, silence intégral, source manquante, mémoire insuffisante, disque plein, annulation et encodeur absent. Préserver le projet et les fichiers existants. |

### Ordre de réalisation proposé

1. **Chaîne complète minimale** — Ouverture WAV, lecture, analyse, branchement CV vers une surface GPU, moniteur et export complet synchronisé.
2. **Instrument jouable** — Éditeur de câblage, instrumentation, préréglage Immersion, pads, séquenceur, automation, sauvegarde et rejeu.
3. **Extension du catalogue** — Sous-circuits, champs persistants, effets avancés, MIDI et profils haute résolution. Mesurer chaque palier sur la machine cible.

Chaque palier doit disposer d’un circuit de démonstration reproductible et d’un rapport de tests. Les aperçus présentés comme représentatifs doivent provenir du programme et du circuit réellement utilisés pour l’export.
