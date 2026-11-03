pub mod palette;

use egui::Color32;
pub use palette::{ColorTheme, PHOSPHOR_BRIGHT, PHOSPHOR_DIM, PHOSPHOR_LEAD, PHOSPHOR_MID};

pub struct ThemeManager {
    themes: Vec<ColorTheme>,
    current_index: usize,
}

impl ThemeManager {
    pub fn new(initial_id: &str) -> Self {
        let themes = vec![
            ColorTheme {
                id: "cyberpunk",
                name: "Cyberpunk Neon",
                primary: Color32::from_rgb(255, 0, 127), // Neon Pink
                secondary: Color32::from_rgb(0, 240, 255), // Electric Cyan
                accent: Color32::from_rgb(255, 230, 0),  // Bright Yellow
                background: Color32::from_rgb(10, 10, 18), // Deep Cyber Void
                surface: Color32::from_rgba_premultiplied(20, 20, 35, 200),
                glow: Color32::from_rgba_premultiplied(0, 240, 255, 120),
                text: Color32::from_rgb(240, 240, 255),
                gradient_stops: vec![
                    Color32::from_rgb(255, 0, 127),
                    Color32::from_rgb(150, 0, 255),
                    Color32::from_rgb(0, 240, 255),
                    Color32::from_rgb(255, 230, 0),
                ],
            },
            ColorTheme {
                id: "modern",
                name: "Modern Indigo",
                primary: Color32::from_rgb(99, 102, 241), // Indigo
                secondary: Color32::from_rgb(6, 182, 212), // Cyan
                accent: Color32::from_rgb(168, 85, 247),  // Purple
                background: Color32::from_rgb(15, 23, 42), // Slate dark
                surface: Color32::from_rgba_premultiplied(30, 41, 59, 200),
                glow: Color32::from_rgba_premultiplied(99, 102, 241, 100),
                text: Color32::from_rgb(248, 250, 252),
                gradient_stops: vec![
                    Color32::from_rgb(99, 102, 241),
                    Color32::from_rgb(168, 85, 247),
                    Color32::from_rgb(6, 182, 212),
                ],
            },
            ColorTheme {
                id: "synthwave",
                name: "Synthwave 80s",
                primary: Color32::from_rgb(255, 20, 147), // Deep Pink
                secondary: Color32::from_rgb(255, 140, 0), // Dark Orange
                accent: Color32::from_rgb(0, 255, 255),   // Cyan
                background: Color32::from_rgb(18, 10, 28), // Outrun purple
                surface: Color32::from_rgba_premultiplied(36, 18, 54, 200),
                glow: Color32::from_rgba_premultiplied(255, 20, 147, 120),
                text: Color32::from_rgb(255, 240, 245),
                gradient_stops: vec![
                    Color32::from_rgb(255, 20, 147),
                    Color32::from_rgb(255, 69, 0),
                    Color32::from_rgb(255, 215, 0),
                    Color32::from_rgb(0, 255, 255),
                ],
            },
            ColorTheme {
                id: "aurora",
                name: "Aurora Borealis",
                primary: Color32::from_rgb(0, 255, 135), // Aurora Green
                secondary: Color32::from_rgb(96, 239, 255), // Cyan Sky
                accent: Color32::from_rgb(180, 120, 255), // Violet
                background: Color32::from_rgb(8, 20, 24), // Arctic Night
                surface: Color32::from_rgba_premultiplied(16, 36, 44, 200),
                glow: Color32::from_rgba_premultiplied(0, 255, 135, 110),
                text: Color32::from_rgb(230, 255, 245),
                gradient_stops: vec![
                    Color32::from_rgb(0, 255, 135),
                    Color32::from_rgb(96, 239, 255),
                    Color32::from_rgb(180, 120, 255),
                ],
            },
            ColorTheme {
                id: "spectre",
                name: "Spectre Ultraviolet",
                primary: Color32::from_rgb(121, 40, 202), // Ultraviolet
                secondary: Color32::from_rgb(0, 223, 216), // Bright Cyan
                accent: Color32::from_rgb(255, 0, 128),   // Magenta
                background: Color32::from_rgb(12, 10, 20),
                surface: Color32::from_rgba_premultiplied(26, 20, 42, 200),
                glow: Color32::from_rgba_premultiplied(121, 40, 202, 120),
                text: Color32::from_rgb(245, 240, 255),
                gradient_stops: vec![
                    Color32::from_rgb(121, 40, 202),
                    Color32::from_rgb(255, 0, 128),
                    Color32::from_rgb(0, 223, 216),
                ],
            },
            ColorTheme {
                id: "fire",
                name: "Fire & Ember",
                primary: Color32::from_rgb(255, 69, 0), // Red Orange
                secondary: Color32::from_rgb(255, 215, 0), // Gold
                accent: Color32::from_rgb(255, 0, 0),   // Pure Red
                background: Color32::from_rgb(20, 8, 8), // Ash Charcoal
                surface: Color32::from_rgba_premultiplied(40, 16, 16, 200),
                glow: Color32::from_rgba_premultiplied(255, 69, 0, 120),
                text: Color32::from_rgb(255, 240, 230),
                gradient_stops: vec![
                    Color32::from_rgb(139, 0, 0),
                    Color32::from_rgb(255, 69, 0),
                    Color32::from_rgb(255, 165, 0),
                    Color32::from_rgb(255, 235, 100),
                ],
            },
            ColorTheme {
                id: "ocean",
                name: "Ocean Depths",
                primary: Color32::from_rgb(0, 180, 216), // Deep Cyan
                secondary: Color32::from_rgb(144, 224, 239), // Light Aqua
                accent: Color32::from_rgb(3, 4, 94),     // Dark Navy
                background: Color32::from_rgb(5, 15, 30),
                surface: Color32::from_rgba_premultiplied(10, 30, 60, 200),
                glow: Color32::from_rgba_premultiplied(0, 180, 216, 110),
                text: Color32::from_rgb(235, 250, 255),
                gradient_stops: vec![
                    Color32::from_rgb(3, 4, 94),
                    Color32::from_rgb(0, 119, 182),
                    Color32::from_rgb(0, 180, 216),
                    Color32::from_rgb(144, 224, 239),
                ],
            },
            ColorTheme {
                id: "sunset",
                name: "Sunset Glow",
                primary: Color32::from_rgb(255, 65, 108), // Coral
                secondary: Color32::from_rgb(255, 75, 43), // Amber
                accent: Color32::from_rgb(114, 9, 183),   // Violet
                background: Color32::from_rgb(22, 10, 24),
                surface: Color32::from_rgba_premultiplied(45, 20, 50, 200),
                glow: Color32::from_rgba_premultiplied(255, 65, 108, 120),
                text: Color32::from_rgb(255, 245, 245),
                gradient_stops: vec![
                    Color32::from_rgb(114, 9, 183),
                    Color32::from_rgb(255, 65, 108),
                    Color32::from_rgb(255, 75, 43),
                ],
            },
            ColorTheme {
                id: "aesthetic",
                name: "Aesthetic Pastel",
                primary: Color32::from_rgb(216, 180, 226), // Soft Lavender
                secondary: Color32::from_rgb(255, 182, 193), // Pastel Pink
                accent: Color32::from_rgb(168, 230, 207),  // Mint
                background: Color32::from_rgb(24, 20, 28),
                surface: Color32::from_rgba_premultiplied(48, 40, 56, 200),
                glow: Color32::from_rgba_premultiplied(216, 180, 226, 90),
                text: Color32::from_rgb(250, 240, 255),
                gradient_stops: vec![
                    Color32::from_rgb(216, 180, 226),
                    Color32::from_rgb(255, 182, 193),
                    Color32::from_rgb(168, 230, 207),
                ],
            },
            ColorTheme {
                id: "hollow_knight",
                name: "Hollow Knight Abyss",
                primary: Color32::from_rgb(76, 201, 240), // Soul Blue
                secondary: Color32::from_rgb(224, 242, 254), // Pale Mask White
                accent: Color32::from_rgb(30, 58, 138),   // Deep Abyss
                background: Color32::from_rgb(8, 10, 18), // Ancient Basin
                surface: Color32::from_rgba_premultiplied(18, 24, 40, 210),
                glow: Color32::from_rgba_premultiplied(76, 201, 240, 130),
                text: Color32::from_rgb(240, 248, 255),
                gradient_stops: vec![
                    Color32::from_rgb(15, 23, 42),
                    Color32::from_rgb(30, 58, 138),
                    Color32::from_rgb(76, 201, 240),
                    Color32::from_rgb(224, 242, 254),
                ],
            },
            ColorTheme {
                id: "silksong",
                name: "Silksong Scarlet",
                primary: Color32::from_rgb(230, 57, 70), // Silk Scarlet
                secondary: Color32::from_rgb(244, 162, 97), // Hornet Amber
                accent: Color32::from_rgb(100, 20, 30),  // Ash Burgundy
                background: Color32::from_rgb(22, 10, 12),
                surface: Color32::from_rgba_premultiplied(45, 20, 25, 210),
                glow: Color32::from_rgba_premultiplied(230, 57, 70, 120),
                text: Color32::from_rgb(255, 245, 240),
                gradient_stops: vec![
                    Color32::from_rgb(70, 15, 20),
                    Color32::from_rgb(230, 57, 70),
                    Color32::from_rgb(244, 162, 97),
                ],
            },
            ColorTheme {
                id: "city_of_tears",
                name: "City of Tears Dusk",
                primary: Color32::from_rgb(42, 157, 143), // Rain Teal
                secondary: Color32::from_rgb(224, 251, 252), // Droplet Shimmer
                accent: Color32::from_rgb(38, 70, 83),    // Gothic Slate
                background: Color32::from_rgb(10, 18, 24),
                surface: Color32::from_rgba_premultiplied(22, 38, 50, 210),
                glow: Color32::from_rgba_premultiplied(42, 157, 143, 110),
                text: Color32::from_rgb(235, 248, 252),
                gradient_stops: vec![
                    Color32::from_rgb(20, 35, 45),
                    Color32::from_rgb(38, 70, 83),
                    Color32::from_rgb(42, 157, 143),
                    Color32::from_rgb(224, 251, 252),
                ],
            },
            ColorTheme {
                id: "matrix_retro",
                name: "Matrix Retro",
                primary: PHOSPHOR_BRIGHT,
                secondary: PHOSPHOR_LEAD,
                accent: PHOSPHOR_MID,
                background: Color32::from_rgb(2, 10, 4),
                surface: Color32::from_rgba_premultiplied(8, 28, 12, 210),
                glow: Color32::from_rgba_premultiplied(51, 255, 51, 110),
                text: PHOSPHOR_LEAD,
                gradient_stops: vec![PHOSPHOR_DIM, PHOSPHOR_MID, PHOSPHOR_BRIGHT, PHOSPHOR_LEAD],
            },
            ColorTheme {
                id: "kintsugi",
                name: "Kintsugi Obsidian",
                primary: Color32::from_rgb(245, 184, 56), // Burnished Gold
                secondary: Color32::from_rgb(224, 120, 34), // Molten Amber
                accent: Color32::from_rgb(255, 240, 166), // Pale Gold
                background: Color32::from_rgb(10, 9, 12), // Obsidian
                surface: Color32::from_rgba_premultiplied(22, 20, 27, 210),
                glow: Color32::from_rgba_premultiplied(255, 158, 27, 120),
                text: Color32::from_rgb(253, 246, 226),
                gradient_stops: vec![
                    Color32::from_rgb(59, 34, 11),
                    Color32::from_rgb(184, 101, 24),
                    Color32::from_rgb(245, 184, 56),
                    Color32::from_rgb(255, 245, 194),
                ],
            },
            ColorTheme {
                id: "botanical_noir",
                name: "Botanical Noir",
                primary: Color32::from_rgb(127, 224, 162), // Leaf Green
                secondary: Color32::from_rgb(67, 189, 176), // Fern Teal
                accent: Color32::from_rgb(240, 217, 130),  // Pollen
                background: Color32::from_rgb(11, 23, 19), // Night Forest
                surface: Color32::from_rgba_premultiplied(21, 42, 32, 210),
                glow: Color32::from_rgba_premultiplied(138, 255, 176, 110),
                text: Color32::from_rgb(243, 248, 233),
                gradient_stops: vec![
                    Color32::from_rgb(67, 189, 176),
                    Color32::from_rgb(127, 224, 162),
                    Color32::from_rgb(194, 226, 124),
                    Color32::from_rgb(240, 217, 130),
                ],
            },
        ];

        let current_index = themes.iter().position(|t| t.id == initial_id).unwrap_or(0);

        Self {
            themes,
            current_index,
        }
    }

    pub fn current(&self) -> &ColorTheme {
        &self.themes[self.current_index]
    }

    pub fn current_id(&self) -> &str {
        self.themes[self.current_index].id
    }

    pub fn set_by_id(&mut self, id: &str) -> bool {
        if let Some(idx) = self.themes.iter().position(|t| t.id == id) {
            self.current_index = idx;
            true
        } else {
            false
        }
    }

    pub fn next(&mut self) {
        self.current_index = (self.current_index + 1) % self.themes.len();
    }

    pub fn prev(&mut self) {
        if self.current_index == 0 {
            self.current_index = self.themes.len() - 1;
        } else {
            self.current_index -= 1;
        }
    }

    pub fn all(&self) -> &[ColorTheme] {
        &self.themes
    }
}
