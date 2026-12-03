use super::*;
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
    let grass_daughters = if sire.chromosomes.0.grass { 2 } else { grass_sons };
    if grass_daughters != 0 || dam.asian_blau.dose() + sire.asian_blau.dose() != 0 {
        let odds = dam.asian_blau.odds(sire.asian_blau);
        for (colour, quarters) in GrassColour::ALL.into_iter().zip(odds) {
            let weight = u32::from(quarters);
            if weight == 0 {
                continue;
            }
            if grass_sons < 2 || grass_daughters < 2 {
                rows.push(format!("Asian Blau {} · {}", colour.genotype(), percent(weight, 4)));
            }
            if grass_daughters != 0 {
                let label = format!("{} · {}", colour.label(), colour.genotype());
                rows.push(per_sex(&label, weight * grass_daughters, weight * grass_sons, 8));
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
    let rose_sons = u32::from(dam.chromosomes.0.rose_half_black) + u32::from(dam.chromosomes.1.rose_half_black);
    let rose_daughters = if sire.chromosomes.0.rose_half_black { 2 } else { rose_sons };
    if rose_daughters != 0 {
        rows.push(per_sex(
            crate::localization::pick("C1 · видимое затемнение от X(Hb)", "C1 · visible darkening from X(Hb)"),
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
            percent(daughters_with_factor, 2)
        ));
    }
    if let (Some(a), Some(b)) = (dam.background.loci(), sire.background.loci()) {
        rows.push(
            tr("Формулы фона M/G/E/X по Сторожеву при независимом расхождении, для обоих полов.")
                .into(),
        );
        if dam.has_estimated_background() || sire.has_estimated_background() {
            rows.push(crate::localization::pick(
                "Прогноз использует копии фона, оценённые по внешности.",
                "The forecast uses background copies estimated from appearance.",
            ).into());
        }
        let odds: [[u8; 3]; 4] = std::array::from_fn(|i| a[i].odds(b[i]));
        // All 3^4 unordered genotype classes. Each locus has four equally
        // likely transmissions, so the complete product always totals 256.
        for code in 0..81 {
            let doses = [27, 9, 3, 1].map(|power| (code / power % 3) as u8);
            let mut weight = 1;
            for (i, dose) in doses.iter().enumerate() {
                weight *= u32::from(odds[i][usize::from(*dose)]);
            }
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
                percent(weight, 256)
            ));
        }
    }
    rows.push(tr("Оттенки покрова, перламутр, ковровый рисунок, получёрная окраска и форма плавников передаются по игровой модели отбора.").into());
    rows
}

fn per_sex(label: &str, daughters: u32, sons: u32, denominator: u32) -> String {
    guppy_garden::localized_format!(
        "{label} · дочери {} · сыновья {}",
        "{label} · daughters {} · sons {}",
        percent(daughters, denominator),
        percent(sons, denominator)
    )
}

/// Denominators here are 2, 4, 256 and 2000. Six decimals represent every
/// percentage exactly, including 1/256 = 0.390625%.
fn percent(count: u32, denominator: u32) -> String {
    let scaled = u64::from(count) * 100_000_000 / u64::from(denominator);
    let whole = scaled / 1_000_000;
    let part = scaled % 1_000_000;
    if part == 0 {
        return format!("{whole}%");
    }
    let decimals = format!("{part:06}");
    format!("{whole},{}%", decimals.trim_end_matches('0'))
}
