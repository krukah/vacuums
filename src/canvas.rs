use crate::render::Segment;
use svg::Document;
use svg::node::element::Line;
use svg::node::element::Rectangle;

/// the square picture every `Segment` is drawn onto
pub struct Canvas;

impl Canvas {
    pub(crate) const SIZE: f32 = 1024.;
    const HALF: f32 = Self::SIZE / 2.;

    /// draw every segment and save the picture as tree.svg
    pub fn draw<T, I>(lines: I) -> std::io::Result<()>
    where
        T: Segment,
        I: IntoIterator<Item = T>,
    {
        let image = lines
            .into_iter()
            .map(|line| line.line())
            .fold(Self::document(), Document::add);
        svg::save("tree.svg", &image).map_err(std::io::Error::other)
    }

    /// a bounding box with dashed axes through the middle
    fn document() -> Document {
        let bounds = Rectangle::new()
            .set("x", 0)
            .set("y", 0)
            .set("width", Self::SIZE)
            .set("height", Self::SIZE)
            .set("fill", "none")
            .set("stroke", "black")
            .set("stroke-width", 1);
        let x_axis = Line::new()
            .set("x1", 0)
            .set("y1", Self::HALF)
            .set("x2", Self::SIZE)
            .set("y2", Self::HALF)
            .set("stroke", "gray")
            .set("stroke-width", 1)
            .set("stroke-dasharray", "4 4");
        let y_axis = Line::new()
            .set("x1", Self::HALF)
            .set("y1", 0)
            .set("x2", Self::HALF)
            .set("y2", Self::SIZE)
            .set("stroke", "gray")
            .set("stroke-width", 1)
            .set("stroke-dasharray", "4 4");
        Document::new()
            .set("viewBox", (0., 0., Self::SIZE, Self::SIZE))
            .set("width", Self::SIZE)
            .set("height", Self::SIZE)
            .add(bounds)
            .add(x_axis)
            .add(y_axis)
    }
}
