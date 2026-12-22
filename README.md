# Wave Viewer

**Modular visual synthesis for audio engineers** · Windows x64 · Rust · GPU rendering

Wave Viewer is a Windows prototype for patching audio analysis into GPU image processing. A new patch starts with random pixels. Every image module reads the previous stage, so changing the order changes the result.

## Run the prototype

Build with a Windows x64 Rust toolchain using `cargo build --release`. Run `target\release\wave-viewer.exe` on a driver supporting OpenGL 3.3. The pixel engine uses Rust, native OpenGL calls and project-owned GLSL shaders. The editor, playback, WAV decoder, FFT and file picker use external crates.

1. Choose **File → Open WAV** or drop a mono or stereo WAV into the editor. **AUTO** shows the estimated tempo. **BPM ?** indicates an uncertain result and a 120 BPM fallback. Drag the value to override it.
2. Start with **RANDOM → VIDEO OUT**. Drag **RANDOM OUT** to **SURFACE MESH IN**, then connect **SURFACE MESH OUT** to **VIDEO OUT IN**. Clicking the two ports also works. Drag either end of a connected cable to another compatible port of the same kind. The cable retains its color. Drop on empty space or press Esc to cancel. Right-click a cable to select one of ten colors for that connection. Right-click a port to clear its cables.
3. Click a stage header marked **+** to insert it before the output. Click the header again to bypass it. Use **×** to close a module. Restore it with **Modules** or the **+** in its empty slot. Knob values survive closure during the session. Reconnect the restored module as needed. Drag a knob vertically, hold Shift for fine adjustment or double-click to reset.
4. Choose **Patch → Example · audio modulation** and press Space to hear the source while the audio envelope and LFO drive displacement. **Patch → New · raw noise** restores an unprocessed signal.
5. Hold the left mouse button across pads or sequencer cells to activate them. Hold the right button to clear them. Hover over a pad to identify its target. Only connected effects respond.
6. Drag the monitor divider or use **Detach** to resize the monitor independently. **Pin** keeps it on top. Choose **Settings → Theme** for light or dark controls.

Every OUT can drive every IN unless the connection creates an instantaneous loop. A new source replaces the previous input except on the mixer and the separate modulation path of Displacement. Project persistence, performance recording and MP4 export are planned. The diagrams and profiles below describe the [target design](SPECIFICATIONS.md).

[![Engineering editor concept showing WAV analysis, control mixing, mesh displacement, optical effects and a multitrack sequencer](Wave_Viewer_Visuels/06_editeur_ingenierie.png)](Wave_Viewer_Visuels/06_editeur_ingenierie.svg)

*Engineering editor · Static mockup. The displayed settings are illustrative. [Open full-size SVG](Wave_Viewer_Visuels/06_editeur_ingenierie.svg)*

## Pixel lab

Choose **Patch → Pixel lab** to wire **Random → Pixel → Interactions → Video Out**. Click the module title or its lower ON/OFF switch to insert or bypass it. Use the arrows beneath the knobs to change banks, or right-click the bank name to select one directly. Drag vertically to turn a knob. Hold Shift for fine adjustment and double-click to reset.

**Pixel** addresses individual render texels. Cell size groups samples, and X/Y offsets wrap at the edges. Each row of the RGB matrix produces one output channel from the three input channels. Gain and bias precede the optional binary threshold and quantization. Use **RED**, **GREEN** and **BLUE** for the three matrix rows. In **WRITE**, click **OFF** to arm pixel writing, set the radius to zero and click the monitor to inject one sample. The address uses a top-left origin in render pixels before downstream transformations.

**Interactions** blends the current input with its previous state using Memory. The resulting neighborhood feeds either a signed 3 × 3 kernel or a cellular rule. Coupling blends the center value with the rule result. Control inputs can modulate Pixel gain or Interactions coupling while an image is connected. The rule advances once per rendered frame. Resizing reinitializes the state.

To watch a single pixel move right, set Pixel gain to zero, arm **WRITE** and select an address. On Interactions set Coupling and Memory to 1. In **CLOCK**, press **HOLD**. Use **NORTH**, **CENTER** and **SOUTH** to set W to 1 and all other coefficients to 0. Use **STATE → RST**, then **CLOCK → STEP**. Each step reads the left neighbor. In cellular mode the eight surrounding pixels determine birth and survival. The initial rule uses B3/S23. In the BIRTH and SURVIVE masks, the rightmost bit represents zero neighbors and the leftmost represents eight.

## Universal patching

Try **WAV INPUT → FFT ANALYZER → CV MIXER → VIDEO OUT**. The mixer displays its actual output. Without a spatial signal, the entire monitor follows that level as grayscale. Video Out maps either 0…1 or −1…+1 to RGB8. Click the range in its header to switch. Intermediate GPU stages use signed floating-point textures.

- **WAV INPUT IN** modulates analysis gain. The source audio is read-only.
- **LFO IN** modulates frequency. **RANDOM IN** modulates grain size.
- Image signals sent to scalar controls use the luminance of the center pixel from the previous frame. For spatial detail, route Random through the visual stages and patch the mixer into Displacement.

## Signal flow

The WAV source is read-only. Playback supplies the sample clock. Analyzers operate on separate working buffers and expose control signals to the visual graph. Visual modules have no write access to audio samples.

```mermaid
flowchart LR
    W[WAV source] --> P[Playback]
    W --> A[FFT / RMS / transients]
    P -->|Sample clock| T[Transport]
    T --> S[Pads / sequencer / automation]
    A --> C[Control graph]
    S --> C
    C --> G[GPU simulation and rendering]
    G --> M[Monitor]
    G --> V[Video encoder]
    W --> E[AAC encoder]
    E --> X[MP4]
    V --> X
```

Changing a patch, freezing a frame or triggering a blackout leaves playback running. The export path applies no creative audio processing. AAC compression is lossy.

## Planned reference patch · Immersion

A single luminous mesh fills the frame throughout the track. Low-frequency energy drives broad deformation. A slow oscillator maintains motion between beats. Each detected kick adds a short displacement pulse.

![Displacement subcircuit combining smoothed bass energy, a low-frequency oscillator and a kick envelope](Wave_Viewer_Visuels/03_sous_circuit.png)

| Signal path | Starting configuration | Probe |
| --- | --- | --- |
| Bass → smoother | 80 ms smoothing | Control amplitude before and after smoothing |
| LFO → gain | 0.25 Hz, gain 0.35 | One cycle every 4 seconds |
| Kick → ADSR | One trigger per detected attack | Trigger sample index and envelope shape |
| Sum → clamp → displacement | Limit the summed control to [0, 2] | Peaks before limiting and final displacement control |

**First experiment.** Loop a passage with isolated kicks. Disconnect the bass envelope and observe the four-second LFO cycle. Reconnect the envelope through the summing module. Probe both sides of the limiter to identify which peaks flatten out, then reduce the bass gain until the individual impacts are visible again.

## Circuit editor

| Interface | Planned behavior |
| --- | --- |
| Universal jacks | A signal may drive an image input or a control. Video Out converts the final signal to display levels. |
| Routing | One output can drive multiple inputs. Mixing and type conversion use explicit modules. Feedback requires a delay or frame memory. |
| Live editing | Validate connections and dependency order before switching graphs at a frame boundary. Keep the last valid graph active during rewiring. |
| Inspection | Trace dependencies, probe CV waveforms, inspect spectra and preview intermediate textures on a detachable monitor. |
| Diagnostics | Report frame time, effective frame rate, GPU memory usage, missed frames and encoder state where measurable. |

## Sequencing and replay

[![Live console concept with 16 assignable pads and a multitrack step sequencer](Wave_Viewer_Visuels/05_console_live.png)](Wave_Viewer_Visuels/05_console_live.svg)

*Live console · Static mockup. [View the modular rack layout](Wave_Viewer_Visuels/04_rack_modulaire.svg)*

- **16 assignable pads** with immediate, beat-aligned or bar-aligned triggering.
- **16, 32 or 64 steps** with independent track lengths, rhythmic divisions and trigger probabilities.
- **Sample-timed automation** for pad edges, parameter changes, routing edits and sequencer operations.
- **Repeatable playback** from the initial patch state, random seeds and ordered events. Seeking restores simulation state from a valid checkpoint or the start of the track.

## Future implementation targets

| Subsystem | Design target |
| --- | --- |
| Runtime | Windows x64, Rust executable and internal library, offline operation |
| Input baseline | WAV PCM 16-bit, mono or stereo, 44.1 or 48 kHz |
| GPU | Native Vulkan and SPIR-V shaders, NVIDIA RTX 2070 with 8 GB VRAM as the reference device |
| Reference profile | Native 1920 × 1080 at 60 fps, pending hardware benchmarks |
| Video export | MP4, H.264 via NVENC, optional HEVC, 720p through 2160p at 30 or 60 fps |
| Audio export | Proposed AAC stereo at 320 kbit/s for stereo sources |

During live playback, audio timing takes priority. The preview may reduce quality or skip a presentation under load. Offline export waits for every frame.

### Synchronization and verification

For sample rate `S`, frame rate `F` and `N` audio frames, derive each video boundary directly from its index to avoid cumulative rounding errors.

```text
first_sample(i) = floor(i × S / F)
video_frames    = ceil(N × F / S)
```

| Acceptance test | Expected result |
| --- | --- |
| Export a 257.2 s source | 7,716 frames at 30 fps or 15,432 frames at 60 fps |
| Place reference impulses at the start, middle and end | At most one frame of audiovisual offset after delay compensation, with no cumulative drift |
| Export two different visual patches with identical audio settings | Matching decoded audio tracks and an unchanged source WAV checksum |
| Rewire the graph during playback | Uninterrupted audio while the new graph is validated |

## Development milestones

- [ ] **End-to-end pipeline** — WAV playback, analysis, one GPU surface, monitoring and synchronized MP4 export.
- [ ] **Interactive workstation** — Patch editor, probes, Immersion, pads, sequencing, recording and project replay.
- [ ] **Extended processing** — Reusable subcircuits, persistent fields, advanced optics, MIDI and high-resolution benchmarks.

[Engineering specification (French)](SPECIFICATIONS.md) · [Diagrams and interface studies](Wave_Viewer_Visuels/) · [Releases](https://github.com/code34/wave-viewer/releases)

[MIT License](LICENSE) · Copyright © 2026 Nicolas Boiteux
