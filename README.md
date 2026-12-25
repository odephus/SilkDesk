# SilkDesk 🕷️

A small, original, free and open-source desktop spider for Windows, written in Rust.

SilkDesk is an independent project inspired by the idea of a desktop arthropod companion. It does **not** use another application's source code, binaries, artwork, sounds, or branding.

![Actual v0.9 live physical setae, same mesh pose without and with hair](docs/fur-v09.png)

## Run

Requires Rust stable (MSVC toolchain) on Windows 10/11 to build from source. The beta portable executable requires no account or installation. It is unsigned; use the provided binary checksum and source to verify its origin. Download the portable beta from [GitHub Releases](https://github.com/odephus/SilkDesk/releases).

```powershell
cd SilkDesk
cargo run --release
```

Or build once and launch the portable executable:

```powershell
cargo build --release
.\target\release\silkdesk.exe
```

Press **Ctrl+Shift+P** to open the dedicated SilkDesk Settings window, or use the notification-area icon. Check the hidden-icons arrow if the icon is not initially visible. The spider is click-through, so ordinary desktop interaction continues. Only an explicitly selected, temporary feeding or web-touch mode accepts local clicks.

## v0.10.1 beta

- All three species use original Blender-authored, rigged 3D meshes, animated continuously by simulated planted feet. Different morphology, surface coloration, eyes and leg proportions. No sprite loops.
- Species-specific action selection with persistent energy, vigilance, curiosity and habituation; longer resting and hunting bouts, grooming, visual stalking and orb-web sensing. The articulated locomotion retains stable support feet and continuous transitions. The native notebook has a Behavior page with live model-derived drives and decisions.
- Connected elastic corner webs with real work-area edge attachments, mirrored asymmetric layouts, automatic or manual choice of four corners, actual strand-by-strand construction, tension-only elastic constraints, gravity, mass, propagating/damped vibrations, load transfer, overload fatigue, local tears and repair, pointer disturbance and manual manipulation. Each rebuild creates a different, physically connected pattern, including when the same corner is selected. Darwin builds an orb; jumping spiders stalk instead. [Species guide and scientific sources](docs/species.md).
- Tethered silk swing and landing, moving virtual prey and species-specific hunting, and a live local trust/hunger/stress chart. A per-pixel transparent native Win32 desktop overlay. No Electron or browser runtime.
- A dedicated native settings window and Ctrl+Shift+P hotkey. Select your species, see web progress and stats, and manage actions without nested menus. Species, size, visual cursor interaction, web preferences and a bounded care-stat history are stored locally; no startup entry.

The simulation and real-time rendering are in Rust; the geometry of all three species is originally authored through reproducible Blender Python scripts. The spider observes the current pointer position locally. Ctrl+Shift+P uses a single OS-registered hotkey, not a keyboard hook. The beta only changes the virtual spider in response to cursor motion. It never moves the real system pointer, injects input, records keystrokes, or installs input hooks. Escape cancels explicit temporary interaction modes. No screen capture, keystroke logging, accounts, telemetry, external services or payment.

![Actual simulation stages: construction, completed and deformed silk, swinging, and feeding](docs/physics-preview.png)

![Native settings with corner choice](docs/settings-v05.png)

![Real simulation motion and play-line frames](docs/motion-preview.png)

![Completed physical webs anchored to all four corners](docs/corner-webs.png)

## Interaction

Open Ctrl+Shift+P or the tray to see settings, offer food, swing on silk, or view your relationship graph. Choose the feed placement action, then left-click the desired location; right-click or Esc cancels the one-shot picker. In the web workshop choose Auto or one of the four corners. The Darwin bark spider makes an orb; Wolf and Jumping do not. Darwin's actual construction takes roughly 3–5 minutes, varying with the generated pattern, load, and movement; first strands are visible in a few seconds. Gentle nearby pointer movement can prompt a virtual brushing or play reaction; abrupt close movement may prompt avoidance, with cooldown and recovery. Feeding affects stats only after the virtual insect is physically caught and consumed. [Hunting references](docs/hunting.md). In the web workshop choose **Ağa dokun** (Touch web). The notebook hides, and only the actual physical strands become clickable without a thick visual halo. Click to pluck, drag the selected contact point, and release to see recoil. Esc or right-click on the web exits; idle timeout restores click-through. Blank areas remain click-through.

## 3D assets

Open [the editable Blender rig](assets/darwin/darwin.blend) or import [the rigged GLB](assets/darwin/darwin.glb) into a glTF-compatible tool. The Rust renderer embeds the compact SDM1 mesh generated from the same geometry; it transforms each leg in real time and depth-tests the actual triangles. The Blender preview is an offline render, not the desktop image used by SilkDesk.

![Original Blender Darwin model](assets/darwin/darwin_preview.png)

![Original Blender wolf model](assets/wolf/wolf_preview.png)

![Original Blender jumping model](assets/jumping/jumping_preview.png)

The Wolf and Jumping models are also editable: [Wolf Blender](assets/wolf/wolf.blend), [Wolf GLB](assets/wolf/wolf.glb), [Jumping Blender](assets/jumping/jumping.blend), [Jumping GLB](assets/jumping/jumping.glb). Source scripts are tools/build_darwin.py and tools/build_species.py. The model_info.json files describe the exported meshes. All three SDM1 models have deterministic SDH1 physical hair guides transformed in real time with body and limbs, depth-tested and antialiased. [Setae generation and references](assets/SETAE.md); [ethology research notes](docs/ethology.md). No external model or paid assets. [Material references and provenance](assets/MATERIAL_REFERENCES.md); [Turkish biomechanics research notes](docs/biomechanics.md).

![Actual live 3D mesh motion](docs/darwin-3d-motion.png)

[Actual v0.8 suspended movement and landing animation](docs/swing-v08.gif).

![Actual v0.8 swing sequence](docs/swing-v08.png)

![Runtime v0.10 hunting stages](docs/hunt-v010.png)

[Real-time hunting animation](docs/hunt-motion-v010.gif).

![Runtime v0.10 virtual gestures](docs/gesture-v010.png)

[First beta test instructions](docs/RELEASE_BETA.md) · [Future ANN design, not implemented](docs/ANN_DESIGN.md) · [Contributing](docs/CONTRIBUTING.md).

## Architecture

- `src/sim.rs`: movement and behavioural state machine, alternating foot gait, web-building progress.
- `src/render.rs`: software-rasterised, premultiplied-alpha 3D spider and silk.
- `src/main.rs`: Win32 layered surfaces, notification-area controls, event loop.

```powershell
cargo test
cargo build --release
```

## Roadmap

- Growth, multiple prey species and environmental enrichment.
- More species, colours and progressively finer silhouettes, locomotion and animation.
- Multiple prey types, growth stages and longer configurable activity schedules.
- Optional macOS and Linux backends.

No paid features or closed-source assets are planned.

## License

MIT. See [LICENSE](LICENSE). The Windows Rust bindings are separately licensed MIT/Apache-2.0 by their respective authors. See the dependency licenses in the Cargo registry or upstream repository.
