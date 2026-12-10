//! Aligning a stack: each frame to its neighbor, the transforms composed back to the master.
//!
//! [`StackAligner`] takes the frames one at a time, in the order it asks for them ([`StackAligner::next_frame`]): the
//! master first, then outward from it, toward the end of the stack and then toward its start. Each frame is aligned
//! to the frame before it in that order, its neighbor in focus, and its transform to the master is the neighbor's
//! followed by that link. Neighbors are focused at nearly the same depth, so they share most of their detail, which
//! frames focused far apart don't. With [`AlignSettings::refine`], each frame is then aligned again directly against
//! the master, starting from the chained estimate; a frame that its neighbor would have rejected and the master
//! matches is aligned to the master instead, and the chain goes on from it.
//!
//! A frame whose alignment hits a limit, scores below [`AlignSettings::min_score`] or finds no match is flagged, and
//! with [`AlignSettings::reject`] rejected: it keeps the transform of the frame it was compared with (no motion
//! assumed), and the next frame is aligned to that frame instead, so that one bad frame doesn't break the chain. A
//! frame whose match is ambiguous, as on a repeating pattern, is flagged only.
//!
//! Each frame that aligned also gets a motion map against the frame it was aligned to (`motion.rs`), measured on what
//! both have prepared: what moved, once the frame's transform is taken out. Frames inpainted with a defect mask
//! ([`StackAligner::set_defects`], `defects.rs`) have no motion measured near its spots, whose fill stays on the
//! sensor while the scene moves.
//!
//! Only three prepared frames are held at a time (the master's, the last accepted one's and the new one's), however
//! long the stack, plus each frame's small focus and motion maps: the caller reads each frame when it is asked for
//! and can drop it once [`StackAligner::add`] returns. Preparing a frame, more than half of the work on it, needs
//! nothing of the frames before it: a caller that reads its frames from files can prepare the next one
//! ([`StackAligner::preparer`], [`Preparer::prepare`]) while this one is aligned ([`StackAligner::add_prepared`]),
//! which then holds a fourth. Once every frame is in, [`StackAligner::finish`] compares the
//! focus maps, through the frames' transforms, flags the frames that are out of focus ([`Flag::OutOfFocus`]), flags
//! those where the subject moved where they are in focus ([`Flag::Moved`]), and those off the stack's trend
//! ([`Flag::OffTrend`], `trend.rs`).

use florastack_core::{Affine, Image, Monitor};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::brightness::gain;
use crate::defects::DefectMask;
use crate::ecc::{self, LIMIT_TOLERANCE};
use crate::error::AlignError;
use crate::focus::{FocusField, FocusMap, sharp_fractions};
use crate::framing::{Canvas, Framing};
use crate::model::{Geometry, Params, Similarity};
use crate::motion::{self, Motion};
use crate::prepare::Prepared;
use crate::settings::{AlignSettings, Term};
use crate::trend::off_trend;
use crate::white_balance::{self, Colors};

/// A second correlation peak at least this high, relative to the first, flags a repeating pattern.
const AMBIGUOUS: f64 = 0.5;

/// Whether a frame was aligned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// The master frame, which the others are aligned to.
    Master,
    Aligned,
    /// Its alignment couldn't be trusted (see its flags): it keeps the transform of the frame it was compared with.
    Rejected,
}

/// Something about a frame that needs a look: its alignment, or its focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Flag {
    /// The term reached its limit (relative to the master) and would have gone beyond it.
    Limit(Term),
    /// The frame scored below the minimum score.
    LowScore,
    /// The frame matches its reference in several places about as well, as a repeating pattern (a grid, a fabric)
    /// does: the match found may be off by a period.
    RepeatingPattern,
    /// No match: the frames share no detail, or don't overlap.
    NoMatch,
    /// Refining against the master was asked for, but didn't match well enough: the chained estimate stays.
    NotRefined,
    /// The frame has no in-focus detail: its sharp-content fraction is less than
    /// [`AlignSettings::min_sharp_fraction`] (`focus.rs`). Only flagged, never rejected: the user decides whether to
    /// leave it out.
    OutOfFocus,
    /// Part of the subject moved against the frame's reference, once aligned, by at least
    /// [`AlignSettings::min_motion`] (`motion.rs`): its motion map shows where. Only flagged, never rejected.
    Moved,
    /// The frame's shift, scale or rotation is far from what its neighbors' predict, on a stack whose frames otherwise
    /// follow a smooth trend, as on a rail (`trend.rs`): the tripod was knocked, or the alignment slipped. Only flagged,
    /// never rejected.
    OffTrend,
}

impl Flag {
    /// Whether the flag makes a frame rejected, when rejection is on.
    pub fn rejects(self) -> bool {
        matches!(self, Flag::Limit(_) | Flag::LowScore | Flag::NoMatch)
    }
}

/// A frame's alignment to the master.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameAlignment {
    /// Maps a pixel of the master frame to the same point of the scene in this frame (as
    /// `florastack_core::testutil::GroundTruth::relative` does), so that warping this frame onto the master samples it
    /// there.
    pub transform: Affine,
    /// The same transform as its terms.
    pub similarity: Similarity,
    /// The gain that matches this frame's brightness to the master's: 1 when brightness isn't corrected or can't be
    /// measured.
    pub gain: f64,
    /// The gains, red, green and blue, that match this frame's color to the master's on top of `gain`, their
    /// luminance-weighted mean 1 (`white_balance.rs`): when white balance is asked for and could be measured, `None`
    /// otherwise, which changes no color.
    pub white_balance: Option<[f64; 3]>,
    /// How well the frame matched the frame it was aligned to, from 0 to 1: the correlation of their band-passed
    /// luminance once aligned. 1 for the master.
    pub score: f64,
    /// The frame it was aligned to: its neighbor toward the master, or the last frame there that wasn't rejected, or
    /// the master itself when refining matched it and the neighbor didn't. `None` for the master.
    pub reference: Option<usize>,
    pub status: Status,
    pub flags: Vec<Flag>,
    /// The share of the stack's in-focus detail on which this frame is among the sharpest, from 0 to 1 (`focus.rs`):
    /// near 0 for a frame focused where the subject isn't. `None` when it can't be told (fewer than three frames, too
    /// little detail that some frames show sharp and others blurred, or a rejected frame, whose transform is only its
    /// reference's), and until the stack is finished.
    pub sharp_fraction: Option<f64>,
    /// What moved in the frame against its reference, once aligned (`motion.rs`): its map, and from
    /// [`StackAligner::finish`] on, its score and regions where the frame is in focus. `None` for the master and for a
    /// rejected frame, whose transform is only its reference's.
    pub motion: Option<Motion>,
}

impl FrameAlignment {
    fn master() -> FrameAlignment {
        FrameAlignment {
            transform: Affine::IDENTITY,
            similarity: Similarity::IDENTITY,
            gain: 1.0,
            white_balance: None,
            score: 1.0,
            reference: None,
            status: Status::Master,
            flags: Vec::new(),
            sharp_fraction: None,
            motion: None,
        }
    }
}

/// Every frame's alignment, in the stack's order.
#[derive(Clone, Debug, PartialEq)]
pub struct StackAlignment {
    pub master: usize,
    pub frames: Vec<FrameAlignment>,
    /// The frames' size, in pixels, which the transforms are in.
    pub width: usize,
    pub height: usize,
}

impl StackAlignment {
    /// The alignment of `frames` frames of `width` x `height` pixels used as shot, as a run with alignment turned off
    /// records it ([`AlignSettings::enabled`]): every transform the identity and every gain 1, frame `master` the
    /// master and every other frame aligned to it with a score of 1, nothing flagged. An error when `master` isn't one
    /// of the frames.
    pub fn as_shot(frames: usize, master: usize, width: usize, height: usize) -> Result<StackAlignment, AlignError> {
        if master >= frames {
            return Err(AlignError::Master { master, frames });
        }
        let frames = (0..frames)
            .map(|i| {
                let mut frame = FrameAlignment::master();
                if i != master {
                    frame.status = Status::Aligned;
                    frame.reference = Some(master);
                }
                frame
            })
            .collect();
        Ok(StackAlignment { master, frames, width, height })
    }

    /// The same alignment relative to frame `master` instead: each frame's transform from the new master's pixels is
    /// the inverse of the new master's transform followed by its own, and its gain and white balance are divided by
    /// the new master's.
    /// Scores, references, flags and sharp-content fractions stay; the new master's status becomes [`Status::Master`]
    /// and the old one's [`Status::Aligned`]. Rebase onto a frame that was aligned: a rejected frame's transform is
    /// only its reference's.
    pub fn rebased(&self, master: usize) -> Result<StackAlignment, AlignError> {
        let base = self.frames.get(master).ok_or(AlignError::Master { master, frames: self.frames.len() })?;
        if master == self.master {
            return Ok(self.clone());
        }
        let inverse = base.similarity.inverse();
        if !inverse.is_finite() {
            return Err(AlignError::Transform { index: master });
        }
        let base_gain = if base.gain.is_finite() && base.gain > 0.0 { base.gain } else { 1.0 };
        let frames = self
            .frames
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let similarity = if i == master { Similarity::IDENTITY } else { inverse.then(&f.similarity) };
                let status = match f.status {
                    _ if i == master => Status::Master,
                    Status::Master => Status::Aligned,
                    other => other,
                };
                FrameAlignment {
                    transform: similarity.to_affine(self.width, self.height),
                    similarity,
                    gain: if i == master { 1.0 } else { f.gain / base_gain },
                    white_balance: if i == master { None } else { white_balance::rebased(f.white_balance, base.white_balance) },
                    status,
                    ..f.clone()
                }
            })
            .collect();
        Ok(StackAlignment { master, frames, width: self.width, height: self.height })
    }

    /// The output canvas `framing` gives this alignment's frames (`framing.rs`): the frames that weren't rejected,
    /// with `narrow_frame`, the frame at the stack's narrow end ([`crate::ProcessingOrder::narrow_frame`]), for narrow
    /// framing.
    pub fn canvas(&self, framing: Framing, narrow_frame: Option<usize>) -> Result<Canvas, AlignError> {
        let used: Vec<usize> = (0..self.frames.len()).filter(|&i| self.frames.get(i).is_some_and(|f| f.status != Status::Rejected)).collect();
        let transforms: Vec<Affine> = used.iter().filter_map(|&i| self.frames.get(i).map(|f| f.transform)).collect();
        let narrow = narrow_frame.and_then(|n| used.iter().position(|&i| i == n));
        Canvas::new(framing, &transforms, self.width, self.height, narrow)
    }
}

/// The last frame accepted in the current direction: what the next one is aligned to.
struct Link {
    index: usize,
    prepared: Prepared,
    /// Its transform from the master.
    total: Params,
    /// Its own link, from the frame before it, which predicts the next one's: focus breathing changes smoothly.
    step: Params,
}

/// Prepares frames for a [`StackAligner`], from any thread: see [`StackAligner::preparer`].
#[derive(Clone, Copy, Debug)]
pub struct Preparer {
    resolution: usize,
    brightness: bool,
    white_balance: bool,
}

/// A frame prepared for alignment ([`Preparer::prepare`]): its band-passed luminance at the working resolution and
/// below, and what its brightness, focus and white balance are measured on. A few times the working resolution's
/// pixels, whatever the frame's size.
pub struct PreparedFrame {
    prepared: Prepared,
    width: usize,
    height: usize,
}

impl Preparer {
    /// Prepares `frame` for [`StackAligner::add_prepared`].
    pub fn prepare(&self, frame: &Image<f32>) -> Result<PreparedFrame, AlignError> {
        let mut prepared = Prepared::new(frame, self.resolution, self.brightness)?;
        if self.white_balance {
            prepared.colors = Colors::new(frame)?;
        }
        Ok(PreparedFrame { prepared, width: frame.width(), height: frame.height() })
    }
}

/// Aligns a stack frame by frame. See the module documentation.
pub struct StackAligner {
    settings: AlignSettings,
    terms: Vec<Term>,
    master: usize,
    /// The frames in the order they are aligned, and how many have been.
    order: Vec<usize>,
    added: usize,
    geometry: Option<Geometry>,
    reference: Option<Prepared>,
    last: Option<Link>,
    results: Vec<Option<FrameAlignment>>,
    /// Each frame's focus map, compared once every frame is in.
    focus: Vec<Option<FocusMap>>,
    /// The defect mask the frames were inpainted with, if any.
    defects: Option<DefectMask>,
}

impl StackAligner {
    /// An aligner for a stack of `frames` frames whose frame `master` the others are aligned to.
    pub fn new(settings: &AlignSettings, frames: usize, master: usize) -> Result<StackAligner, AlignError> {
        settings.validate()?;
        if frames == 0 {
            return Err(AlignError::NoFrames);
        }
        if master >= frames {
            return Err(AlignError::Master { master, frames });
        }
        let order = std::iter::once(master).chain(master + 1..frames).chain((0..master).rev()).collect();
        Ok(StackAligner {
            settings: settings.clone(),
            terms: Term::ALL.into_iter().filter(|&t| settings.corrects(t)).collect(),
            master,
            order,
            added: 0,
            geometry: None,
            reference: None,
            last: None,
            results: vec![None; frames],
            focus: vec![None; frames],
            defects: None,
        })
    }

    /// Tells the aligner that the frames are inpainted with `mask` (`defects.rs`): the fill of a defect stays on the
    /// sensor while the scene moves, so motion isn't measured near the mask's spots. The mask must have the frames'
    /// size, which [`StackAligner::add`] checks.
    pub fn set_defects(&mut self, mask: Option<DefectMask>) {
        self.defects = mask;
    }

    /// The frame to add next, or `None` once every frame has been.
    pub fn next_frame(&self) -> Option<usize> {
        self.order.get(self.added).copied()
    }

    /// The order the frames are added in: the master, then outward from it.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Extends a completed prefix by one frame, preserving the neighbor chain and prepared reference.
    /// Capture starts with `new(settings, 1, 0)` and `add`, then calls this for each arriving frame.
    pub fn append(&mut self, frame: &Image<f32>, monitor: &dyn Monitor) -> Result<&FrameAlignment, AlignError> {
        if self.added != self.results.len() {
            return Err(AlignError::Incomplete { added: self.added, frames: self.results.len() });
        }
        self.order.push(self.results.len());
        self.results.push(None);
        self.focus.push(None);
        self.add(frame, monitor)
    }

    /// Resolves focus and motion flags for the current prefix without discarding the capture's alignment state.
    pub fn snapshot(&self) -> Result<StackAlignment, AlignError> {
        Self::resolve(self.results.clone(), self.focus.clone(), self.geometry, self.master, self.added, &self.settings)
    }

    /// Aligns the next frame ([`StackAligner::next_frame`]), which must have the master's size, and returns its
    /// alignment. Reports progress to `monitor` and stops with [`AlignError::Cancelled`] when it is cancelled.
    pub fn add(&mut self, frame: &Image<f32>, monitor: &dyn Monitor) -> Result<&FrameAlignment, AlignError> {
        if self.next_frame().is_none() {
            return Err(AlignError::Finished);
        }
        monitor.checkpoint()?;
        let prepared = self.preparer().prepare(frame)?;
        self.add_prepared(prepared, monitor)
    }

    /// What prepares this aligner's frames, which can be done ahead and on another thread: the result is the same
    /// as [`StackAligner::add`]'s.
    pub fn preparer(&self) -> Preparer {
        Preparer { resolution: self.settings.resolution as usize, brightness: self.settings.brightness, white_balance: self.settings.white_balance }
    }

    /// [`StackAligner::add`] for a frame prepared already, by this aligner's [`StackAligner::preparer`].
    pub fn add_prepared(&mut self, frame: PreparedFrame, monitor: &dyn Monitor) -> Result<&FrameAlignment, AlignError> {
        let index = self.next_frame().ok_or(AlignError::Finished)?;
        let PreparedFrame { prepared, width: w, height: h } = frame;
        if let Some(g) = &self.geometry
            && (g.width, g.height) != (w, h)
        {
            return Err(AlignError::FrameSize { index, width: w, height: h, expected_width: g.width, expected_height: g.height });
        }
        if let Some(mask) = &self.defects {
            mask.check_size(w, h)?;
        }
        if let Some(slot) = self.focus.get_mut(index) {
            *slot = Some(prepared.focus.clone());
        }
        monitor.checkpoint()?;
        let result = if index == self.master {
            self.geometry = Some(Geometry::new(w, h, &self.settings));
            self.reference = Some(prepared);
            FrameAlignment::master()
        } else {
            self.align(index, prepared)
        };
        debug!(frame = index, reference = ?result.reference, score = result.score, gain = result.gain, status = ?result.status, flags = ?result.flags, "aligned");
        let slot = self.results.get_mut(index).ok_or(AlignError::Finished)?;
        let result = slot.insert(result);
        self.added += 1;
        monitor.step(self.added as u64, self.order.len() as u64)?;
        Ok(result)
    }

    /// Every frame's alignment, once every frame has been added, with their sharp-content fractions, and the frames
    /// whose fraction is below [`AlignSettings::min_sharp_fraction`] flagged as out of focus.
    pub fn finish(self) -> Result<StackAlignment, AlignError> {
        Self::resolve(self.results, self.focus, self.geometry, self.master, self.added, &self.settings)
    }

    fn resolve(
        results: Vec<Option<FrameAlignment>>,
        focus: Vec<Option<FocusMap>>,
        geometry: Option<Geometry>,
        master: usize,
        added: usize,
        settings: &AlignSettings,
    ) -> Result<StackAlignment, AlignError> {
        let frames = results.len();
        let results: Option<Vec<FrameAlignment>> = results.into_iter().collect();
        let mut frames = results.ok_or(AlignError::Incomplete { added, frames })?;
        let (width, height) = geometry.map_or((0, 0), |g| (g.width, g.height));
        let transforms: Vec<Affine> = frames.iter().map(|f| f.transform).collect();
        let gains: Vec<f64> = frames.iter().map(|f| f.gain).collect();
        // A rejected frame's transform is only its reference's: its map can't be laid over the others.
        let maps: Vec<Option<FocusMap>> = focus.into_iter().zip(&frames).map(|(map, f)| map.filter(|_| f.status != Status::Rejected)).collect();
        let found = sharp_fractions(&maps, &transforms, &gains, master);
        debug!(peaked = found.peaked, cells = found.cells, fractions = ?found.fractions, "focus");
        let detail = found.detail;
        for (frame, fraction) in frames.iter_mut().zip(found.fractions) {
            frame.sharp_fraction = fraction;
            if fraction.is_some_and(|f| f < settings.min_sharp_fraction) {
                frame.flags.push(Flag::OutOfFocus);
            }
        }
        // Movement counts where its frame is in focus, and everywhere when the stack's focus can't be told (`motion.rs`).
        let field = FocusField::new(&maps, &transforms, &gains, detail);
        for (i, frame) in frames.iter_mut().enumerate() {
            let Some(motion) = frame.motion.take() else { continue };
            let motion = Motion::new(motion.map, |p| field.in_focus(i, p).unwrap_or(true));
            if motion.moved() {
                frame.flags.push(Flag::Moved);
            }
            frame.motion = Some(motion);
        }
        // A rejected frame's transform is only its reference's: it has no place on the trend.
        let similarities: Vec<Option<Similarity>> = frames.iter().map(|f| (f.status != Status::Rejected).then_some(f.similarity)).collect();
        for i in off_trend(&similarities, width, height, settings.resolution as usize) {
            if let Some(frame) = frames.get_mut(i) {
                frame.flags.push(Flag::OffTrend);
            }
        }
        Ok(StackAlignment { master, frames, width, height })
    }

    /// Aligns frame `index`, which isn't the master, to the last frame accepted on its side of the master.
    fn align(&mut self, index: usize, prepared: Prepared) -> FrameAlignment {
        // The master comes first, so the geometry and the master's preparation are there.
        let (Some(geometry), Some(master)) = (self.geometry, self.reference.as_ref()) else {
            return FrameAlignment { status: Status::Rejected, flags: vec![Flag::NoMatch], ..FrameAlignment::master() };
        };
        // Turning back toward the start of the stack, the chain starts again from the master.
        if self.last.as_ref().is_some_and(|l| (l.index > self.master) != (index > self.master)) {
            self.last = None;
        }
        let (reference_index, reference, base, predicted) = match &self.last {
            Some(l) => (l.index, &l.prepared, l.total, l.step),
            None => (self.master, master, Params::default(), Params::default()),
        };
        let expected = (predicted.get(Term::ShiftX), predicted.get(Term::ShiftY));
        let (mut reference_index, mut reference) = (reference_index, reference);
        let link = ecc::align(reference, &prepared, &geometry, &self.terms, predicted, Some(expected));
        let (mut total, mut score, mut step) = (compose(&geometry, &base, &link.params), link.score, link.params);

        let mut flags = Vec::new();
        if let Some(term) = link.pushed.or_else(|| geometry.beyond_limits(&total, LIMIT_TOLERANCE)) {
            flags.push(Flag::Limit(term));
        }
        if !link.matched {
            flags.push(Flag::NoMatch);
        } else if link.score < self.settings.min_score {
            flags.push(Flag::LowScore);
        }
        if link.ambiguity >= AMBIGUOUS {
            flags.push(Flag::RepeatingPattern);
        }
        if self.settings.refine {
            // A link that can't be trusted is no place to start from: the neighbor's own transform is, with the shift
            // looked for again by correlation.
            let failed = flags.iter().any(|f| f.rejects());
            let direct = if failed {
                ecc::align(master, &prepared, &geometry, &self.terms, base, Some((base.get(Term::ShiftX), base.get(Term::ShiftY))))
            } else {
                ecc::align(master, &prepared, &geometry, &self.terms, total, None)
            };
            let trusted = direct.matched
                && direct.score >= self.settings.min_score
                && direct.pushed.is_none()
                && geometry.beyond_limits(&direct.params, LIMIT_TOLERANCE).is_none();
            if trusted {
                total = direct.params;
                if failed {
                    // The master matches the frame, whatever its neighbor does: it is aligned to the master, and the
                    // next frame's link is expected to be what the last one's was.
                    flags.retain(|f| !f.rejects());
                    (reference_index, reference, score, step) = (self.master, master, direct.score, predicted);
                }
            } else if link.matched {
                flags.push(Flag::NotRefined);
            }
        }
        let to_master = reference_index == self.master;

        let rejected = self.settings.reject && flags.iter().any(|f| f.rejects());
        // The motion map; which of its cells count is told once every frame's focus is known (`finish`).
        let motion = if rejected {
            None
        } else {
            let link = if to_master { &total } else { &link.params };
            let link_transform = geometry.similarity(link).to_affine(geometry.width, geometry.height);
            motion::measure(reference, &prepared, &link_transform, self.settings.min_motion, self.defects.as_ref())
                .map(|map| Motion::new(map, |_| true))
        };
        let total = if rejected { base } else { total };
        let similarity = geometry.similarity(&total);
        let transform = similarity.to_affine(geometry.width, geometry.height);
        let gain = if self.settings.brightness { gain(master, &prepared, &transform).unwrap_or(1.0) } else { 1.0 };
        let white_balance = match (&master.colors, &prepared.colors) {
            (Some(m), Some(f)) => white_balance::measure(m, f, &transform),
            _ => None,
        };
        if !rejected {
            self.last = Some(Link { index, prepared, total, step });
        }
        FrameAlignment {
            transform,
            similarity,
            gain,
            white_balance,
            score: score.clamp(0.0, 1.0),
            reference: Some(reference_index),
            status: if rejected { Status::Rejected } else { Status::Aligned },
            flags,
            sharp_fraction: None,
            motion,
        }
    }
}

/// The transform from the master that applies `base`, then `link`.
fn compose(geometry: &Geometry, base: &Params, link: &Params) -> Params {
    geometry.params(&geometry.similarity(base).then(&geometry.similarity(link)))
}

/// Aligns frames already in memory to frame `master`, reporting progress to `monitor`.
pub fn align_frames(frames: &[Image<f32>], master: usize, settings: &AlignSettings, monitor: &dyn Monitor) -> Result<StackAlignment, AlignError> {
    let mut aligner = StackAligner::new(settings, frames.len(), master)?;
    while let Some(index) = aligner.next_frame() {
        let frame = frames.get(index).ok_or(AlignError::Finished)?;
        aligner.add(frame, monitor)?;
    }
    aligner.finish()
}
