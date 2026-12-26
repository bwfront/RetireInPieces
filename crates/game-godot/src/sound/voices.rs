//! Decides which sounds may play when there are more of them than voices.

use super::catalog::Sound;

/// A sound that wants to be heard.
#[derive(Debug, Clone, Copy)]
pub(super) struct Request {
    pub(super) sound: Sound,
    /// At the camera, from 0 (cannot be heard) to about 1.
    pub(super) loudness: f32,
    /// In seconds.
    pub(super) length: f32,
}

#[derive(Debug, Clone, Copy)]
struct Voice {
    request: Request,
    age: f32,
}

impl Voice {
    /// Sounds fade while they play, so old ones matter less.
    fn weight(&self) -> f32 {
        self.request.loudness * (1.0 - self.age / self.request.length).max(0.0)
    }
}

#[derive(Debug)]
pub(super) struct Voices {
    slots: Vec<Option<Voice>>,
}

impl Voices {
    pub(super) fn new(count: usize) -> Self {
        Self {
            slots: vec![None; count],
        }
    }

    pub(super) fn advance(&mut self, seconds: f32) {
        for slot in &mut self.slots {
            if let Some(voice) = slot {
                voice.age += seconds;
                if voice.age >= voice.request.length {
                    *slot = None;
                }
            }
        }
    }

    /// Finds a voice for a sound, or `None` when it would not be noticed anyway.
    pub(super) fn claim(&mut self, request: Request) -> Option<usize> {
        if request.loudness <= 0.0 {
            return None;
        }
        let index = self.find(request)?;
        *self.slots.get_mut(index)? = Some(Voice { request, age: 0.0 });
        Some(index)
    }

    fn find(&self, request: Request) -> Option<usize> {
        let recipe = request.sound.recipe();
        let same = || {
            self.busy()
                .filter(|(_, voice)| voice.request.sound == request.sound)
        };
        // Twins at the same moment only add up to a louder one: keep the closer one.
        if let Some((index, twin)) = same().find(|(_, voice)| voice.age < recipe.gap) {
            return (request.loudness > twin.request.loudness).then_some(index);
        }
        if same().count() >= recipe.limit {
            return weakest(same(), request.loudness);
        }
        self.slots
            .iter()
            .position(Option::is_none)
            .or_else(|| weakest(self.busy(), request.loudness))
    }

    fn busy(&self) -> impl Iterator<Item = (usize, &Voice)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| Some((index, slot.as_ref()?)))
    }
}

/// The voice that is missed the least, if the new sound is at least as loud.
fn weakest<'a>(voices: impl Iterator<Item = (usize, &'a Voice)>, loudness: f32) -> Option<usize> {
    voices
        .min_by(|(_, a), (_, b)| a.weight().total_cmp(&b.weight()))
        .filter(|(_, voice)| voice.weight() <= loudness)
        .map(|(index, _)| index)
}

/// Picks the next variant from a random number, but never the same one twice in a row.
pub(super) const fn variant(last: usize, count: usize, roll: usize) -> usize {
    if count < 2 {
        return 0;
    }
    (last + 1 + roll % (count - 1)) % count
}
