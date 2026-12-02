use super::*;
use guppy_garden::breeding_room::Specimen;
use guppy_garden::lineage::{BLUE_CAP, CARPET, MOSAIC, TIGER_BANDS};
use guppy_garden::localization::text as tr;

impl LineSession {
    fn founder_pair(&self, dam: Strain, sire: Strain) -> Option<[FishId; 2]> {
        Some([
            self.book.founders(Origin::Stock(dam), Sex::Dam)?,
            self.book.founders(Origin::Stock(sire), Sex::Sire)?,
        ])
    }

    fn study_starting_pair(&self, study: Study) -> Option<[FishId; 2]> {
        self.book
            .families
            .iter()
            .find(|family| family.study == study && family.branch_of.is_none())
            .map(|family| family.starting_pair)
    }

    fn child(&self, pair: [FishId; 2], sex: Sex, blond_only: bool) -> Option<FishId> {
        self.offspring_matching(
            sex,
            |brood| {
                brood.dam == pair[0]
                    && brood.father == Parentage::Known(pair[1])
                    && self.book.families[brood.family].study == self.book.family().study
            },
            |fish| !blond_only || fish.look().blond,
        )
    }

    fn offspring_matching(
        &self,
        sex: Sex,
        brood_matches: impl Fn(&Litter) -> bool,
        specimen_matches: impl Fn(Specimen) -> bool,
    ) -> Option<FishId> {
        let fish_matches = |id| {
            self.book
                .fish(id)
                .is_some_and(|fish| fish.sex == sex && specimen_matches(fish))
        };
        let selected = self.book.family().pair[sex.slot()];
        if fish_matches(selected) && self.book.birth(selected).is_some_and(&brood_matches) {
            return Some(selected);
        }
        self.book
            .broods
            .iter()
            .rev()
            .filter(|b| brood_matches(b))
            .find_map(|b| b.remaining_ids().find(|&id| fish_matches(id)))
    }

    fn make_pair(&mut self, pair: [FishId; 2]) {
        let result = self
            .book
            .select(pair[0])
            .and_then(|_| self.book.select(pair[1]));
        self.book.set_pair();
        if self.update(result) {
            self.birth_player.stop();
            self.feedback = guppy_garden::localized_format!(
                "Выбрана пара · {} × {}.",
                "Pair selected · {} × {}.",
                self.book.name(pair[0]),
                self.book.name(pair[1])
            );
        }
    }

    fn pair_action(&mut self, ui: &mut Ui, title: &str, pair: Option<[FishId; 2]>) {
        if ui
            .add_enabled(pair.is_some(), egui::Button::new(title))
            .clicked()
            && let Some(pair) = pair
        {
            self.make_pair(pair);
        }
    }

    pub(super) fn next_step(&mut self, ui: &mut Ui) {
        use Strain::*;
        let study = self.book.family().study;
        match study {
            Study::BlueGrass => self.blue_grass_pairs(ui),
            Study::Gulfstream | Study::RedSpots => {
                let (dam, sire, new_sire, title) = if study == Study::Gulfstream {
                    (MoscowBlue, YellowPearl, Marlboro, tr("Дочь F1 × Мальборо"))
                } else {
                    (MoscowVeil, Malinka, Malinka, tr("Дочь F1 × исходный отец"))
                };
                let initial = self.founder_pair(dam, sire);
                let next = initial.and_then(|p| {
                    Some([
                        self.child(p, Sex::Dam, false)?,
                        self.book.founders(Origin::Stock(new_sire), Sex::Sire)?,
                    ])
                });
                ui.horizontal_wrapped(|ui| {
                    self.pair_action(ui, title, next);
                    if initial != Some(self.book.family().pair) {
                        self.pair_action(ui, tr("Вернуть исходную пару"), initial);
                    }
                    if let Some(pair) = next
                        && self
                            .book
                            .family_broods(self.book.active)
                            .any(|(_, b)| b.dam == pair[0] && b.father == Parentage::Known(pair[1]))
                    {
                        ui.colored_label(crate::appearance::accent(ui), tr("Получено потомство от дочери F1"));
                    }
                });
            }
            Study::CarpetSelection => {
                ui.horizontal_wrapped(|ui| {
                    self.pair_action(
                        ui,
                        tr("Первая ковровая самка"),
                        self.founder_pair(Carpet, BroadFan),
                    );
                    self.pair_action(
                        ui,
                        tr("Вторая ковровая самка"),
                        self.founder_pair(CarpetFixed, BroadFan),
                    );
                });
                if !self.book.broods.is_empty() {
                    for strain in [Carpet, CarpetFixed] {
                        let Some(pair) = self.founder_pair(strain, BroadFan) else {
                            continue;
                        };
                        let mut sons = 0;
                        let mut carpet = 0;
                        let mut qualified = 0;
                        for (_, b) in self.book.family_broods(self.book.active).filter(|(_, b)| {
                            b.dam == pair[0] && b.father == Parentage::Known(pair[1])
                        }) {
                            for fish in b
                                .ids()
                                .filter_map(|id| self.book.fish(id))
                                .filter(|f| f.sex == Sex::Sire)
                            {
                                sons += 1;
                                let look = fish.look();
                                if look.ornaments & CARPET != 0 {
                                    carpet += 1;
                                    if look.tail_angle >= 75 && look.tail_quality >= 60 {
                                        qualified += 1;
                                    }
                                }
                            }
                        }
                        if sons > 0 {
                            small(
                                ui,
                                &guppy_garden::localized_format!(
                                    "{} · ковровых сыновей {carpet}/{sons}, из них с раскрытием от 75° и прочностью от 60 — {qualified}.",
                                    "{} · {carpet}/{sons} snakeskin sons, {qualified} with opening at least 75° and strength at least 60.",
                                    strain.label()
                                ),
                            );
                        }
                    }
                }
            }
            Study::SplitDelta => {
                let initial = self.founder_pair(BlueTopaz, BluePlatinum);
                let original_family = self
                    .book
                    .families
                    .iter()
                    .position(|f| f.study == study && f.branch_of.is_none())
                    .unwrap();
                // Each branch retains its F1 sire. Switching branches never silently replaces it.
                ui.horizontal_wrapped(|ui| {
                    for (strain, label) in [
                        (GreenDelta, "Ветвь с Зелёной Дельтой"),
                        (BluePlatinum, "Ветвь с Синей Платиной"),
                    ] {
                        let branch =
                            self.book.families.iter().position(|f| {
                                f.branch_of == Some(original_family) && f.name == label
                            });
                        let son = self
                            .book
                            .families
                            .iter()
                            .find(|f| {
                                f.branch_of == Some(original_family)
                                    && matches!(
                                        f.name.as_str(),
                                        "Ветвь с Зелёной Дельтой" | "Ветвь с Синей Платиной"
                                    )
                            })
                            .map(|f| f.starting_pair[1])
                            .or_else(|| initial.and_then(|p| self.child(p, Sex::Sire, false)));
                        if ui
                            .add_enabled(
                                son.is_some() || branch.is_some(),
                                egui::Button::new(tr(label)),
                            )
                            .clicked()
                        {
                            if let Some(index) = branch {
                                let _ = self.book.activate(index);
                                self.change_family();
                            } else if let Some(son) = son {
                                let _ = self.book.activate(original_family);
                                let dam = self.book.introduce(Origin::Stock(strain), Sex::Dam);
                                if self.book.branch_from_pair(label, [dam, son]).is_ok() {
                                    self.change_family();
                                }
                            }
                        }
                    }
                    if self.book.active != original_family
                        && ui.button(tr("Исходная семья")).clicked()
                    {
                        let _ = self.book.activate(original_family);
                        self.change_family();
                    }
                });
            }
            Study::DorsalSpot => {
                let initial = self.founder_pair(Blond, Maculatus);
                let back = initial.and_then(|p| Some([p[0], self.child(p, Sex::Sire, false)?]));
                // The next sire can be a blond son from any recorded F1 male's return cross.
                let selected = self.book.family().pair[1];
                let is_return_son = |id| {
                    self.book
                        .fish(id)
                        .is_some_and(|f| f.sex == Sex::Sire && f.look().blond)
                        && self.book.birth(id).is_some_and(|b| {
                            initial.is_some_and(|p| {
                                b.dam == p[0]
                                    && match b.father {
                                        Parentage::Known(sire) => {
                                            self.book.birth(sire).is_some_and(|birth| {
                                                birth.dam == p[0]
                                                    && birth.father == Parentage::Known(p[1])
                                            })
                                        }
                                        _ => false,
                                    }
                            })
                        })
                };
                let light = if is_return_son(selected) {
                    Some(selected)
                } else {
                    self.book
                        .family_broods(self.book.active)
                        .rev()
                        .find_map(|(_, b)| b.remaining_ids().find(|&id| is_return_son(id)))
                };
                let last = light
                    .and_then(|s| Some([self.book.founders(Origin::Stock(Wild), Sex::Dam)?, s]));
                ui.horizontal_wrapped(|ui| {
                    self.pair_action(ui, tr("Сын F1 × светлая самка"), back);
                    self.pair_action(ui, tr("Светлый сын × дикая самка"), last);
                    if initial != Some(self.book.family().pair) {
                        self.pair_action(ui, tr("Вернуть исходную пару"), initial);
                    }
                });
            }
            Study::WorkshopIvoryCross => self.workshop_reciprocal_pairs(
                ui,
                study,
                tr("Дочь F1 × самец металлической линии"),
                tr("Самка айвори × сын F1"),
            ),
            Study::WorkshopCross1 => self.workshop_cross1_pairs(ui),
            Study::WorkshopCross11 => self.workshop_cross11_pairs(ui),
            Study::WorkshopCross15 => self.workshop_reciprocal_pairs(
                ui,
                study,
                tr("Дочь F1 × самец El Tigre"),
                tr("Самка Сильверадо × сын F1"),
            ),
            Study::WorkshopCross16 => self.workshop_cross16_pairs(ui),
            Study::WorkshopCross7 => self.workshop_cross7_pairs(ui),
            Study::WorkshopCross10 => self.workshop_cross10_pairs(ui),
            Study::WorkshopDragonParentage => self.workshop_dragon_parentage(ui),
            Study::SilverCross
            | Study::VarTail
            | Study::MoscowCross
            | Study::AustinDumbo
            | Study::WorkshopCross12 => {
                let initial = match study {
                    Study::VarTail => self.founder_pair(Variegated, Wild),
                    Study::SilverCross => self.founder_pair(SilverA, SilverB),
                    Study::AustinDumbo | Study::WorkshopCross12 => self.study_starting_pair(study),
                    _ => self.founder_pair(HalfBlackWhite, MoscowBlack),
                };
                let reverse = (study == Study::VarTail)
                    .then(|| self.founder_pair(Wild, Variegated))
                    .flatten();
                let parents = self.book.family().pair;
                let last = self
                    .book
                    .family_broods(self.book.active)
                    .next_back()
                    .and_then(|(_, b)| {
                        if let Parentage::Known(s) = b.father {
                            Some([b.dam, s])
                        } else {
                            None
                        }
                    });
                let relevant = if let Some(rev) = reverse
                    && (parents == rev
                        || self.book.birth(parents[0]).is_some_and(|b| {
                            b.dam == rev[0] && b.father == Parentage::Known(rev[1])
                        })
                        || (Some(parents) != initial && last == Some(rev)))
                {
                    Some(rev)
                } else {
                    initial
                };
                let siblings = relevant.and_then(|p| {
                    Some([
                        self.child(p, Sex::Dam, false)?,
                        self.child(p, Sex::Sire, false)?,
                    ])
                });
                ui.horizontal_wrapped(|ui| {
                    self.pair_action(ui, tr("Брат × сестра F1"), siblings);
                    if study == Study::WorkshopCross12 {
                        let backcross = initial
                            .and_then(|pair| Some([pair[0], self.child(pair, Sex::Sire, false)?]));
                        self.pair_action(ui, tr("Самка Магнолии × сын F1"), backcross);
                    }
                    if study == Study::VarTail {
                        self.pair_action(ui, tr("Пёстрая самка × дикий самец"), initial);
                        self.pair_action(ui, tr("Дикая самка × пёстрый самец"), reverse);
                    } else if initial != Some(parents) {
                        self.pair_action(ui, tr("Вернуть исходную пару"), initial);
                    }
                });
            }
            Study::PearlOnBodies => {
                ui.horizontal_wrapped(|ui| {
                    for (strain, label) in [
                        (PearlLemon, tr("Лимонная самка")),
                        (PearlGold, tr("Золотая самка")),
                        (PearlGrey, tr("Серая самка")),
                    ] {
                        self.pair_action(ui, label, self.founder_pair(strain, PearlGrey));
                    }
                });
            }
            Study::Rotation if ui.button(tr("Передать самцов A → B → C → A")).clicked() =>
            {
                let result = self.book.rotate_sires();
                if self.update(result) {
                    self.feedback = tr("Самцы перешли в соседние семьи. Теперь можно сравнить потомство новых пар.").into();
                }
            }
            _ => {}
        }
    }

    fn workshop_reciprocal_pairs(
        &mut self,
        ui: &mut Ui,
        study: Study,
        to_sire_label: &str,
        to_dam_label: &str,
    ) {
        let initial = self.study_starting_pair(study);
        let daughter = initial.and_then(|pair| self.child(pair, Sex::Dam, false));
        let son = initial.and_then(|pair| self.child(pair, Sex::Sire, false));
        ui.horizontal_wrapped(|ui| {
            self.pair_action(
                ui,
                to_sire_label,
                daughter.zip(initial.map(|pair| pair[1])).map(|(dam, sire)| [dam, sire]),
            );
            self.pair_action(
                ui,
                to_dam_label,
                initial.map(|pair| pair[0]).zip(son).map(|(dam, sire)| [dam, sire]),
            );
            self.pair_action(
                ui,
                tr("Брат × сестра F1"),
                daughter.zip(son).map(|(dam, sire)| [dam, sire]),
            );
            if initial != Some(self.book.family().pair) {
                self.pair_action(ui, tr("Вернуть исходную пару"), initial);
            }
        });
    }

    fn workshop_cross1_pairs(&mut self, ui: &mut Ui) {
        use guppy_garden::localization::pick;

        let study = Study::WorkshopCross1;
        let Some(initial) = self.study_starting_pair(study) else {
            return;
        };
        let is_f1 = |id| {
            self.book.birth(id).is_some_and(|brood| {
                brood.dam == initial[0] && brood.father == Parentage::Known(initial[1])
                    && self.book.families[brood.family].study == study
            })
        };
        let is_f2 = |brood: &Litter| {
            self.book.families[brood.family].study == study && is_f1(brood.dam)
                && matches!(brood.father, Parentage::Known(sire) if is_f1(sire))
        };
        let f2_pair = self.child(initial, Sex::Dam, false)
            .zip(self.child(initial, Sex::Sire, false))
            .map(|(dam, sire)| [dam, sire]);
        let chosen_sire = self.offspring_matching(Sex::Sire, is_f2, |_| true);
        let f3_pair = chosen_sire.and_then(|sire| {
            let brood = self.book.birth(sire)?;
            let Parentage::Known(father) = brood.father else { return None };
            self.child([brood.dam, father], Sex::Dam, false).map(|dam| [dam, sire])
        });
        ui.horizontal_wrapped(|ui| {
            self.pair_action(ui, tr("Брат × сестра F1"), f2_pair);
            self.pair_action(ui, pick("Самка и самец F2 · для F3", "F2 female and male · produce F3"), f3_pair);
            self.pair_action(
                ui,
                pick("Красная роза × самец F2 · возврат", "Red Rose × F2 male · backcross"),
                chosen_sire.map(|sire| [initial[0], sire]),
            );
            if self.book.family().pair != initial {
                self.pair_action(ui, tr("Вернуть исходную пару"), Some(initial));
            }
        });
        if let Some(id) = chosen_sire {
            ui.weak(guppy_garden::localized_format!(
                "Самец F2 для следующего скрещивания · {}. Чтобы взять другого, нажмите «Оставить в пару» в его карточке.",
                "F2 male for the next cross · {}. To choose another, use Keep in pair on his card.",
                self.book.name(id)
            ));
        }
    }

    fn workshop_cross11_pairs(&mut self, ui: &mut Ui) {
        let study = Study::WorkshopCross11;
        let Some(initial) = self.study_starting_pair(study) else {
            return;
        };
        let vienna = initial[1];
        let daughter = self.child(initial, Sex::Dam, false);
        let first_backcross = |brood: &Litter| {
            let dam_birth = self.book.birth(brood.dam)?;
            (brood.father == Parentage::Known(vienna)
                && self.book.families[brood.family].study == study
                && dam_birth.dam == initial[0]
                && dam_birth.father == Parentage::Known(vienna)
                && self.book.families[dam_birth.family].study == study)
                .then_some([brood.dam, vienna])
        };
        let selected = self.book.family().pair;
        let branch = selected
            .into_iter()
            .filter_map(|id| self.book.birth(id))
            .find_map(first_backcross)
            .or_else(|| self.book.broods.iter().rev().find_map(first_backcross));
        let bc_daughter = branch.and_then(|pair| self.child(pair, Sex::Dam, false));
        let bc_son = branch.and_then(|pair| self.child(pair, Sex::Sire, false));
        ui.horizontal_wrapped(|ui| {
            self.pair_action(
                ui,
                tr("Дочь F1 × Vienna · BC1"),
                daughter.map(|id| [id, vienna]),
            );
            self.pair_action(
                ui,
                tr("Дочь BC1 × Vienna · BC2"),
                bc_daughter.map(|id| [id, vienna]),
            );
            self.pair_action(
                ui,
                tr("Брат × сестра BC1"),
                bc_daughter.zip(bc_son).map(|(dam, sire)| [dam, sire]),
            );
            if selected != initial {
                self.pair_action(ui, tr("Вернуть исходную пару"), Some(initial));
            }
        });
    }

    fn is_c7_brood(&self, brood: &Litter) -> bool {
        let Parentage::Known(father) = brood.father else {
            return false;
        };
        let founder = |id, stock| {
            self.book
                .fish(id)
                .is_some_and(|fish| fish.birth == Birth::Founder(Origin::Stock(stock)))
        };
        founder(brood.dam, Strain::YellowTigerMosaicHalfmoon)
            && founder(father, Strain::WorkshopYellowSaddleback)
    }

    fn c7_child(&self, sex: Sex) -> Option<FishId> {
        self.offspring_matching(sex, |brood| self.is_c7_brood(brood), |_| true)
    }

    fn workshop_cross7_pairs(&mut self, ui: &mut Ui) {
        let study = Study::WorkshopCross7;
        let Some(initial) = self.study_starting_pair(study) else {
            return;
        };
        let f1_daughter = self.child(initial, Sex::Dam, false);
        let f1_son = self.child(initial, Sex::Sire, false);
        let is_f2 = |brood: &Litter| {
            let Parentage::Known(sire) = brood.father else {
                return false;
            };
            let is_local_f1 = |id| self.book.birth(id).is_some_and(|b| {
                b.dam == initial[0] && b.father == Parentage::Known(initial[1])
            });
            self.book.families[brood.family].study == study
                && is_local_f1(brood.dam)
                && is_local_f1(sire)
        };
        let current = self.book.family().pair;
        let f2_parents = current.into_iter().filter_map(|id| self.book.birth(id))
            .find(|brood| is_f2(brood))
            .or_else(|| self.book.broods.iter().rev().find(|brood| is_f2(brood)))
            .and_then(|brood| match brood.father {
                Parentage::Known(sire) => Some([brood.dam, sire]),
                _ => None,
            });
        let f3 = f2_parents.and_then(|pair| {
            Some([self.child(pair, Sex::Dam, false)?, self.child(pair, Sex::Sire, false)?])
        });
        ui.horizontal_wrapped(|ui| {
            self.pair_action(ui, tr("Брат × сестра F1"), f1_daughter.zip(f1_son).map(|(dam, sire)| [dam, sire]));
            self.pair_action(ui, tr("Самка жёлтого тигра × сын C7 F1"), f1_son.map(|sire| [initial[0], sire]));
            self.pair_action(ui, tr("Брат × сестра C7 F2 · для F3"), f3);
            if current != initial {
                self.pair_action(ui, tr("Вернуть пару C7"), Some(initial));
            }
        });
    }

    fn workshop_cross10_pairs(&mut self, ui: &mut Ui) {
        let study = Study::WorkshopCross10;
        let initial = self.study_starting_pair(study);
        let silverado = self.book.founders(Origin::Stock(Strain::WorkshopSilveradoBlue), Sex::Dam);
        let entry_pair = silverado.zip(self.c7_child(Sex::Sire)).map(|(dam, sire)| [dam, sire]);
        let is_c10_pair = |dam, sire| {
            self.book.fish(dam).is_some_and(|fish| {
                fish.birth == Birth::Founder(Origin::Stock(Strain::WorkshopSilveradoBlue))
            }) && self.book.birth(sire).is_some_and(|b| self.is_c7_brood(b))
        };
        let c10_parents = |brood: &Litter| {
            let Parentage::Known(sire) = brood.father else {
                return None;
            };
            (self.book.families[brood.family].study == study && is_c10_pair(brood.dam, sire))
                .then_some([brood.dam, sire])
        };
        let current = self.book.family().pair;
        let c10 = is_c10_pair(current[0], current[1])
            .then_some(current)
            .or_else(|| current.into_iter().filter_map(|id| self.book.birth(id)).find_map(c10_parents))
            .or_else(|| self.book.broods.iter().rev().find_map(c10_parents))
            .or(entry_pair);
        let daughter = c10.and_then(|pair| self.child(pair, Sex::Dam, false));
        let son = c10.and_then(|pair| self.child(pair, Sex::Sire, false));
        let select_son = |filter: fn(guppy_garden::lineage::Appearance) -> bool| {
            let [dam, sire] = c10?;
            self.offspring_matching(
                Sex::Sire,
                |b| b.dam == dam && b.father == Parentage::Known(sire)
                    && self.book.families[b.family].study == study,
                |fish| filter(fish.look()),
            )
        };
        let blue = select_son(|look| look.ornaments & BLUE_CAP != 0);
        let patterned = select_son(|look| look.ornaments & BLUE_CAP == 0
            && look.ornaments & (MOSAIC | TIGER_BANDS) != 0);
        let with_daughter = |male: Option<FishId>| daughter.zip(male).map(|(dam, sire)| [dam, sire]);
        ui.horizontal_wrapped(|ui| {
            self.pair_action(ui, tr("Самка Сильверадо × сын C7"), entry_pair);
            self.pair_action(ui, tr("Брат × сестра F1"), with_daughter(son));
            self.pair_action(ui, tr("F2 · от самца с синим отливом"), with_daughter(blue));
            self.pair_action(ui, tr("F2 · от самца с рисунком"), with_daughter(patterned));
            self.pair_action(ui, tr("Самка Сильверадо × сын C10 F1"), silverado.zip(son).map(|(dam, sire)| [dam, sire]));
            if initial != Some(current) {
                self.pair_action(ui, tr("Вернуть пару C7"), initial);
            }
        });
    }

    fn workshop_dragon_parentage(&mut self, ui: &mut Ui) {
        use guppy_garden::localization::pick;
        let study = Study::WorkshopDragonParentage;
        let mut switch = None;
        ui.horizontal_wrapped(|ui| {
            for (index, family) in self.book.families.iter().enumerate() {
                if family.study == study && family.branch_of.is_none()
                    && ui.selectable_label(index == self.book.active, family.display_name()).clicked()
                {
                    switch = Some(index);
                }
            }
        });
        if let Some(index) = switch {
            if index != self.book.active && self.book.activate(index).is_ok() {
                self.change_family();
            }
            return;
        }

        let dam = self.book.family().pair[0];
        let Some(candidates) = self.book.workshop_dragon_candidates(dam) else {
            return;
        };
        if self.book.planned_father() == Some(candidates) {
            ui.label(pick(
                "Текущий выводок моделирует две версии предыдущего спаривания. В «Таблице для выводка» можно посмотреть расчёт отдельно для каждого кандидата.",
                "The current setup models two possible earlier matings. Use Brood table to see a separate calculation for each candidate.",
            ));
        }
        let has_earlier_brood = self.book.broods.iter().any(|brood| {
            brood.dam == dam && brood.stored && brood.father == candidates
        });
        let new_stock = match self.book.fish(dam).map(|fish| fish.birth) {
            Some(Birth::Founder(Origin::WorkshopDragonDamA)) => Strain::RedMosaic,
            Some(Birth::Founder(Origin::WorkshopDragonDamB)) => Strain::YellowTigerMosaicHalfmoon,
            _ => return,
        };
        let new_pair = has_earlier_brood
            .then(|| self.book.founders(Origin::Stock(new_stock), Sex::Sire))
            .flatten()
            .map(|sire| [dam, sire]);
        if new_pair != Some(self.book.family().pair) || self.book.family().mating != Mating::Pair {
            self.pair_action(ui, tr("Новый выводок · контрольная пара"), new_pair);
        }
        ui.weak(pick(
            "Контрольная пара — игровой сценарий для отдельного будущего выводка. Модель нового самца подобрана по внешности. Ранее записанные кандидаты остаются в журнале.",
            "The controlled pair models a separate future brood. The new male is a visual approximation. Earlier candidates stay in the journal.",
        ));
    }

    fn workshop_cross16_pairs(&mut self, ui: &mut Ui) {
        let initial = self.study_starting_pair(Study::WorkshopCross16);
        let c16 = initial.and_then(|pair| {
            Some([
                self.child(pair, Sex::Dam, false).or_else(|| self.c7_child(Sex::Dam))?,
                self.book.founders(Origin::Stock(Strain::WorkshopViennaRoundtail), Sex::Sire)?,
            ])
        });
        ui.horizontal_wrapped(|ui| {
            self.pair_action(ui, tr("Дочь C7 × самец Vienna"), c16);
            if initial != Some(self.book.family().pair) {
                self.pair_action(ui, tr("Вернуть пару C7"), initial);
            }
        });
    }

    fn blue_grass_pairs(&mut self, ui: &mut Ui) {
        use Strain::{BlueGrass, RedGrass, SmoothBlue};
        let f1_parents = self.founder_pair(SmoothBlue, RedGrass);
        let siblings = f1_parents.and_then(|[dam, sire]| {
            self.book
                .family_broods(self.book.active)
                .rev()
                .filter(|(index, brood)| {
                    self.growth_views.age(*index).is_adult()
                        && brood.dam == dam
                        && brood.father == Parentage::Known(sire)
                })
                .find_map(|(_, brood)| {
                    let sibling = |sex| {
                        brood.remaining_ids().find(|&id| {
                            self.book.fish(id).is_some_and(|fish| fish.sex == sex)
                        })
                    };
                    Some([sibling(Sex::Dam)?, sibling(Sex::Sire)?])
                })
        });
        ui.horizontal_wrapped(|ui| {
            self.pair_action(
                ui,
                tr("Голубая × голубой · Rr × Rr"),
                self.founder_pair(BlueGrass, BlueGrass),
            );
            self.pair_action(
                ui,
                tr("Красная × голубой · RR × Rr"),
                self.founder_pair(RedGrass, BlueGrass),
            );
            self.pair_action(ui, tr("Гладкая × красный · rr × RR"), f1_parents);
            self.pair_action(ui, tr("Дочь F1 × сын F1"), siblings);
            if ui.button(tr("Решётка Asian Blau")).clicked() {
                self.punnett_view.prefer_study(Study::BlueGrass);
                self.open_tab(Tab::Mendel);
            }
        });
    }
}
