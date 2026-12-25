/// An eight-bit straight-alpha sRGB colour.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);
    pub const BLACK: Self = Self::new(0, 0, 0, 255);
    pub const WHITE: Self = Self::new(255, 255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn opaque(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b, 255)
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self::new(self.r, self.g, self.b, a)
    }

    /// Source-over compositing onto an opaque destination, with rounded integer arithmetic.
    pub fn over_opaque(self, destination: Self) -> Self {
        debug_assert_eq!(destination.a, 255);
        if self.a == 255 {
            return self;
        }
        if self.a == 0 {
            return destination;
        }
        let alpha = u32::from(self.a);
        let inverse = 255 - alpha;
        let channel = |source: u8, dest: u8| {
            (u32::from(source) * alpha + u32::from(dest) * inverse + 127) / 255
        };
        Self::opaque(
            channel(self.r, destination.r) as u8,
            channel(self.g, destination.g) as u8,
            channel(self.b, destination.b) as u8,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Rgba;

    #[test]
    fn source_over_handles_transparent_and_opaque_edges() {
        let destination = Rgba::opaque(10, 20, 30);
        assert_eq!(Rgba::TRANSPARENT.over_opaque(destination), destination);
        let source = Rgba::opaque(200, 100, 50);
        assert_eq!(source.over_opaque(destination), source);
    }

    #[test]
    fn source_over_rounds_half_alpha() {
        let source = Rgba::new(255, 0, 0, 128);
        let result = source.over_opaque(Rgba::opaque(0, 0, 255));
        assert_eq!(result, Rgba::opaque(128, 0, 127));
    }
}
