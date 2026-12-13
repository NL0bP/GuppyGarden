use super::*;
use guppy_garden::{ColorModel, Fish};

pub(super) fn solo_route(lane: usize, id: u64, time: f32) -> BroodRoute {
    let (x, level, depth, yaw) = if lane == 0 {
        (0.25, 0.31, 0.22, 0.)
    } else {
        (0.72, 0.57, 0.44, PI)
    };
    let mut route = BroodRoute::new(id ^ ((lane as u64 + 1) * 193), time, depth);
    route.next_food = u32::MAX;
    route.current.position = Vec3::new(x, VOLUME.y * level, depth * VOLUME.z);
    route.current.pitch = 0.;
    route.current.yaw = yaw;
    route.glide_direction = Vec3::new(yaw.cos(), 0., 0.);
    route.previous = route.current;
    route.cruise_to(Vec3::new(1. - x, VOLUME.y * level, depth * VOLUME.z));
    route
}

pub struct StockAquarium {
    ids: [u64; 2],
    routes: [BroodRoute; 2],
    artemia: Artemia,
}

impl StockAquarium {
    pub fn new(ids: [u64; 2]) -> Self {
        Self {
            ids,
            routes: std::array::from_fn(|i| solo_route(i, ids[i], 0.)),
            artemia: Artemia::default(),
        }
    }

    pub fn swim(
        &mut self,
        painter: &Painter,
        tank: Rect,
        pair: [Fish; 2],
        model: ColorModel,
        time: f32,
        feed_at: Option<Pos2>,
        scenery: Option<Scenery>,
    ) {
        for (lane, fish) in pair.iter().enumerate() {
            if fish.id != self.ids[lane] || time < self.routes[lane].opened_at {
                self.ids[lane] = fish.id;
                self.routes[lane] = solo_route(lane, fish.id, time);
            }
        }
        if let Some(point) = feed_at {
            self.artemia.scatter(tank, point);
        }
        swim_school(
            painter,
            tank,
            tank,
            None,
            scenery,
            BroodAge::ADULT,
            pair.into_iter()
                .map(|fish| Resident::Stock(fish, model.color(fish.genes))),
            &mut self.routes,
            &mut self.artemia,
            time,
            BroodSkin::Auto,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Nursery, app::Page, experiments::{Practice, stock::View}, fish_art, render_app};
    use bevy_egui::egui::{
        self, Context, Event, FullOutput, LayerId, Mesh, PointerButton, Shape, TextureId,
    };
    use guppy_garden::Garden;

    fn fish_meshes(out: &FullOutput) -> impl Iterator<Item = (Rect, &Mesh)> {
        out.shapes.iter().filter_map(|s| match &s.shape {
            Shape::Mesh(m) if m.texture_id != TextureId::default() && m.vertices.len() > 100 => {
                Some((s.clip_rect, m.as_ref()))
            }
            _ => None,
        })
    }

    fn click(
        frame: &mut impl FnMut(Vec<Event>) -> FullOutput,
        at: Pos2,
        button: PointerButton,
    ) -> [FullOutput; 2] {
        [true, false].map(|pressed| {
            frame(vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers: Default::default(),
                },
            ])
        })
    }

    #[test]
    fn the_classic_photograph_lowers_the_free_fins_at_rest_in_both_sexes() {
        let garden = Garden::new();
        let tank = Rect::from_min_size(Pos2::ZERO, vec2(430., 250.));
        for (sex, dorsal_station) in [(Sex::Sire, 0.55), (Sex::Dam, 0.40)] {
            let fish = garden.parent(sex);
            let resident = Resident::Stock(fish, ColorModel::Classic.color(fish.genes));
            let sample = |flow| {
                let context = Context::default();
                let output = context.run(Default::default(), |ctx| {
                    let mut pose = Pose::portrait(tank.center(), 110., 1., 0.);
                    pose.water_flow = flow;
                    resident.paint(&ctx.layer_painter(LayerId::background()), pose,
                        LineView::Brood { depth: 0., dense: false, effort: 0.32,
                            mouth_target: None, display: 0. }, BroodAge::ADULT);
                });
                let mesh = fish_meshes(&output).next().unwrap().1;
                let column = |u: f32| mesh.vertices.iter().filter(move |v| (v.uv.x - u).abs() < 0.00001);
                let dorsal = column(dorsal_station).next().unwrap().pos.y;
                let (top, bottom) = column(0.05).take(7)
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(top, bottom), v|
                        (top.min(v.pos.y), bottom.max(v.pos.y)));
                (dorsal, bottom - top)
            };
            let (raised, spread) = sample(1.);
            let (lowered, folded) = sample(0.);
            assert!(lowered > raised + 1.5, "{sex:?}: dorsal {raised} → {lowered}");
            assert!(folded < 0.9 * spread, "{sex:?}: caudal {spread} → {folded}");
        }
    }

    #[test]
    fn both_stock_parents_keep_their_photographs_and_original_sizes() {
        let ctx = Context::default();
        let garden = Garden::new();
        let pair = [garden.parent(Sex::Dam), garden.parent(Sex::Sire)];
        for model in [ColorModel::Classic, ColorModel::Blond] {
            for size in [vec2(330., 175.), vec2(950., 210.)] {
                let tank = Rect::from_min_size(Pos2::ZERO, size);
                let old = ctx.run(Default::default(), |ctx| {
                    let painter = ctx
                        .layer_painter(LayerId::background())
                        .with_clip_rect(tank);
                    let scale = (0.18 * tank.width()).min(0.47 * tank.height());
                    for (lane, fish) in pair.iter().enumerate() {
                        let mut route = solo_route(lane, fish.id, 0.);
                        let (mut pose, _, _) = brood_pose(tank, scale, &mut route, 0.);
                        if fish.sex == Sex::Dam {
                            pose.size *= 0.89;
                        }
                        fish_art::draw_fish(&painter, fish, model.color(fish.genes), pose, None);
                    }
                });
                let mut stock = StockAquarium::new(garden.pair);
                let now = ctx.run(Default::default(), |ctx| {
                    stock.swim(
                        &ctx.layer_painter(LayerId::background()),
                        tank,
                        pair,
                        model,
                        0.,
                        None,
                        Some(Scenery::planted(tank)),
                    );
                });
                assert_eq!(fish_meshes(&now).count(), 2);
                assert_eq!(fish_meshes(&old).count(), 2);
                for (_, expected) in fish_meshes(&old) {
                    let (_, mesh) = fish_meshes(&now)
                        .find(|(_, m)| m.texture_id == expected.texture_id)
                        .unwrap();
                    assert_eq!(mesh.vertices, expected.vertices);
                    assert_eq!(mesh.indices, expected.indices);
                }
            }
        }
    }

    #[test]
    fn both_stock_parents_catch_live_food_in_the_same_tank() {
        let ctx = Context::default();
        let garden = Garden::new();
        let pair = [garden.parent(Sex::Dam), garden.parent(Sex::Sire)];
        let mut stock = StockAquarium::new(garden.pair);
        let tank = Rect::from_min_size(Pos2::ZERO, vec2(860., 210.));
        for frame in 0..360 {
            let _ = ctx.run(Default::default(), |ctx| {
                stock.swim(
                    &ctx.layer_painter(LayerId::background()),
                    tank,
                    pair,
                    garden.model,
                    frame as f32 / 30.,
                    (frame == 1).then_some(tank.center()),
                    Some(Scenery::planted(tank)),
                );
            });
            if stock.routes.iter().all(|fish| fish.bitten_at > 0) {
                return;
            }
        }
        panic!(
            "stock parents failed to catch the nauplii: last bite ticks {:?}",
            stock.routes.each_ref().map(|r| r.bitten_at)
        );
    }

    #[test]
    fn a_primary_click_feeds_the_stock_pair_in_either_tank_view() {
        let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
        for view in [
            View::Breeding,
            View::Pair,
            View::Parent(Sex::Dam),
            View::MoscowBlack,
        ] {
            let ctx = Context::default();
            ctx.set_fonts(crate::game_fonts());
            let mut game = Nursery::open_in(None);
            game.page = Page::Experiments(Some(Practice::Blond));
            game.experiments.blond.location.view = view;
            let viewport = Rect::from_min_size(Pos2::ZERO, vec2(1080., 820.));
            let mut frame = |events| {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(viewport),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default()
                            .show(ctx, |ui| render_app(ui, &mut game, 0.));
                    },
                )
            };
            let initial = frame(vec![]);
            let (glass, _) = fish_meshes(&initial).next().unwrap();
            let visible_prey = |out: &FullOutput| {
                out.shapes.iter().any(|s| match &s.shape {
                    Shape::LineSegment { points, .. } => points.iter().all(|p| glass.contains(*p)),
                    _ => false,
                })
            };
            assert!(!visible_prey(&initial));
            assert!(!visible_prey(
                &click(&mut frame, glass.center(), PointerButton::Secondary)[1]
            ));
            if view == View::Breeding {
                let plaque_rect = |out: &FullOutput| {
                    let text = out.shapes.iter().find_map(|entry| match &entry.shape {
                        Shape::Text(text) if text.galley.text() == "Родительская пара" => {
                            Some(text.pos + text.galley.size() * 0.5)
                        }
                        _ => None,
                    }).expect("parent-pair plaque is painted in the breeding tank");
                    out.shapes.iter().find_map(|entry| match &entry.shape {
                        Shape::Rect(rect)
                            if rect.fill == egui::Color32::from_black_alpha(120)
                                && rect.rect.contains(text) => Some(rect.rect),
                        _ => None,
                    }).expect("parent-pair text is inside the painted plaque")
                };
                // Hovering the left navigation handle can change the panel layout.
                // Refresh the plaque bounds before clicking so the test hits its current location.
                let mut plaque = plaque_rect(&initial).center();
                let mut plaque_area = plaque_rect(&initial);
                for _ in 0..3 {
                    let hovered = frame(vec![Event::PointerMoved(plaque)]);
                    plaque_area = plaque_rect(&hovered);
                    if plaque_area.contains(plaque) {
                        break;
                    }
                    plaque = plaque_area.center();
                }
                assert!(plaque_area.contains(plaque), "plaque hover did not settle: {plaque:?} in {plaque_area:?}");
                assert!(glass.contains(plaque), "plaque click {plaque:?} must be inside the tank clip {glass:?}");
                let [_, plaque_click] = click(&mut frame, plaque, PointerButton::Primary);
                assert!(
                    !visible_prey(&plaque_click),
                    "plaque click {plaque:?} in {plaque_area:?} produced line segments: {:?}",
                    plaque_click.shapes.iter().filter_map(|entry| match &entry.shape {
                        Shape::LineSegment { points, .. } if points.iter().all(|p| glass.contains(*p)) => Some(*points),
                        _ => None,
                    }).collect::<Vec<_>>()
                );
            }
            let [down, released] = click(&mut frame, glass.center(), PointerButton::Primary);
            assert!(!visible_prey(&down));
            assert_eq!(
                visible_prey(&released),
                matches!(view, View::Breeding | View::Pair)
            );
        }
    }
}
