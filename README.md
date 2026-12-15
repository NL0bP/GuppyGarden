# Guppy Garden

A Rust/Bevy game about guppy breeding and genetics. Runs in the browser and as a standalone Windows application. In **Line Breeding** you can pair fish from different lines, explore their offspring, and continue breeding from specific sons or daughters.

When you start the game, you see a Berlin aquarium in the **Atlas → Moscow Guppies 2023** section. To work with a saved pair, open **Breeding**.

Documentation on coloration, inheritance, and exchange files is collected in the [selection guide](docs/guppy-colour-genetics.en.md). Original materials can be found through the [local collection index](references/README.md).

**Русская версия: [README.ru.md](README.ru.md)**

## What's New in Build 120

- Drag the four gold points to trace the dorsal fin. Guides can extend beyond the photo. **Fit shape** uses the marked outline to estimate fin shape, height and length.

## What's New in Build 119

- Fixed stretched forehead and front-facing muzzle texture on adult 3D fish. Skin detail now follows the forehead into the chin while preserving the original photo around the gill covers.
- Refined the upper lip and lower-jaw lighting. The updated texture is used in 3D mode and leaves flat portraits unchanged.

## What's New in Build 118

- Choose **Atlas → Edit model** to compare the adult 3D fish with the selected photo or video still. Adjust the head, body, tail, fins, colours and spots in one view.
- **Save model** updates the selected strain and sex in the Atlas and screensaver. Fish already in the nursery keep their genomes. Choose **Original model** and save to undo a saved edit.

## Play in Browser

[Play online on GitHub Pages (English)](https://nl0bp.github.io/GuppyGarden/?lang=en&screensaver=1). Saves are stored in the browser for this address. Links to videos in the Atlas lead to the relevant moment of the original video.

Download a ready local build, unzip the whole folder including the `media` folder, and run **start-local.cmd**. Python 3 is required. To run from the source directory use **play.cmd** after building. Both open the game in the browser at [127.0.0.1:8765](http://127.0.0.1:8765/).

To launch the screensaver directly, add `--screensaver` to the `guppy-garden.exe` command or open the link while the local server is running. In the browser **F11** toggles fullscreen, **Esc** returns to the Atlas. [Screensaver on local server](http://127.0.0.1:8765/?screensaver=1)

The **Help** button or **F1** opens help for the current section. If you're new to breeding, choose **Genetics from Scratch**. Expand the **Hint** next to the selected pair to see the forecast, or click a Mendelian table cell to trace both parental copies' paths. **Esc** returns to the game. Help can be read and printed in a separate tab. [Help in browser](http://127.0.0.1:8765/help.html) · [Text as separate file](docs/Help.en.md)

The "First Steps" video guide shows how to set up an aquarium, get the first litter, and examine fish. The voiced version also shows the "Males Only" and "Females Only" filters. [With Russian voice and subtitles](docs/presentation/media/guppy-garden-quick-start-ru-voice.mp4) · [Only with subtitles](docs/presentation/media/guppy-garden-quick-start-ru.mp4) · [Quick Start — English voice and captions](docs/presentation/media/guppy-garden-quick-start-en-voice.mp4)

How to transfer a whole litter, marked fry, or a single guppy and where to find them after exchange is shown in the "Egg and Fish Exchange" video. [With Russian voice and subtitles](docs/presentation/media/guppy-exchange-ru.mp4) · [Fish and Roe Exchange — English voice and captions](docs/presentation/media/guppy-exchange-en.mp4)

## Getting Started with "Gulf Stream"

1. A new nursery already has a Moscow Blue female and a Pearly Yellow male selected. Click **Cross Pair**. Fry receive alleles from their parents. By default the card shows the adult appearance.
2. Click on a fry's name to inspect. For a favorite daughter, choose **Keep in Pair**, and below the aquarium — **Daughter F1 × Marlboro**. This button uses the selected daughter. If all fry turn out male, get another litter from the original pair.
3. Click **Cross Pair** again. In the **Journal** open a fry from the new litter. Through the mother's card you can trace back to both original founders. In **Families** you can start a parallel branch or add a producer from another line.

A typical game litter contains 18–32 fry. Next to the cross button you can set the count up to 120. **Whole Litter** shows every fish in a grid across the full window width. Move the age slider and mark fry whose coloration you want to track to adult age. **Fullscreen Aquarium** shows the selected litter's fish swimming. Body length, body height, dorsal fin size, and tail fin proportions are inherited via the quantitative game model.

On the **Crossing** screen and in an adult female's card, open **Pre-Birth Observation**. Compare the belly at the start and at a chosen week, then proceed to the recorded litter of that female. In **Experiments**, choose **Where Does Orange Color Come From?**, set two rationes, and trace how spots manifest on the sides of a male.

## Genotype, Phenotype, and Selection

- **Selection → Genotype Editor** lets you choose sex, both `blond` copies, background loci M/G/E/X, and factors on sex chromosomes. The fish next to it shows the resulting phenotype. In the **Body Build and Dorsal Fin** section, both inherited copies of each measurement are available. You can start from an existing fish via **Inspect → Take Genotype as Basis**. The **Create and Put in Pair** button adds a new named founder to the pedigree.
- **Selection → Find and Compare Fish** helps search by visible traits and carrier status, compare two individuals, and pick producers for the show standard. Fin size percentages refer to body length excluding the tail.

---

*This project is a work in progress. Contributions and feedback are welcome.*
