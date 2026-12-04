# Aquarium Screen Transitions Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a background fade and fish swim-out/swim-in animations to both fullscreen aquarium screensavers for manual and timed changes.

**Architecture:** Extend the shared backdrop transition to expose its visible scene and fade amount while preserving its existing preload schedule. Add bounded route overrides for outgoing and incoming fish, then route manual and automatic group changes through the same transition state in the brood and Atlas aquariums.

**Tech Stack:** Rust, Bevy egui, Python release packaging.

**Spec:** `docs/superpowers/specs/2026-12-04-aquarium-screen-transitions.md`

## Global Constraints

- Apply the transition only to the fullscreen brood and Atlas aquariums.
- Preserve the existing three-second background preload and keep the current scene visible until the next one is ready.
- Keep the independent background and fish interval settings.
- Do not alter fish records, inheritance, or age data.
- Keep the requested Ivory cleanup out of this release; stage only files belonging to this feature and release.
- Do not add or run tests unless requested; compile and package the browser release for Build 109.
- Keep no more than three build descriptions in the README and list the latest builds first.

## Review Focus

- A background still loading at its scheduled time must remain hidden behind the current scene until ready.
- A manual backdrop request during an active fade must finish cleanly and retain the latest requested destination.
- Simultaneous background and fish changes must not dim or remove the fish transition.
- Transitioning fish must pass beyond the aquarium area and disappear only at the fullscreen viewport edge, despite the normal route wall clamp.
- Initial Atlas population settings are applied immediately on aquarium open; subsequent setting changes animate.
- Continue preloading the next scheduled backdrop while either fade leg is active.
- Repeated group requests, empty broods, and one-fish groups must not strand the transition state.

---

### Task 1: Animate shared background changes

**Files:**
- Modify: `src/aquarium.rs`
- Modify: `src/lines_ui/brood_aquarium.rs`
- Modify: `src/field_guide/moscow_collection.rs`

**Interfaces:**
- Keep `BackdropTransition::advance(time, automatic_at, prepare) -> bool` for existing callers.
- Add `BackdropTransition::visible() -> Backdrop` for the scene currently drawn during a fade.
- Add `BackdropTransition::dim(time: f32) -> f32` returning the black overlay opacity in `[0, 1]`.

- [x] Add fade-out, scene-swap, and fade-in states to `BackdropTransition`, with 0.35-second fade legs. Start automatic fading at its scheduled time only after preload succeeds; start a manual fade only after the selected scene is ready.
- [x] Preserve the current/requested scene reporting and keep a later manual request queued while a fade is active.
- [x] In both fullscreen aquarium render paths, draw the black overlay after `full_water` and before fish. Use `visible()` for the backdrop drawn during fade-out.
- [x] Review call ordering so `Playback::next_background` advances once when a scene transition starts and both manual and automatic requests pass through the same state.

### Task 2: Animate fish group changes

**Files:**
- Modify: `src/fish_art/brood_motion.rs`
- Modify: `src/lines_ui/brood_aquarium.rs`
- Modify: `src/field_guide/moscow_collection.rs`

**Interfaces:**
- Add route transition entry points on `BroodRoute` to fade fish out and in while normal swimming continues.
- Keep existing fish group and route storage intact until fade-out ends; store the latest requested target while a transition is active.

- [x] Fade fish out over 1.2 seconds, switch groups when they are invisible, then fade the new fish in over 1.2 seconds using the painter's opacity multiplier. Keep all routes inside the water and preserve fin/body animation.
- [x] In `BroodAquarium`, route autoplay, manual brood selection, and screensaver startup through one request method. Keep the outgoing brood selected until it fades out; then create and animate the target brood.
- [x] In `MoscowAquarium`, route automatic group changes, manual selection, screensaver startup, and population changes through one request method with the same fade sequencing.
- [x] Coalesce target changes to the latest requested group, preserve empty-brood behavior, and ensure the final active routes return to ordinary wall-bounded swimming with no transition opacity.
- [x] Review the simultaneous backdrop-and-fish path and the one-fish/empty-group cases in both renderers.

### Task 3: Document and package Build 109

**Files:**
- Modify: `README.md`
- Modify: `CHANGELOG.ru.md`
- Modify: `CHANGELOG.en.md`
- Modify: `docs/Help.ru.md`
- Modify: `docs/Help.en.md`

- [x] Add Build 109 notes in both changelogs and update fullscreen aquarium help in both languages.
- [x] Update README highlights to Builds 109, 108, and 107, with no more than three descriptions under Build 109.
- [x] Run `python web/package.py` to compile the release web build and produce the matching local package.
- [x] Stage only the spec, plan, feature source, and release documentation. Create one Conventional Commit and push it to `origin/main`, preserving unrelated worktree changes.
