# Mercedes-AMG C43 for PengVIn (Linux)

**PengVIn version by mervan.**
Credit: original mod "Mercedes-AMG C43 → Schafter S" (v1.14) and car by **Kagasaki**.

It replaces the Schafter S (spawn name `schafters`) with a Mercedes-AMG C43. The Windows installer
writes the car into `levels.rpf`; this port gives the game the same data from memory, so **no game
file is changed**. Turn the mod off and the stock car is back.

> **Status:** loads in the game on PengVIn. The look of every part and tuning option is not checked yet.

## Install

1. In PengVIn, open **Mods → Browse → Sources** and add this link:

   ```text
   https://github.com/mervanhasancalik/c43-schafter-s
   ```

2. Install **Mercedes-AMG C43 (Schafter S)** from the list and make sure it is turned on.

That's all: start the game and spawn `schafters`, or find a Schafter S in traffic. The car is
included, so there is nothing else to download, copy or build.

It needs game version 1.0.2.1 with an original `levels.rpf`, and mod interface 1.6 or newer (a
current PengVIn). If you use **Real Car Logos**, read the next section first.

## Using Real Car Logos too

Real Car Logos also changes the Schafter S, and the two versions cannot be mixed. If both are on,
this mod does not load and tells you so in the game. Either turn Real Car Logos off, or move only
its sedan file away. Its other files keep working, but the cars in that file lose their real logos:

```sh
cd ~/.local/share/PengVIn/mods/.pengvin/data/real-car-logos
mv carswap/marques_sedan.carpatch marques_sedan.carpatch.off
```

Move it back to undo this. An update of Real Car Logos may create the file again.

The original author also warns that this car shares lighting data with their FL5 mod: don't use both.

## Problems

The log is `<mods folder>/.pengvin/logs/c43-schafter-s.log`. The mod checks the game version, the car
data and the parts of `levels.rpf` it replaces. If anything is off, it loads nothing.

## Known limits (from the original mod)

- Every Schafter S in the city changes.
- Wheels, steering wheel and screen pictures are the Schafter's.
- Liveries do not show on the sunroof and mirrors. Tuned bonnets show as the standard C43 bonnet, and
  the factory lip spoiler and off-road bumper inserts do not show.
- v1.14's changes to the distant models were not tested in game by the author.

## Other ways to install

**By hand:** download the `.tar.gz` from [Releases](https://github.com/mervanhasancalik/c43-schafter-s/releases),
extract it into `~/.local/share/PengVIn/mods/`, and turn the mod on in the **Mods** tab.

**From source:** needs Rust.

```sh
cargo build --release --locked
mkdir -p ~/.local/share/PengVIn/mods/c43-schafter-s
cp mod.toml icon.svg README.md target/release/libc43_schafter_s.so ~/.local/share/PengVIn/mods/c43-schafter-s/
```

## Credits and licence

- PengVIn version: **mervan**
- Original mod and car: **Kagasaki**. Included unchanged as
  `data/c43-mod.dat`, with the original `README` and third-party notices beside it.
- Base 3D model: Mercedes-Benz C-Class W206 (2022), published on Sketchfab
- Mod interface in `vendor/pengvin-mod`: the PengVIn project

The port's code is GPL-3.0-or-later (see `LICENSE`). **That licence does not cover the car data**: it
belongs to its creators. Fan-made, and not affiliated with Mercedes-Benz, Rockstar Games or PengVIn.
