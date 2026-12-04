use super::background::BACKGROUND_LOCI;
use super::*;
use crate::localization::pick;
use guppy_garden::localization::text as tr;

/// Exact conditional probabilities per daughter or son. Ornamental selection
/// parameters have no published transmission frequencies in the source material.
pub fn forecast(dam: Genome, sire: Genome) -> Vec<String> {
    let mut rows = Vec::new();
    let blond_quarters = u32::from(dam.blond.odds(sire.blond)[2]);
    let albino_quarters = u32::from(dam.albino.odds(sire.albino)[2]);
    let lutino_quarters = u32::from(dam.lutino.odds(sire.lutino)[2]);
    if dam.blond.dose() + sire.blond.dose() != 0 || sire.y_maculatus {
        rows.push(per_sex(
            tr("Светлый фон blond"),
            blond_quarters,
            blond_quarters,
            4,
        ));
    }
    if dam.albino.dose() + sire.albino.dose() != 0 {
        rows.push(per_sex(
            tr("Альбинизм"),
            albino_quarters,
            albino_quarters,
            4,
        ));
    }
    if dam.lutino.dose() + sire.lutino.dose() != 0 {
        rows.push(per_sex(
            tr("Генотип лютино l/l"),
            lutino_quarters,
            lutino_quarters,
            4,
        ));
    }
    let grass_sons = u32::from(dam.chromosomes.0.grass) + u32::from(dam.chromosomes.1.grass);
    let grass_daughters = if sire.chromosomes.0.grass {
        2
    } else {
        grass_sons
    };
    if grass_daughters != 0 || dam.asian_blau.dose() + sire.asian_blau.dose() != 0 {
        let odds = dam.asian_blau.odds(sire.asian_blau);
        for (colour, quarters) in GrassColour::ALL.into_iter().zip(odds) {
            let weight = u32::from(quarters);
            if weight == 0 {
                continue;
            }
            if grass_sons < 2 || grass_daughters < 2 {
                rows.push(format!(
                    "Asian Blau {} · {}",
                    colour.genotype(),
                    probability_percent(weight, 4)
                ));
            }
            if grass_daughters != 0 {
                let label = format!("{} · {}", colour.label(), colour.genotype());
                rows.push(per_sex(
                    &label,
                    weight * grass_daughters,
                    weight * grass_sons,
                    8,
                ));
            }
        }
    }
    if sire.y_maculatus {
        rows.push(per_sex(
            tr("Видимое спинное пятно maculatus"),
            0,
            (4 - blond_quarters) * (4 - albino_quarters),
            16,
        ));
        rows.push(
            tr("Все сыновья получают отцовский Y-фактор пятна, в том числе светлые b/b.").into(),
        );
    }
    let rose_sons =
        u32::from(dam.chromosomes.0.rose_half_black) + u32::from(dam.chromosomes.1.rose_half_black);
    let rose_daughters = if sire.chromosomes.0.rose_half_black {
        2
    } else {
        rose_sons
    };
    if rose_daughters != 0 {
        rows.push(per_sex(
            crate::localization::pick(
                "C1 · видимое затемнение от X(Hb)",
                "C1 · visible darkening from X(Hb)",
            ),
            rose_daughters * (4 - albino_quarters),
            rose_sons * (4 - albino_quarters),
            8,
        ));
    }
    if sire.y_silverado_red {
        rows.push(per_sex("C1 · Y(Sr)", 0, 1, 1));
    }
    let maternal_var = u32::from(dam.chromosomes.0.var) + u32::from(dam.chromosomes.1.var);
    let sire_x = u32::from(sire.chromosomes.0.var);
    let sire_y = u32::from(sire.chromosomes.1.var);
    if maternal_var + sire_x + sire_y != 0 {
        let recombinant = VAR_RECOMBINANTS_PER_THOUSAND;
        let var_out_of_2000 = |usual: u32, alternate: u32| {
            let paternal = usual * (1000 - recombinant) + alternate * recombinant;
            2000 - (2 - maternal_var) * (1000 - paternal)
        };
        rows.push(per_sex(
            tr("Пёстрый хвост Var"),
            var_out_of_2000(sire_x, sire_y),
            var_out_of_2000(sire_y, sire_x),
            2000,
        ));
        if sire_x != sire_y {
            rows.push(
                tr("Доли рассчитаны по средней оценке Khoo для Var — около 1,9% рекомбинации у отца.")
                    .into(),
            );
        }
    }
    let maternal_malinka =
        u32::from(dam.chromosomes.0.malinka) + u32::from(dam.chromosomes.1.malinka);
    if maternal_malinka != 0 || sire.chromosomes.0.malinka {
        rows.push(per_sex(tr("Малинка на хвосте"), 0, maternal_malinka, 2));
        let daughters_with_factor = if sire.chromosomes.0.malinka {
            2
        } else {
            maternal_malinka
        };
        rows.push(guppy_garden::localized_format!(
            "Дочери с X-фактором малинки — {}.",
            "Daughters with the X-linked raspberry factor — {}.",
            probability_percent(daughters_with_factor, 2)
        ));
    }
    forecast_background(&mut rows, dam.background, sire.background);
    rows.push(tr("Оттенки покрова, перламутр, ковровый рисунок, получёрная окраска и форма плавников передаются по игровой модели отбора.").into());
    rows
}

fn forecast_background(rows: &mut Vec<String>, dam: Background, sire: Background) {
    let odds = std::array::from_fn(|i| dam.locus(i).zip(sire.locus(i)).map(|(a, b)| a.odds(b)));
    if odds.iter().all(Option::is_none) {
        rows.push(pick(
            "Для прогноза по фону M/G/E/X нужны обе копии хотя бы одного локуса у обоих родителей.",
            "An M/G/E/X forecast requires both copies at one or more loci in both parents.",
        ).into());
        return;
    }

    let complete = match odds {
        [Some(m), Some(g), Some(e), Some(x)] => Some([m, g, e, x]),
        _ => None,
    };
    let heading = match complete {
        Some(_) => {
            tr("Формулы фона M/G/E/X по Сторожеву при независимом расхождении, для обоих полов.")
        }
        None => pick(
            "Полный фон неизвестен. Для обоих полов показаны доли по каждому локусу с двумя записанными копиями у обоих родителей.",
            "The complete background is unknown. Probabilities apply to both sexes and are shown separately for each locus with both copies recorded in both parents.",
        ),
    };
    rows.push(heading.into());
    if odds
        .iter()
        .enumerate()
        .any(|(i, value)| value.is_some() && (dam.has_estimates_at(i) || sire.has_estimates_at(i)))
    {
        rows.push(
            pick(
                "Прогноз использует копии фона, оценённые по внешности.",
                "The forecast uses background copies estimated from appearance.",
            )
            .into(),
        );
    }

    if let Some(complete) = complete {
        forecast_complete_background(rows, complete);
    } else {
        for (locus, odds) in BACKGROUND_LOCI.into_iter().zip(odds) {
            let Some(odds) = odds else { continue };
            let lower = locus.to_ascii_lowercase();
            for ((first, second), weight) in [(locus, locus), (locus, lower), (lower, lower)]
                .into_iter()
                .zip(odds)
            {
                if weight != 0 {
                    rows.push(format!(
                        "{first}{second} — {}",
                        probability_percent(u32::from(weight), 4)
                    ));
                }
            }
        }
    }
}

fn forecast_complete_background(rows: &mut Vec<String>, odds: [[u8; 3]; 4]) {
    // All 3^4 unordered genotype classes. Each locus has four equally
    // likely transmissions, so the complete product always totals 256.
    for code in 0..81 {
        let doses = [27, 9, 3, 1].map(|power| (code / power % 3) as u8);
        let weight = odds
            .into_iter()
            .zip(doses)
            .map(|(locus, dose)| u32::from(locus[usize::from(dose)]))
            .product::<u32>();
        if weight == 0 {
            continue;
        }
        let genotype = Background::known(doses);
        let name = genotype
            .name()
            .unwrap_or(tr("гетерозигота, цвет в таблице не указан"));
        rows.push(format!(
            "{} — {} · {name}",
            genotype.formula(false),
            probability_percent(weight, 256)
        ));
    }
}

fn per_sex(label: &str, daughters: u32, sons: u32, denominator: u32) -> String {
    guppy_garden::localized_format!(
        "{label} · дочери {} · сыновья {}",
        "{label} · daughters {} · sons {}",
        probability_percent(daughters, denominator),
        probability_percent(sons, denominator)
    )
}

/// Localized percentage for a nonzero denominator, with up to six decimal
/// places. This preserves even the smallest four-locus share of 1/256.
pub fn probability_percent(count: u32, denominator: u32) -> String {
    let scaled = u64::from(count) * 100_000_000 / u64::from(denominator);
    let whole = scaled / 1_000_000;
    let part = scaled % 1_000_000;
    if part == 0 {
        return format!("{whole}%");
    }
    let decimals = format!("{part:06}");
    let separator = pick(",", ".");
    format!("{whole}{separator}{}%", decimals.trim_end_matches('0'))
}
