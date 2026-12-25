# SilkDesk spider artwork — provenance and material notes

These three assets are original procedural sculptures. No photograph, third-party mesh, texture image, scan, or model was imported or embedded. The referenced publications and identification guides informed anatomical proportions, markings and coloration only. They are not included with the assets. The result is an artistic interpretation, not a taxonomically exact specimen render.

## Biological references

- Kuntner & Agnarsson (2010), *Web gigantism in Darwin's bark spider, a new species from Madagascar*, Journal of Arachnology 38:346–356. [Original description, figures and live female coloration](https://www.americanarachnology.org/journal-joa/joa-all-volumes/detail/article/download/arac-38-02-346.pdf/). The live black cuticle, partly white setae and unusual flattened tibiae inform the bark-patterned female.
- University of California IPM, [Spiders](https://ipm.ucanr.edu/home-and-landscape/spiders/); University of Florida IFAS, [wolf spider identification](https://entnemdept.ufl.edu/projex/gallery/dl/Beneficial_Arthropods_Predators/text/wolf_spiders.htm). A family-level lycosid model uses brown/gray/tan camouflage, longitudinal markings and the characteristic three-row eyes.
- G. B. Edwards, [*Revision of the Jumping Spiders of the Genus Phidippus*](https://thefsca.org/wp-content/uploads/2025/01/occasional-papers-vol-11.pdf), Florida State Collection of Arthropods. Penn State Extension, [Bold Jumper Spider](https://extension.psu.edu/bold-jumper-spider). The pale abdomen marks and strongly enlarged frontal eyes are inspired by adult P. audax.
- Townsend & Felgenhauer (1999), [Ultrastructure of cuticular scales of lynx and jumping spiders](https://pubmed.ncbi.nlm.nih.gov/29852725/). The procedural pigment patterns and fine flattened-scale-inspired relief approximate the microscopic setal structure.
- Ingram et al. (2011), [Structural origin of green iridescence on the chelicerae of P. johnsoni](https://pubmed.ncbi.nlm.nih.gov/20696270/). This study of a related species informs artistic green-blue metallic shading on the P. audax-inspired model. It is not a measured spectral simulation.

## Runtime and edited model material

The original sRGB vertex pigments bake dark cuticle, localized pale markings, stochastic scale variation and eye/jaw tones in the SDM1 interchange model. The editable .blend additionally uses physically modelled tapered setae, local-coordinate anisotropic noise for surface relief and roughness, and distinct glossy eye materials; the jumping model has a separate metallic cheliceral material. GLB preserves the baked vertex pigments, rig and material partition; Blender's procedural shader nodes are not claimed to export as image texture maps.

Regenerate locally with Blender 5.3:
- blender --background --factory-startup --python tools/build_darwin.py
- blender --background --factory-startup --python tools/build_species.py
