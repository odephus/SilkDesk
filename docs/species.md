# Species field guide / Tür rehberi

SilkDesk is a stylised simulation inspired by real spiders, not a biological experiment or a numeric IQ ranking. Real spider cognition is specialised, and the behavior is modelled at a much larger screen scale so the companion remains visible. All three spiders are original 3D models authored in Blender and drawn by our Rust renderer; webs are dynamically simulated. No research photos are incorporated.

## Darwin's bark spider — *Caerostris darwini*

Madagascar's orb-weaver builds extraordinarily large suspended orb webs across rivers. Its strong silk and bridge-first web-building strategy are especially distinctive. The adult female's irregular contour and dark cuticle with pale setae help it blend with bark. In SilkDesk, it is the silk specialist: methodical construction, cautious monitoring and a comparatively sedentary web-focused routine.

Sources:
- [Kuntner & Agnarsson (2010), taxonomic description](https://www.americanarachnology.org/journal-joa/joa-all-volumes/detail/article/download/arac-38-02-346.pdf/)
- [Gregorič et al. (2011), river-bridging web construction](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0026847)

## Bold jumping spider — *Phidippus audax* (Salticidae)

A compact, often black, hairy visual hunter with conspicuous principal eyes. The principal eyes resolve detail, while the other eyes help detect changes around it. It stops, orients and makes targeted leaps rather than waiting in a prey-catching orb. Silk is still useful for safety lines and retreats. In SilkDesk it is the inquisitive, visually oriented cursor-stalker with pounces and short pauses; it does not build the orb web.

Sources:
- [Menda et al. (2014), visual perception in a jumping spider](https://pubmed.ncbi.nlm.nih.gov/25308077/)
- [Katy et al. (2012), looming-stimulus response in P. audax](https://pmc.ncbi.nlm.nih.gov/articles/PMC3497142/)
- [Penn State Extension, bold jumper identification](https://extension.psu.edu/bold-jumper-spider)

## Wolf spider — Lycosidae-inspired original

A terrestrial hunting spider rather than an orb specialist; our original brown, striped field-spider appearance is a family-inspired interpretation, not a particular identified species. It patrols, rapidly retreats from startling movement, and hunts by walking and short lunges.

Visual cursor interactions only animate the spider. The separate, optional bare-desktop cursor play requires explicit consent every session, is disabled by default and never injects clicks, intercepts keystrokes or records desktop content. SilkDesk observes pointer position locally and registers a single user-requested menu hotkey.

## Silk mechanics

The desktop simulation uses a tension-only elastic strand network; stiffer radial/frame silk and more compliant capture threads carry distinct loads. Shared junctions transmit motion, while drag dissipates vibration. The material constants are scaled artistic approximations, not measured biological units.

- [Sensenig et al. (2012), radial silk absorbs prey kinetic energy](https://pubmed.ncbi.nlm.nih.gov/22431738/)
- [Mortimer et al. (2016), dynamic web model, prestress and air damping](https://pmc.ncbi.nlm.nih.gov/articles/PMC5046944/)
- [Mortimer et al. (2018), vibration propagation and attenuation](https://pmc.ncbi.nlm.nih.gov/articles/PMC5978847/)
