pub mod line;
pub mod painted_curve;
pub mod spline;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CurveKind {
    #[default]
    Spline,
    Line,
    PaintedShape,
}

impl CurveKind {
    pub const ALL: [Self; 3] = [Self::Spline, Self::Line, Self::PaintedShape];

    pub fn label(self) -> &'static str {
        match self {
            Self::Spline => "Spline",
            Self::Line => "Line",
            Self::PaintedShape => "Painted shape",
        }
    }
}
