use super::{BreedingRoom, Litter, MACULATUS, MALINKA, Parentage, Sex, Study, Ui, VAR, tr};
use guppy_garden::{breeding_room::Specimen, lineage::GrassColour, localized_format};

fn out_of(marked: usize, total: usize) -> String {
    if total == 0 {
        localized_format!(
            "рыб этого пола в выводке нет",
            "no fish of this sex in the brood"
        )
    } else {
        localized_format!("{marked} из {total}", "{marked} of {total}")
    }
}

pub(super) fn brood(
    ui: &mut Ui,
    book: &BreedingRoom,
    litter: &Litter,
) {
    let offspring = litter.ids().map(|id| (id, book.fish(id).unwrap()));
    let daughters = offspring.clone().filter(|(_, fish)| fish.sex == Sex::Dam).count();
    let sons = usize::from(litter.count) - daughters;
    let marker = match book.families[litter.family].study {
        Study::BlueGrass => {
            let mut counts = [0; GrassColour::ALL.len()];
            for (_, fish) in offspring {
                if let Some(colour) = fish.genome.grass_colour() {
                    counts[colour as usize] += 1;
                }
            }
            let [red, blue, smooth] = counts;
            ui.label(localized_format!(
                "Красная трава RR — {red} · Голубая трава Rr — {blue} · Гладкая синяя rr — {smooth}.",
                "Red Grass RR — {red} · Blue Grass Rr — {blue} · Smooth Blue rr — {smooth}."
            ));
            let other = usize::from(litter.count) - counts.iter().sum::<usize>();
            if other != 0 {
                ui.label(localized_format!("Рыбы без фактора Gra — {other}.", "Fish without Gra — {other}."));
            }
            ui.label(tr("Для отбора Голубой травы сравните равномерность крапа, длину корпуса, раскрытие и прочность хвоста у взрослых рыб."));
            "Asian Blau (R/r)"
        }
        Study::RedSpots => {
            let mut daughters_with_factor = 0;
            let mut spotted_sons = 0;
            let mut first_daughter = None;
            for (id, fish) in offspring {
                match fish.sex {
                    Sex::Dam if fish.genome.genotype().malinka.contains(&true) => {
                        daughters_with_factor += 1;
                        first_daughter.get_or_insert(id);
                    }
                    Sex::Sire if fish.look().ornaments & MALINKA != 0 => spotted_sons += 1,
                    _ => {}
                }
            }
            let inherited = out_of(daughters_with_factor, daughters);
            let visible = out_of(spotted_sons, sons);
            ui.label(localized_format!(
                "Дочери с X-фактором малинки — {inherited}. Сыновья с малиновыми точками на хвосте — {visible}.",
                "Daughters with the raspberry factor on X — {inherited}. Sons with visible raspberry spots on their tails — {visible}."
            ));
            if let Some(id) = first_daughter {
                let name = book.name(id);
                ui.label(localized_format!(
                    "«{name}» получила X с малинкой. У самки этот рисунок не проявляется. Откройте её генотип и проверьте, одна у неё такая X или две. Если оставить её в паре, сын получит X от неё, а Y от отца.",
                    "“{name}” inherited an X with the raspberry factor. Females carry it without showing the spots. Open her genotype to see whether one or both of her X chromosomes carry it. If you keep her in the pair, each son will receive his X from her and his Y from his father."
                ));
            } else {
                ui.label(localized_format!(
                    "Чтобы передать малинку через дочь, подберите самца с малиновыми точками. Свою X он передаст каждой дочери. Когда дочь станет матерью, её сыновья смогут получить от неё эту X.",
                    "To pass raspberry through a daughter, choose a male with raspberry spots. He gives his X to every daughter. When a daughter has a brood of her own, her sons can inherit that X from her."
                ));
            }
            tr("Малинка на X-хромосоме")
        }
        Study::DorsalSpot => {
            let mut visible = 0;
            let mut masked = 0;
            for (_, fish) in offspring {
                if fish.sex == Sex::Sire && fish.genome.genotype().maculatus {
                    if fish.look().ornaments & MACULATUS != 0 {
                        visible += 1;
                    } else {
                        masked += 1;
                    }
                }
            }
            let inherited = out_of(visible + masked, sons);
            ui.label(localized_format!(
                "Сыновья с Y-фактором maculatus — {inherited}. Среди них с видимым пятном — {visible}, со скрытым из-за фона b/b — {masked}.",
                "Sons with the maculatus factor on Y — {inherited}. Visible spot — {visible}. Spot masked by b/b — {masked}."
            ));
            ui.label(localized_format!(
                "Самец с этим Y передаст его каждому сыну, даже если его собственное пятно скрыто. Для следующего скрещивания можно выбрать такого самца и самку +/+ по blond. От неё каждый сын получит +, и пятно проявится.",
                "A male with this Y passes it to every son, even if his own spot is hidden. Pair him with a female that is +/+ for blond. Every son will get + from her and show the spot."
            ));
            tr("Пятно maculatus на Y и blond")
        }
        Study::VarTail => {
            let mut patterned = [0; 2];
            for (_, fish) in offspring {
                if fish.look().ornaments & VAR != 0 {
                    patterned[fish.sex.slot()] += 1;
                }
            }
            let females = out_of(patterned[Sex::Dam.slot()], daughters);
            let males = out_of(patterned[Sex::Sire.slot()], sons);
            ui.label(localized_format!(
                "Дочери с пёстрым хвостом — {females}. Сыновья с пёстрым хвостом — {males}.",
                "Daughters with variegated tails — {females}. Sons with variegated tails — {males}."
            ));
            ui.label(localized_format!(
                "Одной копии Var достаточно для пёстрого хвоста у рыбы любого пола. Откройте генотип пёстрого самца. Если Var только на его X, признак от отца чаще получают дочери. Если только на Y — сыновья.",
                "One copy of Var gives a fish of either sex a variegated tail. Open a patterned male’s genotype. If he has Var only on X, his daughters usually inherit it from him. If it is only on Y, his sons usually inherit it from him."
            ));
            tr("Пёстрый хвост Var")
        }
        _ => {
            let mut counts = [0; 3];
            for (_, fish) in offspring {
                counts[fish.genome.blond_locus().dose()] += 1;
            }
            let [clear, carriers, blond] = counts;
            ui.label(localized_format!(
                "Всего рыб — {}. Скрытые носители (+/b) — {carriers}. Со светлым фоном blond (b/b) — {blond}. Без копии b (+/+) — {clear}.",
                "Total fish — {}. Hidden carriers (+/b) — {carriers}. With a blond background (b/b) — {blond}. With no copy of b (+/+) — {clear}.",
                litter.count
            ));
            tr("Светлый фон blond")
        }
    };
    ui.label(match litter.father {
        Parentage::Known(_) => localized_format!(
            "В «Таблице для выводка» выберите «{marker}» и сравните эти числа с прогнозом для родителей этого выводка.",
            "In Brood table, select “{marker}” to compare these counts with the prediction for this brood’s parents."
        ),
        Parentage::Candidates(_) => localized_format!(
            "В «Таблице для выводка» выберите «{marker}». Там есть отдельный прогноз для каждого из двух возможных отцов.",
            "In Brood table, select “{marker}” to see a separate prediction for each of the two possible fathers."
        ),
        Parentage::Unrecorded => localized_format!(
            "В «Таблице для выводка» выберите «{marker}», чтобы увидеть фактические группы мальков. Для этой записи генотип отца неизвестен, поэтому прогноз по паре недоступен.",
            "In Brood table, select “{marker}” to see the observed groups of fry. The father’s genotype is unknown, so a prediction for the pair is unavailable."
        ),
    });
}

pub(super) fn raspberry_inheritance(ui: &mut Ui, fish: Specimen) {
    let copies = fish.genome.genotype().malinka;
    let reading = match (fish.sex, copies) {
        (Sex::Dam, [true, true]) => localized_format!(
            "У самки фактор малинки на обеих X-хромосомах. Каждая дочь и каждый сын получат от неё X с малинкой. Малиновые точки на хвосте появятся у всех сыновей.",
            "This female carries raspberry on both of her X chromosomes. Every daughter and every son will get an X with raspberry from her. All of her sons will show raspberry spots."
        ),
        (Sex::Dam, [true, false] | [false, true]) => localized_format!(
            "У самки фактор малинки на одной из двух X-хромосом. У каждой дочери и каждого сына шанс получить от неё эту X равен 50%. У сына, получившего её, появятся малиновые точки на хвосте.",
            "This female carries raspberry on one of her two X chromosomes. Each daughter and each son has a 50% chance of getting that X from her. A son who inherits it will show raspberry spots on his tail."
        ),
        (Sex::Sire, [true, _]) => localized_format!(
            "У самца малиновые точки связаны с его X-хромосомой. Эту X он передаёт каждой дочери. Сын получает от отца Y, а свою X — от матери.",
            "This male’s raspberry spots come from his X chromosome. He passes that X to every daughter. A son gets his Y from his father and his X from his mother."
        ),
        _ => return,
    };
    ui.label(reading);
}
