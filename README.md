# Wave Viewer

**Jouez de la lumière au rythme de votre musique.**

Les basses soulèvent une surface lumineuse. Chaque coup de grosse caisse y propage une onde. Sur le dernier temps, vous gelez l’image d’un geste. Le morceau continue.

Wave Viewer est un projet de synthétiseur visuel modulaire pour Windows. L’idée est de partir d’un WAV, de jouer les effets en direct et de transformer la prise en clip MP4, entièrement hors ligne.

[![Maquette de la console avec modules câblés, 16 pads et séquenceur multipiste](Wave_Viewer_Visuels/05_console_live.png)](Wave_Viewer_Visuels/05_console_live.svg)

> **En conception** · Le dépôt contient les spécifications et les maquettes statiques. Aucune version à tester pour le moment. [Suivre les prochaines versions sur GitHub](https://github.com/code34/wave-viewer/releases)

## Première session avec *Immersion*

Le préréglage **Immersion** proposera un circuit déjà câblé, modifiable dès le premier morceau. Une seule surface remplit l’écran. La caméra en suit les plis pendant que la musique en transforme le relief.

| Dans le morceau | À l’écran |
| --- | --- |
| Les graves montent | Les fibres se soulèvent puis se contractent. |
| Deux frappes se succèdent | Les ondes se croisent et interfèrent. |
| Les aigus crépitent | Les poussières accélèrent et scintillent. |
| L’intensité augmente sur plusieurs mesures | La caméra se déplace et les couleurs évoluent. |

### Une boucle de 16 pas à essayer

1. **Câblez le mouvement.** Reliez les graves au relief de la surface. Remplacez-les par un oscillateur lent, puis mélangez les deux pour garder un mouvement entre les frappes.
2. **Posez le rythme.** Programmez une onde aux pas 1 et 9, puis un éclat lumineux au pas 13.
3. **Jouez par-dessus.** Maintenez le pad *Freeze* au pas 15 et relâchez-le au retour de la boucle. Ajustez le zoom pendant la prise.
4. **Affinez le clip.** Décalez un déclenchement sur la chronologie, corrigez la courbe de zoom et exportez un extrait avant le morceau entier.

[![Vue du rack modulaire avec banque de pads et grille de 16 pas](Wave_Viewer_Visuels/04_rack_modulaire.png)](Wave_Viewer_Visuels/04_rack_modulaire.svg)

Le séquenceur prévu propose **16, 32 ou 64 pas** par motif. Les **16 pads assignables** pourront déclencher plusieurs effets ensemble, immédiatement, au prochain temps ou à la prochaine mesure.

## Du son au pixel

Dans ce circuit, trois commandes déterminent le relief. Les graves lissés donnent le mouvement général, l’oscillateur ajoute une pulsation régulière et chaque frappe déclenche une poussée brève. Un limiteur borne leur somme avant la déformation du maillage.

[![Sous-circuit de déformation combinant graves, oscillateur et enveloppe de grosse caisse](Wave_Viewer_Visuels/03_sous_circuit.png)](Wave_Viewer_Visuels/03_sous_circuit.svg)

L’éditeur permettra de suivre chaque commande à la sonde, de prévisualiser une étape intermédiaire et de sauvegarder un sous-circuit pour le réutiliser sur un autre morceau.

<details>
<summary><strong>Explorer la maquette détaillée de l’éditeur</strong></summary>

[![Éditeur détaillé, de l’analyse du WAV au rendu avec particules et bloom](Wave_Viewer_Visuels/06_editeur_ingenierie.png)](Wave_Viewer_Visuels/06_editeur_ingenierie.svg)

</details>

## Le son reste intact

Le WAV sera ouvert en lecture seule. L’analyse fournira des commandes à l’image. Même un gel ou un écran noir laissera la musique se poursuivre. La piste audio du MP4 sera encodée depuis la source, sans effet sonore. L’encodage AAC reste avec pertes.

<details>
<summary><strong>Voir les chemins audio et vidéo et les objectifs techniques</strong></summary>

![Séparation entre lecture, analyse visuelle et encodage audio](Wave_Viewer_Visuels/02_separation_audio.png)

La position de lecture audio servira d’horloge aux pads et au séquenceur. Le moniteur et l’export utiliseront le même circuit. En cas de surcharge, la prévisualisation pourra sauter une image. L’export attendra le calcul de chacune.

![Architecture prévue du WAV au MP4 avec rendu GPU et encodage NVENC](Wave_Viewer_Visuels/01_architecture.png)

| Composant | Cible à valider |
| --- | --- |
| Application | Windows x64, Rust, Vulkan |
| Entrée | WAV PCM 16 bits, mono ou stéréo, 44,1 ou 48 kHz |
| Profil de référence | 1080p à 60 images/s sur RTX 2070 de 8 Go |
| Export | MP4, H.264 via NVENC, AAC stéréo à 320 kbit/s pour une source stéréo |

Le profil de référence reste à mesurer sur le matériel cible.

</details>

## Vers la première version testable

- [ ] **Premier clip** — Lire un WAV, piloter une surface sur le GPU et vérifier la synchronisation du MP4 jusqu’à la dernière image.
- [ ] **Première performance** — Ajouter Immersion, le câblage interactif, les pads, le séquenceur, l’enregistrement et le rejeu.
- [ ] **Extensions** — Réutiliser des sous-circuits, enrichir les effets, connecter un contrôleur MIDI et tester les profils haute résolution.

[Spécifications et critères de test](SPECIFICATIONS.md) · [Toutes les maquettes et tous les schémas](Wave_Viewer_Visuels/) · [Licence MIT](LICENSE)

Copyright © 2026 Nicolas Boiteux
