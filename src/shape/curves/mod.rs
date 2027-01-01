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

// defaults parametric curves
pub const DEFAULT_CURVES: [(&str, &str); 32] = [
    // 1. Logo
    (
        "(5*sin(2*(t + 8.40706 - sqrt((t - 3.14159265)^2))) - 2*sin(3*(t + 8.40706 - sqrt((t - 3.14159265)^2))) - cos(8*(t + 8.40706 - sqrt((t - 3.14159265)^2))))/7.7 + 0.5207 + 0.8579*(t - 6.28318531 + sqrt((t - 3.14159265)^2))/sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2 + 0.000000000001)*(0.5 + (1 + 0.8843*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2))/(2 + 1.7112*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2) + 2.8305*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2)*sin(1.4324*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2) - cos(1.4324*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2)/(2 + 3.9553*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2) + 3.1843*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2 + 5.8082*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2)^3))",
        "(5*cos(2*(t + 8.40706 - sqrt((t - 3.14159265)^2))) + 2*cos(3*(t + 8.40706 - sqrt((t - 3.14159265)^2))) - sin(8*(t + 8.40706 - sqrt((t - 3.14159265)^2))))/7.7 + 0.4252 + 0.8579*(t - 6.28318531 + sqrt((t - 3.14159265)^2))/sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2 + 0.000000000001)*(0.5 - (1 + 0.8843*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2))/(2 + 1.7112*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2) + 2.8305*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2)*cos(1.4324*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2) - sin(1.4324*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2)/(2 + 3.9553*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2) + 3.1843*(t - 6.28318531 + sqrt((t - 3.14159265)^2))^2 + 5.8082*sqrt((t - 6.28318531 + sqrt((t - 3.14159265)^2))^2)^3))",
    ),
    // 2. Hypotrochoid star
    ("(5*sin(2*t) - 2*sin(3*t))/7", "(5*cos(2*t) + 2*cos(3*t))/7"),
    // 3. Spinning star
    (
        "(5*sin(2*t) - 2*sin(3*t) - 0.4*cos(8*t))/7.2",
        "(5*cos(2*t) + 2*cos(3*t) - 0.4*sin(8*t))/7.2",
    ),
    // 4. Looped spinning star
    (
        "(5*sin(2*t) - 2*sin(3*t) - cos(8*t))/7.7",
        "(5*cos(2*t) + 2*cos(3*t) - sin(8*t))/7.7",
    ),
    // 5. Astroid
    ("cos(t)^3", "sin(t)^3"),
    // 6. Deltoid
    ("(2*cos(t) + cos(2*t))/3", "(2*sin(t) - sin(2*t))/3"),
    // 7. Lissajous 8:9
    ("sin(8*t + 0.494)", "sin(9*t)"),
    // 8. Lissajous 3:2
    ("sin(3*t)", "sin(2*t)"),
    // 9. Warped Lissajous
    ("sin(8*t + 2*sin(t))", "sin(9*t)"),
    // 10. Irrational Lissajous
    ("sin(47.746483*t)", "sin(67.523724*t)"),
    // 11. Chirp
    ("sin(4.774648*t)", "sin(22.797266*t^2)"),
    // 12. Harmonograph
    (
        "2.71828183^(0 - 0.31831*t)*sin(95.492966*t + 0.5)",
        "2.71828183^(0 - 0.31831*t)*sin(63.661977*t)",
    ),
    // 13. Rose 7
    ("cos(7*t)*cos(t)", "cos(7*t)*sin(t)"),
    // 14. Rose 7/4
    ("cos(7*t)*cos(4*t)", "cos(7*t)*sin(4*t)"),
    // 15. Epitrochoid
    ("(6*cos(t) - 3*cos(6*t))/9", "(6*sin(t) - 3*sin(6*t))/9"),
    // 16. Woven ring
    (
        "(1 + 0.6*cos(31*t))*cos(10*t)/1.6",
        "(1 + 0.6*cos(31*t))*sin(10*t)/1.6",
    ),
    // 17. Ring of stars
    ("(cos(t) - cos(80*t)^3)/2", "(sin(t) - sin(80*t)^3)/2"),
    // 18. Torus knot 8:9
    ("(2 + cos(9*t))*cos(8*t)/3", "(2 + cos(9*t))*sin(8*t)/3"),
    // 19. Trefoil knot
    ("(sin(t) + 2*sin(2*t))/3", "(cos(t) - 2*cos(2*t))/3"),
    // 20. Farris mystery curve
    (
        "(cos(t) + cos(6*t)/2 + sin(14*t)/3)/1.84",
        "(sin(t) + sin(6*t)/2 + cos(14*t)/3)/1.84",
    ),
    // 21. Snowflake
    (
        "(cos(t) + cos(7*t)/2 + sin(17*t)/3)/1.84",
        "(sin(t) + sin(7*t)/2 + cos(17*t)/3)/1.84",
    ),
    // 22. Lace
    (
        "(cos(2*t) + cos(5*t)/2 + cos(19*t)/4)/1.75",
        "(sin(5*t)/2 + sin(19*t)/4 - sin(2*t))/1.75",
    ),
    // 23. Epicycle fractal
    (
        "(cos(t) + cos(4*t)/2 + cos(16*t)/4 + cos(64*t)/8 + cos(256*t)/16)/2",
        "(sin(t) + sin(4*t)/2 + sin(16*t)/4 + sin(64*t)/8 + sin(256*t)/16)/2",
    ),
    // 24. Pi curve
    (
        "(cos(7*t) + cos(21.991149*t))/2",
        "(sin(7*t) + sin(21.991149*t))/2",
    ),
    // 25. Butterfly
    (
        "sin(12*t)*(2.71828183^cos(12*t) - 2*cos(48*t) - sin(t)^5)/4",
        "cos(12*t)*(2.71828183^cos(12*t) - 2*cos(48*t) - sin(t)^5)/4",
    ),
    // 26. Heart
    (
        "16*sin(t)^3/17",
        "(13*cos(t) - 5*cos(2*t) - 2*cos(3*t) - cos(4*t))/17",
    ),
    // 27. Fish
    ("(cos(t) - sin(t)^2/1.41421356)/1.07", "cos(t)*sin(t)/1.07"),
    // 28. Diamond
    ("cos(t)*sqrt(cos(t)^2)", "sin(t)*sqrt(sin(t)^2)"),
    // 29. Euler spiral
    (
        "1.2*(t - 3.14159265)/sqrt((t - 3.14159265)^2 + 0.000000000001)*(0.5 + (1 + 0.8843*sqrt((t - 3.14159265)^2))/(2 + 1.7112*sqrt((t - 3.14159265)^2) + 2.8305*(t - 3.14159265)^2)*sin(1.4324*(t - 3.14159265)^2) - cos(1.4324*(t - 3.14159265)^2)/(2 + 3.9553*sqrt((t - 3.14159265)^2) + 3.1843*(t - 3.14159265)^2 + 5.8082*sqrt((t - 3.14159265)^2)^3))",
        "1.2*(t - 3.14159265)/sqrt((t - 3.14159265)^2 + 0.000000000001)*(0.5 - (1 + 0.8843*sqrt((t - 3.14159265)^2))/(2 + 1.7112*sqrt((t - 3.14159265)^2) + 2.8305*(t - 3.14159265)^2)*cos(1.4324*(t - 3.14159265)^2) - sin(1.4324*(t - 3.14159265)^2)/(2 + 3.9553*sqrt((t - 3.14159265)^2) + 3.1843*(t - 3.14159265)^2 + 5.8082*sqrt((t - 3.14159265)^2)^3))",
    ),
    // 30. Logarithmic spiral
    (
        "2.71828183^(0.6*t - 3.769911)*cos(4*t)",
        "2.71828183^(0.6*t - 3.769911)*sin(4*t)",
    ),
    // 31. Involute of a circle
    (
        "(cos(6*t) + 6*t*sin(6*t))/37.8",
        "(sin(6*t) - 6*t*cos(6*t))/37.8",
    ),
    // 32. Cycloid
    ("(t - sin(t))/3.14159265 - 1", "(cos(t) - 1)/3.14159265"),
];
