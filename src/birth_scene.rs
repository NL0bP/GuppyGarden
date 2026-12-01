use crate::{aquarium, egui, fish_art::BirthMother};
use egui::{Pos2, Rect, Ui, Vec2, pos2, vec2};
use guppy_garden::{BodyColor, Garden, breeding_room::BreedingRoom, localization::text as tr};
use rand::{Rng, SeedableRng, rngs::StdRng};

mod fry;
#[cfg(test)]
mod tests;

const MAX_EMERGENCE: f32 = 0.52;
const LAST_FRY_SWIM: f32 = 4.8;

struct Newborn {
    at: f32,
    emergence: f32,
    pale: bool,
    side: f32,
    drift: f32,
    lane: f32,
    pace: f32,
    phase: f32,
    sinks_to_floor: bool,
}

pub(super) struct BirthScene {
    index: usize,
    mother: BirthMother,
    fry: Vec<Newborn>,
}

impl BirthScene {
    pub(super) fn lines(room: &BreedingRoom, index: usize) -> Self {
        let brood = &room.broods[index];
        let mother = room.fish(brood.dam).expect("recorded dam").look();
        let fry = brood.ids().map(|id| {
            let fish = room.fish(id).expect("recorded fry");
            (u64::from(id), fish.genome.blond_locus().dose() == 2)
        });
        Self::new(index, BirthMother::Line(mother), fry)
    }

    pub(super) fn garden(garden: &Garden, index: usize) -> Option<Self> {
        let brood = garden.brood_at(index)?;
        let [dam, _] = brood.first()?.parents?;
        let mother = garden.fish(dam)?;
        let color = |genes| garden.model.color(genes);
        let fry = brood
            .iter()
            .map(|f| (f.id, color(f.genes) == BodyColor::Blond));
        Some(Self::new(
            index,
            BirthMother::Stock(mother, color(mother.genes)),
            fry,
        ))
    }

    fn new(
        index: usize,
        mother: BirthMother,
        offspring: impl ExactSizeIterator<Item = (u64, bool)>,
    ) -> Self {
        let count = offspring.len();
        let interval = (16. / count.max(1) as f32).clamp(0.12, 1.35);
        let mut at = 0.42;
        let fry = offspring
            .enumerate()
            .map(|(i, (id, pale))| {
                // Visual variation belongs to this saved fish; replay never draws from the breeding RNG.
                let mut rng = StdRng::seed_from_u64(id);
                // Let the first fry reach the gravel. Later births in a large brood run closer together.
                let gap = if i == 0 {
                    2.75
                } else {
                    interval * rng.random_range(0.74..1.26)
                };
                let fry = Newborn {
                    at,
                    emergence: MAX_EMERGENCE.min(gap * 0.82),
                    pale,
                    side: if rng.random() { 1. } else { -1. },
                    drift: rng.random_range(-1.0..1.0),
                    lane: rng.random(),
                    pace: rng.random_range(0.85..1.22),
                    phase: rng.random_range(0.0..std::f32::consts::TAU),
                    sinks_to_floor: i == 0 || rng.random_bool(0.34),
                };
                at += gap;
                fry
            })
            .collect();
        Self { index, mother, fry }
    }

    fn duration(&self) -> f32 {
        self.fry.last().map_or(0., |f| f.at + LAST_FRY_SWIM)
    }

    fn born(&self, elapsed: f32) -> usize {
        self.fry.partition_point(|f| f.at + f.emergence <= elapsed)
    }

    fn remaining_fraction(&self, elapsed: f32) -> f32 {
        let born = self.born(elapsed);
        let Some(next) = self.fry.get(born) else { return 0. };
        let emerging = ((elapsed - next.at) / next.emergence).clamp(0., 1.);
        1. - (born as f32 + emerging) / self.fry.len() as f32
    }
}

#[derive(Default)]
pub(super) struct BirthPlayer {
    scenes: Vec<BirthScene>,
    started: Option<f32>,
}

impl BirthPlayer {
    pub(super) fn play(&mut self, scenes: impl IntoIterator<Item = BirthScene>) {
        self.scenes = scenes.into_iter().collect();
        self.started = None;
    }

    pub(super) fn stop(&mut self) {
        self.scenes.clear();
        self.started = None;
    }

    fn frame_at(&self, mut elapsed: f32) -> Option<(&BirthScene, f32)> {
        for scene in &self.scenes {
            if elapsed < scene.duration() {
                return Some((scene, elapsed));
            }
            elapsed -= scene.duration();
        }
        None
    }

    pub(super) fn show(&mut self, ui: &mut Ui, size: Vec2, time: f32) -> bool {
        if self.scenes.is_empty() {
            return false;
        }
        let first_frame = self.started.is_none();
        let elapsed = (time - *self.started.get_or_insert(time)).max(0.);
        let Some((scene, age)) = self.frame_at(elapsed) else {
            self.stop();
            return false;
        };
        let top = ui.cursor().top();
        let skip = ui
            .horizontal_wrapped(|ui| {
                ui.strong(guppy_garden::localized_format!(
                    "Рождение мальков · выводок №{}",
                    "Birth of the fry · brood #{}",
                    scene.index + 1
                ));
                ui.label(guppy_garden::localized_format!(
                    "Родилось {} из {}",
                    "{} of {} born",
                    scene.born(age),
                    scene.fry.len()
                ));
                ui.small_button(tr("Пропустить показ")).clicked()
            })
            .inner;
        let height = (size.y - (ui.cursor().top() - top)).max(90.);
        let (rect, _) = ui.allocate_exact_size(vec2(size.x, height), egui::Sense::hover());
        if first_frame && top < ui.clip_rect().top() {
            ui.scroll_to_rect(
                Rect::from_min_max(pos2(rect.left(), top), rect.max),
                Some(egui::Align::Min),
            );
        }
        if ui.is_rect_visible(rect) && rect.is_positive() {
            let painter = ui.painter_at(rect);
            let bed = aquarium::full_water(&painter, rect, age, aquarium::Backdrop::FIRST).0.bottom;
            let space = BirthSpace::new(rect, bed);
            for fry in &scene.fry {
                let age = age - fry.at;
                if age < 0. {
                    break;
                }
                fry.paint(&painter, &space, age);
            }
            // The body masks the tail of a fry while it is still emerging.
            scene.mother.paint(
                &painter, space.vent_at(age), space.dam_size, age, scene.remaining_fraction(age),
            );
        }
        if skip {
            self.stop();
        }
        true
    }
}

struct BirthSpace {
    rect: Rect,
    bed: f32,
    dam_size: f32,
}

impl BirthSpace {
    fn new(rect: Rect, bed: f32) -> Self {
        Self {
            rect,
            bed,
            dam_size: (rect.width() * 0.29).min(rect.height() * 0.78),
        }
    }

    fn vent_at(&self, time: f32) -> Pos2 {
        let drift = vec2(
            0.52 + 0.022 * (0.55 * time).sin(),
            0.51 + 0.018 * (0.84 * time).sin(),
        );
        self.rect.min + self.rect.size() * drift
    }
}
