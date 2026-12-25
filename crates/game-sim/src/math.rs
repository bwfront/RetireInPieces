use std::ops::{Add, AddAssign, Mul, Sub};

/// A point or direction on the ground.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self::new(0.0, 0.0);
    /// North, up the screen.
    pub const AHEAD: Self = Self::new(0.0, 1.0);

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn dot(self, other: Self) -> f32 {
        // Hot code: without the parts, this would call a slow function for one rounding step less.
        let (along_x, along_y) = (self.x * other.x, self.y * other.y);
        along_x + along_y
    }

    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    /// The direction of this vector, or `None` when it has no usable length.
    pub fn direction(self) -> Option<Self> {
        let length = self.length();
        (length.is_finite() && length > f32::EPSILON).then(|| self * length.recip())
    }

    pub(crate) fn limited(self, longest: f32) -> Self {
        let length = self.length();
        if length > longest {
            self * (longest / length)
        } else {
            self
        }
    }

    #[must_use]
    pub fn rotated(self, radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self::new(
            self.x.mul_add(cos, -(self.y * sin)),
            self.x.mul_add(sin, self.y * cos),
        )
    }

    /// Turns towards a direction by at most this angle. Both have length 1.
    pub(crate) fn turned(self, to: Self, most: f32) -> Self {
        let cross = self.x.mul_add(to.y, -(self.y * to.x));
        let angle = cross.atan2(self.dot(to));
        if angle.abs() <= most {
            to
        } else {
            let turned = self.rotated(most.copysign(angle));
            turned.direction().unwrap_or(to)
        }
    }

    /// Moves towards `target` by at most `step`.
    pub(crate) fn approach(self, target: Self, step: f32) -> Self {
        self + (target - self).limited(step)
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;

    fn mul(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

/// Random numbers that repeat for the same seed (`SplitMix64`).
#[derive(Debug, Clone)]
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) const fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); // not-balance: SplitMix64
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); // not-balance: SplitMix64
        z ^ (z >> 31) // not-balance: SplitMix64
    }

    /// Evenly distributed between `low` and `high`.
    pub(crate) fn range(&mut self, low: f32, high: f32) -> f32 {
        let [a, b, ..] = self.next().to_le_bytes();
        let share = f32::from(u16::from_le_bytes([a, b])) / f32::from(u16::MAX);
        (high - low).mul_add(share, low)
    }

    pub(crate) fn percent(&mut self, chance: u8) -> bool {
        self.next() % 100 < u64::from(chance) // not-balance: percent
    }

    /// Like `percent`, for chances that are not whole numbers.
    pub(crate) fn chance(&mut self, percent: f32) -> bool {
        self.range(0.0, 100.0) < percent // not-balance: percent
    }

    /// Picks one item, or `None` from an empty list.
    pub(crate) fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
        let count = u64::try_from(items.len()).ok().filter(|count| *count > 0)?;
        let index = usize::try_from(self.next() % count).ok()?;
        items.get(index).copied()
    }
}
