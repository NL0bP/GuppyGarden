# Guppy Garden changelog

[Русская версия](CHANGELOG.ru.md)

## Build 161

- In Sampler mode, hover over the photo and press P to pin the sampled shade without changing the fish’s colours.

## Build 160

- In Sampler mode, hover over the photo to compare swatches and hex codes for the current colour and the shade under the pointer.

## Build 159

- In Sampler mode, open the target list above the photo and select Fin group. Check the fins to colour. The counter shows how many of the five are selected.

## Build 158

- In All fins, select the fins and click Sample from photo. Hold Shift to preview a shade or click the photo to colour the selected fins.

## Build 157

- In All fins, uncheck any fins you want to keep unchanged. The chosen shade applies only to checked fins.

## Build 156

- In Colours, click Restore fin colours to recover the saved colours of the tail and other fins while keeping body and spot edits.

## Build 155

- In Colours, click All fins and choose a shade to colour the tail and all other fins in one step.

## Build 154

- Open Manage palette in the colour menu to remove a pinned shade or replace it with the current colour of the selected region or spot.

## Build 153

- Open Transfer palette in the colour menu to copy your pinned shades or paste space-separated hex codes and select Add colours.

## Build 152

- Pinned colours in the atlas editor now persist between launches with the display settings.

## Build 151

- Click Pin in the atlas editor’s colour menu to keep the current shade in your palette for the session. You can pin up to eight colours.

## Build 150

- The atlas editor’s colour menu keeps the eight most recent shades used during the session. Click a swatch to reuse it on another fish or spot.

## Build 149

- Enter a six-digit hex code with or without # in the atlas editor’s colour menu. Press Enter or Apply to colour the selected region or spot.

## Build 148

- Click a colour code in Colours or Copy colour in Spots to reuse a shade from another part of the fish or a spot.

## Build 147

- In Sampler mode, hold Shift over the photo to preview the colour on the fish. Click to apply it.

## Build 146

- Choose a 1×1, 3×3 or 7×7 pixel sample in the atlas editor’s colour picker. The magnifier outlines the sampled patch.

## Build 145

- In Rays mode, a dot marks rays with adjusted endpoints or bends. Hover over a number in the list to see ray length and angle.

## Build 144

- In Rays mode, use the left and right arrow keys to move between adjacent rays along the fin rim.

## Build 143

- Select a fin ray in the atlas editor and click Focus ray to frame the entire ray, including its bend, in the photo.

## Build 142

- Select a body profile point in the atlas editor and click Focus point to zoom in and centre it in the photo.

## Build 141

- The atlas editor highlights changed spot numbers. Select a number and click Restore spot to recover the saved pattern at that position.

## Build 140

- In Spots, turn on Selected only to temporarily hide the other decorative spots. Hover over a spot number to see its colour and coordinates.

## Build 139

- Select a spot in the atlas editor and click Duplicate. The copy appears beside the original and is selected for editing.

## Build 138

- The atlas editor shows a saved colour swatch next to each edited colour. Click it to restore that part of the fish.

## Build 137

- The atlas editor highlights changed measurements. Hover over a label to see the saved value and double-click to restore it.

## Build 136

- Hold C in the atlas editor to compare the draft with the saved fish without moving the pointer.

## Build 135

- Hold Compare in the atlas editor to see the saved fish at the same angle and scale. Release to return to the draft.

## Build 134

- Select any body profile point on the photo or in the list. Enter its X and Y offsets numerically, or reset that point while keeping the rest of the profile.

## Build 133

- Added 18 body profile points and a bend handle for every fin ray. Body edits blend smoothly, and bends deform both the ray and its membrane. Profiles and bends are saved and inherited using `.fsh` 15 and `.roe` 14. Ctrl+Z undoes a change, and Ctrl+Y or Ctrl+Shift+Z redoes it.

## Build 132

- Added photo zoom, panning, isolated ray editing and an angle control. Guides follow the 3D fin surface, and new rays can be adjusted without snapping the fin shape.

## Build 131

- The appearance editor now lets you move the root and tip of 15 rays on each fin and set a ray's length numerically. New controls are saved and inherited with the fin shape. They use `.fsh` 14 and `.roe` 13; previous file versions remain readable.

## Build 130

- Outline now places landmarks on the subject in 14 gallery photos, including Cobalt Sail. Saved fin shapes no longer displace the photo guides. Six of these tails also have individually traced ray tips.

## Build 129

- Overlay the 3D model on a photo, then adjust the base, tip and length of nine rays per fin. The rays travel with the fin outline through breeding and `.fsh` or `.roe` exchange. Close-ups use the full Blender body mesh. The tail now spans the height of the peduncle.

## Build 128

- Fin guides follow the body profile and sex. Males have a three-dimensional gonopodium with a rounded tip. Females have a fan-shaped anal fin. Tilt adjusts the anal, pectoral and pelvic fins. Shift-drag to move a whole fin. Align fin bases moves traced fins back to the body while keeping their size.

## Build 127

- In Outline, Sample colours picks shades for the head, body and all five fins from the photograph. You can also select a single fin. The sampler magnifies the area under the pointer. Hide guides keeps the photo at the same scale. Traced pectoral and pelvic fins now have curved edges, as does the female anal fin. Large portraits of show fans reveal fine rays and translucent edges.

## Build 126

- The tail and dorsal fin retain their radiating folds and rippled edges as you move the handles. The side view follows the guides for all five fins. Fast drags now register reliably. Custom contours are inherited and travel with .fsh and .roe files. New contours require build 126 or later.

## Build 125

- In Outline mode you can drag all 28 landmarks beyond the photo. Hold a point at the panel edge to keep moving it. The view zooms out as you drag to keep the whole outline visible.

## Build 124

- Example shows the original atlas image for the selected strain and sex on the right. The editable fish stays on the left. Select Outline to show landmarks or Previous photo to return to the image you had open.

## Build 123

- The photo now has 28 landmarks. Use All points to isolate the head and body, tail or an individual fin. Drag to reshape the model. The anal, pectoral and pelvic fins each have a base, two edges and a tip. Paired fins change symmetrically. Outlines are inherited and saved in GGFSH 11 and GGROE 10.

## Build 122

- Templates set the starting proportions. For all 17 measurements and spot radii, type a value or drag past the end of the scale. Edited measurements are inherited and saved in .fsh and .roe files. (GGFSH 10, GGROE 9)

## Build 121

- Free dorsal contours are stored in the genome and inherited. Fish with these contours use GGFSH 9 and GGROE 8. Landmark order no longer blocks fitting or sampling.

## Build 120

- Four gold landmarks trace the dorsal fin for shape fitting. Photo guides can now move beyond the image edges.

## Build 119

- Fixed stretched forehead and muzzle texture on adult 3D guppies. Continuous mapping preserves volume and skin detail from frontal and top views while retaining the original photo's scales around the gill covers.
- Refined the upper lip and lower-jaw lighting. The volume model's texture is kept separate from flat portraits.

## Build 118

- The Atlas now offers Edit model. Compare a fish with a matching photo or video still when available, or open a PNG or JPEG. Mark the outline to fit proportions and sample colours.
- Rotate adult guppies to check their shape from different angles. Wider adjustment ranges cover head dimensions, body width and fin spread. Place up to six individual spots. The “···” menu includes a 3D toggle.
- Save females and males separately for each strain. Edits appear in Atlas cards, aquariums and the screensaver. Select the edited fish for pairing to use it in breeding. Existing nursery fish and their offspring keep their genomes.
- Exchange extended measurements and spots in .fsh 8 and .roe 7 files. Earlier versions remain readable.

## Build 117

- Code review/cleanup: fixed bin test compilation (`Appearance` in `line_tests`), removed unused functions/import and `dead_code` warnings; synced outdated UI/format tests with current code.

## Build 116

- Refactored 3D fish model assembly (`line_motion`): layout/motion calculations and mesh depth sorting extracted into helpers with no behavior change.

## Build 115

- Genotype editor redesign: adult fish sample in a dedicated frame next to the controls, compact allele combo boxes, tightened background loci and sex chromosomes grids.

## Build 114

- Selected clearer video frames showing the full fish for every Dat Guppy sample.

## Build 113

- Enlarged the fish portraits in the current and starting pair cards in Experiments, giving each model more room and making it easier to inspect.

## Build 112

- Long collapsible section headings now wrap within their panels throughout the app. This fixes the clipped Pair pedigree title and applies the same layout in Selection, the Journal, the Atlas, and other windows.

## Build 111

- The live aquarium on Atlas pages now fills the available height in the central area. The rest of the page remains accessible by scrolling.

## Build 110

- Atlas pages now show a live aquarium linked to the selected strain or reference. Articles and pedigrees show their associated models with the recorded sex and age. When the selection changes, the school fades out and back in; click the water to feed brine shrimp. Moscow Collection and Aqua Paradise keep their own aquariums.

## Build 109

- The prepared background fades to black before changing scenes in both fullscreen aquariums. The transition works for manual selection and the timed cycle.
- When a brood or Atlas group changes, its fish fade out and the next set fades in at its aquarium positions. The transition works for manual selection and the timed cycle; repeated requests keep the latest selection.

## Build 108

- Inspection, Selection and the show comparison measure the model from the side with its fins spread. The Inspection card reports the dorsal fin colour and the position of its tip relative to the caudal base.
- Adult show breeders use their class's reference proportions and smooth fin edges. Stock females retain their sex-specific proportions, and stocks with measured Atlas profiles retain their characteristic fin outlines. Offspring express their own inherited traits and changes at birth.
- The Yellow Pearl male's show reference has a rounded fan, a long pale dorsal and a silver-and-lemon palette. [The Atlas photo, the 2007 outline and both builds](docs/visual-review/atlas-108/index.html)
- The dorsal and tail fins open as the fish swims. At a stop, the dorsal settles along the back and the tail narrows and droops. Flexible rays bend farther than stiff rays.

## Build 107

- If saving a `.roe` import fails, the nursery rolls back the import and keeps the preview open. Once saving is available again, confirming the same preview adds the brood once.
- Fish descriptions reflect how the background affects the expressed coat. The comparison view shows body and tail colour swatches alongside their names.
- The forecast shows odds for recorded loci when the complete background is unknown. The Punnett square explains which loci are outside the current view and when the calculation uses estimates based on appearance.
- Selection can rank potential partners by the chance of producing offspring with a requested M/G/E/X formula. Each candidate is paired with the opposite-sex breeder in the current pair.
- The six Atlas founder stocks with estimates now link to the specimens used to infer their background and to Storozhev's final table. Captions identify the specimen's sex and view and indicate whether a female reference is available. [Colour and breeding guide](docs/guppy-colour-genetics.ru.md#оценки-по-оригинальным-образцам)
- The male Wild Double Sword has a shorter, yellow-striped upper lobe and a longer blue lower ray. Its coat has been matched to the side view in OT-162. [Atlas specimen, Builds 106 and 107, and motion review](docs/visual-review/atlas-107/index.html)
- Help lists the `.fsh` and `.roe` versions that carry estimated copies. The local ZIP and GitHub Pages use the same release number. Packaging and deployment check both changelogs and the recent builds listed in the README.

## Build 106

- The `M/G/E/X` background genes affect the intensity of coat colour on the body and fins as guppies mature. [The same coat on two backgrounds](docs/guppy-coat-example.webp)
- Six Atlas stocks have background genotype estimates based on the reference specimens. Asterisks mark individual estimated copies on the fish card. Those marks pass to offspring and are saved in `.fsh` and `.roe` files. [Colour and breeding guide](docs/guppy-colour-genetics.ru.md)
- Added an index to the local collection of 252 source files and a guide to primary research on guppy species, inheritance and colour. [Collection index](references/README.md) · [Research guide](docs/guppy-selection-research.ru.md)

## Build 105

- Restored the black rear flank and caudal peduncle of the Canadian Half Black White male and female. The black ends at the arc where the milky or translucent blue caudal rays begin. [Atlas comparison and swimming footage](docs/visual-review/atlas-105/index.html)

## Build 104

- Rebuilt the curved caudal insertion and rounded the shoulders of broad fins. The Canadian Half Black White male and female have separate outlines measured from ZK-009 and DM-03.
- Matched the male's milky ground colour and the female's translucent blue tissue. The male's dorsal now overlaps the caudal in profile. Three other Atlas males with the same visible overlap received stock-specific adjustments.
- Added body-length-matched comparisons against Build 103, inspection captures and a recording of the Canadian pair swimming. [Visual report](docs/visual-review/atlas-104/README.md)

## Build 103

- Adjusted adult body depth, caudal spread, dorsal height and reach, paired ribbons and localized pigments using the photographs and footage catalogued in the Atlas. Stock and sex affect expression in founders and descendants.
- The Guppy Workshop comparison shows the Purple Dragon male at about eight weeks. The young Purple Dragon and Albino Red Rose stocks develop orange in the caudal fin while the trunk is still pale.
- Added body-length-matched comparisons, source notes, and juvenile, inspection and swimming views for the full stock catalogue. [Visual report](docs/visual-review/atlas-103/README.md)

## Build 102

- Calibrated line appearance against the photo/video samples: deeper scarlet caudals and dorsals on red lines, silver-olive RedLace flank, crimson DumboRedMosaic with the dam's pale spots kept, radial leopard streaks instead of round dots, dark web with light lace on black lace, red body on red albinos, larger dumbo pectoral ears.
- Reproducible catalogue visual audit: an export test rendering every line's portraits (`GUPPY_VISUAL_AUDIT_DIR`), the contact-sheet script `docs/visual-review/audit-sheets.py`, and the audit report.

## Build 101

- Remove marked fry from a brood in the Journal. Birth records, the original Punnett counts, and fish kept for breeding are retained.
- The Journal indicates when a brood lacks birth-change records and explains how to find new and visible variations.

## Build 100

- From game week 7, brood inspection offers All, Males only, and Females only. The arrows and counter follow the selected group.

## Build 99

- Open the fullscreen aquarium from any Atlas section and return to the same section when you exit.
- The web screensaver plays a loop of a small waterfall. Use the **Water sound** checkbox to control it. [Recording by Tom Kaszuba, CC0](https://freesound.org/people/Tom_Kaszuba/sounds/660259/)

## Build 98

- Launch directly into the Atlas screensaver with saved settings by passing `--screensaver` to the desktop app or opening the web app with `?screensaver=1`.

## Build 97

- The screensaver uses a continuous field recording of aquarium bubbles with a smoothed loop boundary. [Recording by CHallSmith, CC0](https://freesound.org/people/CHallSmith/sounds/870769/)

## Build 96

- The aquarium screensaver now plays a loop of bubbles.

## Build 95

- Aligned labels and controls in fullscreen aquariums, shared page pickers, forms, and the main toolbar.

## Build 94

- The fullscreen brood aquarium keeps the current background visible until the next image at the required resolution is ready. This applies to manual and automatic changes.

## Build 93

- The fullscreen Atlas aquarium shows the screensaver settings in the top panel as soon as it opens.

## Build 92

- **Fish in the aquarium** in the Atlas screensaver settings sets the group size from 1 to 120. The default is 24.

## Build 91

- The fullscreen Atlas aquarium cycles through every built-in strain, with 24 fish per tank, then shows every fish from saved broods. Screensaver settings offer males only, females only, and a random mix from the Atlas and nursery.

## Build 90

- Fish gently move their tails and fins during inspection. Use **Pause** and **Resume** to control the motion while keeping the selected viewing angle.

## Build 89

- Female guppies across all lines now show paired pelvic fins beneath the belly. The fins move as fish swim in both Line Breeding and classic aquarium models.

## Build 88

- Choosing a strain in **Atlas → Moscow Guppies · 2023** immediately changes the fish in the aquarium.
- **Fullscreen aquarium** shows the entire catalogue in groups of up to 24, including one fish from the latest brood of each family with offspring. Browse groups in the top panel or start the screensaver there.

## Build 87

- Return from an offspring's inspection to the fish with the recorded change and check the forecast after changing the pair.
- Inspect fry that currently carry two copies of the recorded variant directly from the current pair forecast.
- Compare the current pair forecast with the number of fry that received zero, one, or two copies in the latest eligible brood.
- See the chance that each fry from the current pair will receive zero, one, or two copies of a recorded value.
- See how many copies of a variant each recipient currently carries. Use Two copies only to find breeding candidates that always pass the variant on.
- Open each offspring that received a variant from the transmission summary and see whether the inherited copy changed.
- See the chance of passing on a recorded variant and how many direct offspring received it.
- Compare the same fish before and after a recorded birth change at the same age and scale.
- New broods record changes that occurred at birth and can be filtered by those changes at any age.
- Filter an adult brood by visible heritable variants and see which traits are expressed in the selected fish.
- Fry can inherit a flank spot or a notch on one half of the tail. New exchange files use `GGFSH 3` and `GGROE 3`. A separate desktop preview nursery uses a 50% variation rate and runs without saving or exporting.

## Build 86

- Each fry has a 2% chance of one new heritable change to tail length or dorsal fin shade. These traits stay with the fish after a reload and travel in `.fsh` and `.roe` files.

## Build 85

- **Export fish (.fsh)** is available when inspecting fish born in one of your broods. Received fish and embedded snapshots remain available for inspection.

## Build 84

- The fish inspector shows **Export fish (.fsh)** immediately after **Side view**, above the fish image.
- The `.roe` export dialog has a **Sender name** field. On import, the app reads the sender name from the file.

## Build 83

- **Fish and roe exchange** opens individual guppies from `.fsh` files and broods from `.roe` files. Brood files preserve the nursery owner's name and the source family. Imported guppies open in inspection and remain available in the received fish list.
- Guppy Garden files preserve genomes with exact RGB values. An embedded PNG stays with the fish in the nursery and when it is exported again.
- Original El-Fish files open for preview. `.FSH` shows the saved side view, and `.ROE` shows the author, scale, and sterility flag. The loader identifies files by content and accepts `.fsh`, `.fish`, and `.roe` names.

## Build 82

- The screensaver preloads the next background at the size needed for the current screen and switches only when it is ready. The current background stays visible while it loads. Manual background selection uses the same staged loading.

## Build 81

- Both fullscreen aquariums offer 37 scenes. Pick a backdrop from the toolbar or let the screensaver cycle through the entire catalog.
- Each scene has 14 JPEG sizes. The game picks a crop for the current aquarium and loads it on demand, including from the offline archive. The foreground stays aligned with the selected crop as fish swim behind plants and decorations.

## Build 80

- The male Scarlet Fan has a draped dorsal and a nearly semicircular tail. Each fin gathers at its own insertion. The pleats curve in depth and catch the light as the fish turns. Ruby, burgundy and amber pigment follows the Arowanafishfarm reference.
- Reworked the cobalt, spotted turquoise and amber-striped sails. Local footage and archive photographs informed fin measurements for MS1, MS4, Moscow and Grass stocks, and 13 Zeke’s Guppy lines. The changes also apply to saved fish and their descendants.
- Five Arowanafishfarm stills can be compared with the game’s male fish in the Photo Atlas. [Before and after](docs/visual-review/scarlet-fan.md)

## Build 79

- Fish in the Atlas and aquarium share locally translucent skin and fin membranes. The pale caudal peduncle can reveal a soft internal spine. Pigmented areas, scale highlights and fin rays retain their own density.
- Matched male and female Red Endler (MS1) and Albino Koi Red (MS4) markings to four individual video frames. Revised female colours and tail shapes, Dumbo pectorals, Crown Tail rays and several albino caudal patterns against the other local references.
- Corrected six misplaced Atlas stills and added a light background to portrait cards in the light theme. [Visual comparisons and source notes](docs/visual-review/README.md)

## Build 78

- Offline package instructions now show the build number of the archive.

## Build 77

- Added a Guppy Garden favicon to the local and GitHub Pages builds.

## Build 75

- The collapsed-menu arrow aligns with the page content at every interface scale without reserving a blank row above it.

## Build 74

- The collapse arrow stays inside the expanded header. On narrower screens it moves next to the game title.

## Build 73

- The local edition plays eight Fish Keeping Tips excerpts from the `media` folder in the built-in player.

## Build 72

- Fish Keeping Tips chapter links open from the local browser build. If the browser blocks the new tab, the game shows a link you can open manually.
- Breeding shows the latest brood from the current pair. Broods from other pairs are still available in the Journal.

## Build 71

- Use female and Use male on Atlas cards add the selected fish directly to the current breeding pair and open Breeding.
- The Atlas has a dedicated Fish Keeping Tips section with four fish cards and chapters on growth stages.

## Build 70

- Added Fish Keeping Tips video references to the Atlas for Blue Grass, Full Gold Ribbon, Platinum Swallow and Red Tail Dumbo. Each link points to a chapter and suggests a trait to compare.
- The brood age controls now link to real footage of fry, young and adult guppies.

## Build 68

- The header starts expanded. Select “^” to collapse it or “∨” to expand it again. Expanding the header moves the page content down and keeps its first line visible.

## Build 67

- On wide screens, the “∨” button aligns with the first line of content.

## Build 66

- The “∨” button opens the header. On wide screens the expanded header sits at the top of the window.

## Build 65

- On wide screens, the “^” button is centered inside the expanded header.

## Build 64

- The sliding header is now available on desktop. Move the pointer to the top edge of the window or click “Menu”. Click “^” to hide it.

## Build 63

- On phones and in short windows, the header starts collapsed. Tap Menu to open it. The header slides away after you select a section.

## Build 62

- Atlas, Experiments, Families and Journal use the same collapsed handles as Breeding, with a panel name and an opening arrow.
- Click Guppy Garden in the header to reload the browser page.
- Side panels start collapsed in every section.
- Paging through entries, document pages and slides uses arrow buttons.
- Family portraits fit the available height while leaving room for recent broods below.
- Fry cards in the Journal are balanced across rows and use the full available width.

## Build 61

- Experiments now lists searchable entries on the left and opens the selected experiment in the centre. Preview the starting pair and source, or resume a study with its current pair and recent broods.
- Families shows the selected family’s breeding pair and recent broods. Branching, pedigree and adding breeders are on the right.
- In the Journal, select a family and brood on the left. Fry appear in the centre, with parents, statistics and the Punnett square on the right. All three sections have collapsible panels.
- The Workbench button is now called Breeding.
- The Atlas starts with both panels collapsed. Their edge handles read Atlas sections and Variants.
- The Berlin guppy tank fills the available Atlas viewport. Scroll down for the strain details and footage comparison.

## Build 60

- Hover over either edge handle to slide out the collapsed Atlas panel. Move away to close it. Click the handle to dock the panel on a wide screen.

## Build 59

- The Atlas has two collapsible panels. The left lists sections and the right holds variant selectors, search and paging. On narrow screens, the panels open over the content. The header divider shows the build number.

## Build 58

- The header controls now share a common height and sit along the right edge with even spacing. The build number and history count sit at the right end of the divider. Light and dark themes are available in the ··· menu. The navigation arrows are larger.

## Build 57

- The workbench offers two layouts. Hide both panels for four quick forecast cards. With the panels open, the Punnett square, brood traits and breeding controls sit beneath the parent portraits.

## Build 56

- The workbench opens with its side panels tucked away. Large portraits show the selected parents side by side. Switch to free swimming below the aquarium.

## Build 55

- The breeding workbench brings together the pair aquarium, a forecast calculated from the current genotypes, and a parent card. Select a forecast cell to explain its inheritance.
- The breeding stages and fish card can be hidden independently. On narrow screens they open over the workbench.
- Use the top bar to switch between light and dark themes and set the interface scale from 80 to 200%. Display preferences are saved separately from your fish and broods.

## Build 54

- The new tissue material applies to all lines with a translucent body and offspring that express the trait. Seven profiles received the trait after comparison with atlas footage.
- Saves with the original founder genotypes remain compatible.

## Build 53

- Reworked the translucent skin on Albino Koi Red and Red Endler. Thin tissue transmits more light, internal details show through softly, and the female Red Endler has a clear membrane between the tail rays.

## Build 52

- Increased body translucency on Albino Koi Red and made the female's spine visible through the tail base.

## Build 51

- Albino Koi Red now has a pink, translucent body. Red Endler has a lighter body, with a clear blue tail on the female and brighter red flank markings and orange tail rays on the male.

## Build 50

- Corrected the El Tigre founder profile so its body-depth alleles stay within the valid range.

## Build 49

- Added an expandable pair pedigree check before crossing. It lists shared recorded ancestors, their generation distances, and marks relationships through possible sires as uncertain. Help explains the limits; the game does not calculate an inbreeding coefficient or predict health.

## Build 48

- Right-aligned the **Start a new nursery** button in the main menu. It moves to a new row when space is limited.

## Build 47

- Styled every main menu section as a button with a consistent background. The selected section remains highlighted in blue.

## Build 46

- Added spacing between related groups in the main menu and separated the reset button from navigation.

## Build 45

- All 15 atlas tabs have tips for their own material and controls. Tip links open the corresponding section of the manual.
- Updated tips for breeding, selection and the genotype editor. The Blond experiment changes its tip when the blond line is established. The breeding pair tip explains blond when either parent can pass on b.

## Build 44

- Added C1, Half Black Red Rose × Silverado Red. Select an F2 male to produce F3 or backcross to Red Rose.
- Added the teaching markers X(Hb) and Y(Sr) to the Punnett square and genotype editor. The atlas compares nine filmed F2 males with game models and includes 10 offline clips.

## Build 43

- Added **Weekly Update #10** to the Guppy Workshop atlas, with five chapters and 17 offline video clips.
- Added earlier observations to C7, C10 and C15. The C15 chapter compares the same game F1 male at seven and eleven weeks.

## Build 42

- Added **Who's the sire? · Purple Dragon** from Guppy Workshop Update #11. Both imported females have separate records. Early broods retain two sire hypotheses. A separate controlled pairing models a later brood.
- Added atlas cards for the imported trio, the fish room before vacation and the 40-gallon planted tank, with 16 offline clips.

## Build 41

- Added C7 and C10 from Guppy Workshop Update #13. Compare C7 F2, F3 and the Yellow Tiger backcross. C10 records its C7 sire and offers pair presets for blue sheen or body markings.
- Added C7 and C10 atlas comparisons, including possible Blue Caps, and 15 offline clips.

## Build 40

- Added three Guppy Workshop Update #14 experiments. C11 covers two Vienna backcrosses. C16 builds the three-way pedigree through C7. C15 compares F2 with both backcrosses.
- Added Vienna Roundtail, Yellow Saddleback and El Tigre to the atlas, alongside still comparisons and 14 offline clips.

## Build 39

- Added Ivory Purple Mosaic × Blue Metal Snakeskin to Atlas → Guppy Workshop, with two playable founder stocks, an F1 male comparison and eight offline clips.
- Added a breeding lesson with the original pair, both backcrosses and an F2 pair.

## Build 38

- Added Guppy Workshop Update #12 to the atlas. It covers Purple Dragon dorsal fin colour, Albino Red Rose fry at five weeks and Silverado selection at 15:22. Includes four playable stocks and ten offline clips.
- Added **Cross 12 · Silverado selection** with pair presets for F2 and a backcross.

## Build 37

- Added **Dumbo outcross · from F1 to F2**, based on the Austin Guppies report. Cross two stock lines, select an F1 sibling pair, and compare their offspring with the first generation. The lesson includes the breeder’s observations and six offline clips.

## Build 36

- Added a fullscreen aquarium for the selected line in **Atlas → Moscow Guppies · 2023**, plus a screensaver that cycles through all 17 lines. Set separate intervals for fish and background changes, and enable compressor sound.
- Updated the help with instructions for fullscreen viewing and screensaver controls.

## Build 35

- Fixed horizontal rotation in the inspection card: the fish now turns in the direction of mouse movement.

## Build 34

- The help now explains the 180° inspection button, how fish pass when their paths meet at the same depth, and the limits of the published WGCV-2024 results.

## Build 33

- Atlas → Magazines and shows → Competitions now includes the WGCV-2024 overall standings, placings in the 26 classes shown in the video, and fish clips. Names and results follow the Moscow Guppies report captions. The offline package contains 75 eight-second clips in 720p with original captions and sound. The report does not name the class 28 winner and marks both class 29 clips first place.

## Build 32

- Added a Turn 180° button to fish inspection. It quickly shows the opposite horizontal direction. Drag the fish to inspect it from other angles.

## Build 31

- Corrected the male belly profile so its smooth outline continues to the head without a dip.
- In the fullscreen aquarium, fish anticipate a close approach and turn aside when swimming at the same depth. Fish at different depths may overlap in the 2D projection.

## Build 30

- The build number appears below the navigation arrows and matches the ZIP archive number.

## Build 29

- The game now opens on Atlas → Moscow Guppies · 2023 with the Berlin guppy tank.

## Build 28

- The video catalogues in the atlas show a reference frame alongside the in-game model. The Fish UA charts show a close-up of the selected fish. Use the timestamp to play the full excerpt offline.

## Build 27

- Atlas portraits use a common scale. Male Endlers and Red Endlers are smaller in the atlas and the aquarium. Males have a smoothly rounded back toward the head.

## Build 26

- Scarlet Fan guppies now have a wider, rounded tail. The dorsal fin fans out from its base and curls back over the spine.

## Build 25

- Drag a fish in its inspection card to see it from either side, the front, the rear, above or below. Select Side view to reset the angle.

## Build 24

- Added Previous and Next controls with a position counter to atlas entries, photos, journals, selection results, Punnett squares and help topics. Fish inspection also lets you browse siblings or move through matching selection results.

## Build 23

- Fixed rectangular dark patches when guppies swim behind plants or driftwood.

## Build 22

- Fixed Windows startup through `start-local.cmd`. The launcher finds the game folder automatically, including paths with spaces. Packaging now writes Windows CRLF line endings.

## Build 21

- Read all eight bulletins and show reports page by page, even when the browser PDF viewer is disabled. Each publication includes its original PDF for download.

## Build 20

- The local server supports seeking in clips and loading PDF pages on demand through HTTP byte ranges.

## Build 19

- Timestamps in the atlas, pedigrees and experiments open 304 local clips with original audio. Closing the player returns to the selected card.
- The offline reading collection includes two club bulletins, six IFGA show reports and bilingual notes on breeding and shows.

## Build 18

- Atlas → Main strains · Fish UA includes 70 captions from 11 strain charts and six scenes from the planted tank. Switch between female and male portraits, open the corresponding video frame, or use the fish for breeding.
- Added 25 modelled forms, including American Blue Grass, halfmoon mosaics and the spotted male nicknamed Strawberry. The tank notes identify the comparison fish shown in the video insets.

## Build 17

- The atlas now includes the 2023 Zeke’s Guppy catalogue. Its 159 entries span 19 groups and link to 126 new breeding strains and 32 existing strains. Search by video caption or stock name, or open the timestamp for a specimen.
- Crowntail guppies have shorter webbing between the extended caudal rays. Their offspring can inherit this trait in the simulation.

## Build 16

- The Russian / English switch now sits immediately to the left of the history arrows in the main header. The app remembers the choice for the next launch.

- Atlas → Aqua Paradise can replay ten seconds of movement reconstructed from the four fish in the clip. Clicking the water returns the fish to free swimming and feeding.
- The tail fan trails the body on turns. The pectoral fins open on the power stroke and feather on recovery. The dorsal responds to turning, while the female anal fin and the male gonopodium move about their attachments beneath the belly.

## Build 15

- Added the Dat Guppy collection to the atlas. Entries MS1–MS59 open breeding pairs and link to their respective shots. MS65 links to the mixed group in a planted aquarium.
- Added 51 game stocks. Red Endler males express a red flank stripe, and see-through strains let the aquarium show through the body. Both traits can be inherited and used in selection.
- Compare standard and ribbon fins under MS13, or standard and short bodies under MS47. MS15 and MS30 share the Full Gold Ribbon stock.

## Build 14

- Added the Ariyan Aquatic World chart to the atlas. All 23 fish appear in chart order with their French captions and descriptions in English and Russian.
- Added 12 breeding stocks, including Golden Double Sword, Flame Cobra and both violet neon varieties. The other 11 entries open existing stocks with a matching appearance.

## Build 13

- The Yagami’s Top 5 is in the atlas, with a timestamp for each fish. Dragon Head and Vienna Emerald are new breeding stocks. The other cards link to existing stocks.
- Vienna Emerald carries a secondary orange pigment on its tail that can pass to its offspring.

## Build 12

- Two illustrated Shorts charts cover ten mosaics and twenty labelled guppies. Nineteen stocks are new. Shared entries use the same breeding stock.
- Ribbon guppies have elongated lower fins. Swallow guppies have projecting tail rays. Albino Mosaic keeps a warm pattern. Offspring express the inherited traits.
- Magazines and shows contains four readings, three competitions and a side-by-side inspection of the current pair with tail measurements.

## Build 11

- The Moscow Guppies · 2023 atlas collection covers all 17 strains in the film. Each entry links to its close-up and offers a breeding pair. Nine stocks are new and eight reuse existing entries.
- A tank of 24 Berlin guppies recreates the wide shot at 2:20. Some fish favour the surface, while others cruise deeper or change levels. Click the water to release brine shrimp.

## Build 10

- Open **Atlas → Aqua Paradise** to watch four guppies together. Golden Lace, Orange Snakeskin and Iridescent Blue join the breeding collection. Snow White represents the platinum-white fish in the clip. All four are available for breeding.
- A turning fish cups its tail and lets the free edge follow the body before opening it again. The pectoral fins keep sculling through braking and hovering.

- Cobalt Sail now has a pale blue caudal membrane with a broad indigo margin and fine, broken lines along the rays.
- Shortfin Tangerine now has an orange body and a lighter golden belly. Each inherited body-colour copy contributes to the result, including in offspring from existing saves.
- Refined the elongated markings on Spotted Turquoise, the light and shadow along Scarlet Fan fin folds, and the dark rays on the pale Amber Dorsal Zebra tail.

## Build 9

- Blue Grass now has an olive-bronze flank stripe, a silver belly and fine dark strokes along the rays of its translucent tail. Red Grass has a copper pattern that fades toward the margin. Smooth Blue shows visible rays without flecks. Females show softer markings.
- Rounded the corners of triangular Grass tails and swept the dorsal fin back. These changes appear on parents and offspring, including fish in existing saves.
- Refined cobra reticulation, mosaic spot size, Blue Eagle tail markings, pale bellies, and the fins of white fish and blue albinos using frames from the atlas videos. Fixed a blue-channel overflow on the brightest Moscow Filigree scales.

## Build 8

- Added **Experiments → Blue Grass breeding** based on the Moscow Guppies video. Three preset crosses show how to produce an all-blue F1 and see all three colors return in F2.
- Added Red Grass, Blue Grass, and Smooth Blue with inherited **Asian Blau** copies and the **Gra** factor. Color changes the pattern on the tail and dorsal fin. Body and fin proportions are inherited separately.
- The Punnett grid compares the forecast with observed broods. Grass forms are available in the genotype editor and the selection filter. Added breeding steps and selection tips to the help.

## Build 7

- Added **Start a new nursery** to the top menu. After confirmation, the game clears progress across all aquariums, resets screensaver settings and screen history, and opens the starting Gulf Stream pair in the selected language.

## Build 6

- Moved the **Blond experiment** to **Experiments → Blond experiment**. It uses the shared top navigation and has an **All experiments** button to return to the catalogue.
- Renamed the imported family to **Family from the blond experiment**. Saves from older builds also display the new name for that family.
- Added **Classic aquarium** to the experiment catalogue for players with an original prototype save.
- Moved Bevy startup, screen routing, navigation history, and teaching aquariums into dedicated modules. Breeding studies and lessons now share one catalogue.
- Updated the help and presentation in both languages to show where to find the blond experiment. The help also describes the updated family import.

## Build 5

- Added **←** and **→** at the upper right to move through the screens visited during the current session, including fish profiles, Atlas tabs, and help chapters. In the fullscreen aquarium, the arrows appear with the toolbar at the top edge.
- Renamed the tab to **8 guppy strains**. **Video excerpt** links open the source at the displayed timestamp. Help credits the DANIO channel for both video collections.
- Added contextual tips on choosing breeders, regional strain names, albinism, hybrid ancestry, and the stages of the blond experiment. **Read more in Help** opens the matching section.

## Build 4

- Added searchable European, Russian, and Asian names for 16 guppy varieties to the Atlas. For example, «Испанцы», HB Red Mosaic, and HB Old Fashion all lead to the same entry.
- Added 13 playable strains and reused three existing ones. Each entry lets players compare the female and male and select a breeder.
- Added Lutino to the genotype editor and Mendel table. The calculation uses the L and l alleles.
- Added new body and fin patterns and animated the large pectoral fins of Dumbo guppies.

## Build 3

- Added **Popular guppies** with Endler’s guppy, Tuxedo Koi, Blue Cobra, Clove guppy, Red Cobra, Golden Cobra, and White Albino.
- Fish profiles now show hybrid ancestry for offspring of Endler’s and common guppies.
- Added recessive albinism to the genotype editor and Mendel table. In the game model, fish with two copies of a have red eyes.

## Build 2

- Added eight strains from video references. The collection includes Red Blond, Green Cobra, Blue Sapphire, Blue Scissortail, Snow White, Black, White Ghost, and Red Coral.
- Each strain has female and male portraits, a link to the relevant video excerpt, and a way to add a breeder to the current pair.

## Build 1

- Packaged the first numbered build for local play in a web browser.
- Included breeding, family branches, a pedigree journal, and a Mendel table that compares predictions with observed results.
- Included a genotype editor, breeder selection by appearance and inherited traits, a photo atlas, and comparison with 13 show-standard tail shapes.
- Included brood inspection for up to 120 fish, pre-birth observation, birth animation, and fry growth stages.
- The fullscreen aquarium features swimming at different depths, click-to-feed brine shrimp, and a screensaver with separate intervals for changing backgrounds and broods. The browser screensaver also has air pump audio.
- Included the blond experiment for identifying a carrier through its offspring and a diet experiment on orange spots.
- Included Russian and English interfaces, tips, help, and a teaching presentation.
