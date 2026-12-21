use crate::canvas::Canvas;
use crate::expression::Expression;
use svg::node::element::Line;

/// how an `Expression` maps to one stroke of a bigger picture
pub trait Segment {
    fn beg(&self) -> (f32, f32);
    fn end(&self) -> (f32, f32);
    fn scale(&self) -> f32;
    fn stroke(&self) -> f32;

    /// color by scale (blue to red), at the canvas size; by value so `.map(T::line)` fits an owned stream
    fn line(self) -> Line
    where
        Self: Sized,
    {
        let scale = self.scale().clamp(0.0, 1.0);
        let r = scale * 100.0;
        let b = (1.0 - scale) * 100.0;
        Line::new()
            .set("x1", self.beg().0 * Canvas::SIZE)
            .set("y1", self.beg().1 * Canvas::SIZE)
            .set("x2", self.end().0 * Canvas::SIZE)
            .set("y2", self.end().1 * Canvas::SIZE)
            .set("stroke", format!("rgb({r}%,0%,{b}%)"))
            .set("stroke-width", self.stroke())
    }
}

impl Segment for Expression {
    /// draw color with log scale (in expectation)
    fn scale(&self) -> f32 {
        self.expectation().to_f32()
    }

    /// draw thickness with inverse quadratic scale (in depth)
    fn stroke(&self) -> f32 {
        0.5 + (1. + self.expectation().to_f32()).log2() / 2.
    }

    /// walk every pair but the last
    fn beg(&self) -> (f32, f32) {
        self.walk((self.size() / 2).saturating_sub(1))
    }

    /// walk every pair
    fn end(&self) -> (f32, f32) {
        self.walk(self.size() / 2)
    }
}

impl Expression {
    /// halve the step per pair: 00 down, 01 right, 10 up, 11 left
    fn walk(&self, pairs: usize) -> (f32, f32) {
        let mut x = 0.5;
        let mut y = 0.5;
        let mut d = 0.5;
        for pair in self
            .to_string()
            .trim()
            .as_bytes()
            .chunks(2)
            .take(pairs)
            .map(std::str::from_utf8)
            .map(Result::unwrap)
        {
            d /= 2.;
            match pair {
                "00" => y -= d,
                "01" => x += d,
                "10" => y += d,
                "11" => x -= d,
                "" => break,
                x => unreachable!("invalid pair: {x}"),
            }
        }
        (x, y)
    }
}
