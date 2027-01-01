# Amor Loci

*Precious places cast in precious metals.*

![The Ridge ring rendered from the Val d’Isère 3MF.](images/val-disere.jpg)

<sub>Val d’Isère, where it all began</sub>

Generate our [Amor Loci](https://amorloci.com) Ridge ring yourself. Choose a place on Earth and turn its terrain into a 3MF file suitable for casting.

## Make a ring

You’ll need [Rust](https://rustup.rs/) 1.85 or later.

```sh
git clone https://github.com/amorloci/amorloci
cd amorloci
cargo run --release -- --lat 45.447671 --lon 6.956567 \
  --zoom 12.516 --rotation 269 --diameter 17.7 --output val-disere.3mf
```

Open `val-disere.3mf` in a 3D viewer or slicer.

- **Latitude and longitude** are the centre of the crop in decimal degrees.
- **Zoom** runs from 2 to 16, including fractions. Each step halves the crop width. At 12.516, the Val d’Isère crop spans about 4.8 km across.
- **Rotation** turns the crop clockwise in degrees. At 0°, east is to the right.
- **Diameter** is the inside opening in millimetres. Measure straight across the inside of a ring that fits.

## From map to mesh

[Sample](src/terrain.rs) a rotated rectangle of Val d’Isère elevations.
[Raise](src/ring.rs) that landscape across a 17.2 × 6 mm face and fade it into the shoulders.
[Pack](src/three_mf.rs) the closed mesh into a millimetre-scale 3MF, with the ring lying flat.

Choose a place with elevation coverage in [Mapterhorn’s Terrarium tiles](https://mapterhorn.com/data-access/). The underlying datasets have their own [licences and attribution](https://mapterhorn.com/attribution/).

Code under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
