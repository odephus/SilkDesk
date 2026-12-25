# SDH1 physical setae for SilkDesk

Each original SDM1 mesh has a matching lightweight SDH1 sidecar containing root and tip in the exact local coordinates of that body or canonical limb. The renderer transforms the body and eight three-segment leg chains, depth-tests the tapered hairs, and antialiases subpixel shafts. These are rigid-attached physical fibres, not a screen-space fuzzy outline or an imported photograph.

## Reproduction

After building the SDM1 models, run:
```
python tools/build_setae.py
```
The generator is deterministic and requires only Python's standard library. It reads the original mesh and selects genuine surface points by triangle area and barycentric sampling, favours lateral silhouette surfaces, rejects tiny and excessively skinny triangles (which can be existing setae), culls ventral regions and avoids all eight ocular lenses and smooth mouthparts. Pale setae concentrations follow the existing baked pigment field. The salticid's densely setose palps and lateral cephalic fringe receive additional guides, while the orb-weaver has a shorter, bark-like coating. The shaft lengths and thicknesses have been art-directed at desktop display scale for visibility, not asserted as measured biological dimensions.

| Species | Body | Per canonical segment | Full 8-leg instances |
| --- | ---: | ---: | ---: |
| Darwin bark | 950 | 48 | 2102 |
| Wolf | 1250 | 60 | 2690 |
| Jumping | 1550 | 72 | 3278 |

## Binary layout

All values little-endian. Magic: `SDH1`, then u32 part count (4). Each part: u32 part id (0 body, 1 femur, 2 tibia, 3 tarsus), u32 guide count, then count records. Each record: f32 root x/y/z, f32 tip x/y/z, f32 root radius, RGBA8 straight-alpha pigment. Total 32 bytes per guide. Body uses +X anterior, +Y lateral, +Z up; limbs use canonical X 0..1 with normalized Y/Z cross radius. The distal sweep is encoded in canonical X. Renderer should use taper and a small antialias footprint to preserve delicate shafts. No SDM1 layout change.

## Biological inspiration

- [Edwards (1980), Taxonomy, ethology and ecology of Phidippus](https://www.peckhamia.com/library/Edwards_1980_Phidippus.pdf#page=12): describes dark body vestiture, scale-like markings on legs and palps, and longer hairs localized on the lateral head and ocular margins. This informs the denser jumping-spider placement.
- [Townsend & Felgenhauer (1999), Ultrastructure of the cuticular scales of lynx spiders and jumping spiders](https://pubmed.ncbi.nlm.nih.gov/29852725/): microscopy establishes how differently structured scales can be colored or iridescent.
- [Phidippus audax scales, David E. Hill, CC BY 2.0 microscopy reference](https://commons.wikimedia.org/wiki/File:Phidippus_audax_(Hentz_1845)_scales.jpg): shows a pale dorsal patch of distinct scales rather than an undifferentiated painted mark. Reference only; no image copied into project.
- [Kuntner & Agnarsson (2010), Web gigantism in Darwin’s bark spider](https://www.americanarachnology.org/journal-joa/joa-all-volumes/detail/article/download/arac-38-02-346.pdf/#page=10): dark live cuticle with partly white setae informs bark-like localized pale hairs.
- [(2018), The sensory equipment of a spider](https://pubmed.ncbi.nlm.nih.gov/29317353/): the scanning-electron microscopy study of a related orb-weaver describes multiple kinds and localized distributions of leg/palp sensory structures. It motivates the sparse longer sensory-bristle variation among shorter setae.
- [University of Kentucky Entomology wolf spider identification](https://entomology.mgcafe.uky.edu/node/1696): brown, black and grey hairy camouflage motivates coarse mixed wolf-spider bristles.

All meshes, pigments, and guide placement are originally generated. References are linked for morphology and coloration only; no third-party photography, mesh, or scanned texture is embedded.