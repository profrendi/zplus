//! ZFPlus: the photo editor's model: the picture being edited, its tools and
//! everything placed on it. ZapFast's own, simpler editor keeps its types in
//! `model`; the two share only the crop, the source and nothing drawn, so a
//! change to either never touches the other. The window is
//! `ui::plus_editor`, what it writes `backend::plus_picture`.

use crate::model::{PictureCrop, PictureSource};

/// A staged picture on its way to being cropped and sent.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureEdit {
    /// The staged attachment it replaces, named rather than numbered, so that
    /// removing another attachment cannot point it at a different picture.
    pub target: crate::app::AttachmentId,
    pub source: PictureSource,
    /// The source picture's own size, before any turn.
    pub width: u32,
    pub height: u32,
    pub crop: PictureCrop,
    /// Quarter turns clockwise already applied to the source.
    pub turns: u8,
    /// ZFPlus: what was drawn on it, oldest first.
    pub marks: Vec<Mark>,
    /// ZFPlus: the marks as they were before each change, newest last, for
    /// Undo; and as they were before each Undo, for Redo. A whole list each
    /// time, so moving, recolouring and deleting undo as drawing does.
    pub history: Vec<Vec<Mark>>,
    pub future: Vec<Vec<Mark>>,
    /// ZFPlus: the editor's tool, colour, line width, fill and font.
    pub tool: MarkTool,
    pub color: [u8; 4],
    pub stroke: MarkStroke,
    pub fill: Option<[u8; 4]>,
    pub font: MarkFont,
    /// ZFPlus: whether new text gets a box drawn round it.
    pub text_box: bool,
    /// ZFPlus: the word art style new text takes.
    pub art: WordArt,
    /// ZFPlus: the size, emphasis and look new text takes.
    pub text_style: TextStyle,
    /// ZFPlus: a grid's ground (none shows the photo between the boxes) and
    /// whether its boxes are outlined.
    pub grid_ground: Option<[u8; 4]>,
    pub grid_lines: bool,
    /// ZFPlus: the mark picked with the Move tool, to move, resize, recolour
    /// or delete, by its place in `marks`.
    pub selected: Option<usize>,
    /// ZFPlus: text being typed, before it becomes a mark.
    pub writing: Option<Writing>,
}

/// ZFPlus: text being typed in the picture editor.
#[derive(Clone, Debug, PartialEq)]
pub struct Writing {
    pub text: String,
    /// Where its middle goes, in the picture's own proportions.
    pub center: [f32; 2],
    /// The text mark it replaces, when an existing one is being changed.
    pub replaces: Option<usize>,
}

/// ZFPlus: how tall a line of new text is, as a share of the picture's
/// shorter side.
pub const TEXT_LINE_SHARE: f32 = 0.07;
/// ZFPlus: how wide a new emoji, sticker or GIF picture is, as a share of the
/// picture's shorter side.
pub const STAMP_SHARE: f32 = 0.25;

/// ZFPlus: the picture editor's tools: the crop, picking what is already
/// there, and what can be added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkTool {
    #[default]
    Crop,
    /// Picks a mark to move, resize, recolour or delete.
    Select,
    Pen,
    /// A wide see-through stroke, for marking words.
    Highlighter,
    Line,
    Arrow,
    Rectangle,
    RoundedRectangle,
    Ellipse,
    /// Hides what is under it behind large squares of its own colours.
    Pixelate,
    Text,
    /// An emoji, a sticker or a GIF's picture, placed as a picture.
    Stamp,
}

impl MarkTool {
    /// Whether the tool draws a closed shape, which can be filled.
    pub fn is_shape(self) -> bool {
        matches!(
            self,
            MarkTool::Rectangle | MarkTool::RoundedRectangle | MarkTool::Ellipse
        )
    }

    /// Whether the tool draws a line of a chosen width.
    pub fn has_width(self) -> bool {
        matches!(
            self,
            MarkTool::Pen
                | MarkTool::Highlighter
                | MarkTool::Line
                | MarkTool::Arrow
                | MarkTool::Rectangle
                | MarkTool::RoundedRectangle
                | MarkTool::Ellipse
        )
    }
}

/// How much of a highlighter's colour covers what is under it, of 255.
const HIGHLIGHTER_ALPHA: u16 = 102;

/// ZFPlus: the four line widths the editor offers, as WhatsApp's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkStroke {
    Thin,
    #[default]
    Medium,
    Thick,
    Heavy,
}

impl MarkStroke {
    pub const ALL: [MarkStroke; 4] = [
        MarkStroke::Thin,
        MarkStroke::Medium,
        MarkStroke::Thick,
        MarkStroke::Heavy,
    ];

    /// The width as a share of the picture's shorter side.
    pub fn share(self) -> f32 {
        match self {
            MarkStroke::Thin => 0.004,
            MarkStroke::Medium => 0.008,
            MarkStroke::Thick => 0.015,
            MarkStroke::Heavy => 0.026,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            MarkStroke::Thin => "Thin",
            MarkStroke::Medium => "Medium",
            MarkStroke::Thick => "Thick",
            MarkStroke::Heavy => "Extra thick",
        }
    }
}

/// ZFPlus: the type styles text can be written in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarkFont {
    #[default]
    Sans,
    Serif,
    Bold,
    Script,
    Mono,
    // ZFPlus: more typefaces, as on most computers.
    Calibri,
    Cambria,
    Verdana,
    Tahoma,
    Trebuchet,
    Garamond,
    Palatino,
    Narrow,
    Handwriting,
    Display,
}

impl MarkFont {
    pub const ALL: [MarkFont; 15] = [
        MarkFont::Sans,
        MarkFont::Serif,
        MarkFont::Bold,
        MarkFont::Script,
        MarkFont::Mono,
        MarkFont::Calibri,
        MarkFont::Cambria,
        MarkFont::Verdana,
        MarkFont::Tahoma,
        MarkFont::Trebuchet,
        MarkFont::Garamond,
        MarkFont::Palatino,
        MarkFont::Narrow,
        MarkFont::Handwriting,
        MarkFont::Display,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MarkFont::Sans => "Sans",
            MarkFont::Serif => "Serif",
            MarkFont::Bold => "Bold",
            MarkFont::Script => "Script",
            MarkFont::Mono => "Mono",
            MarkFont::Calibri => "Calibri",
            MarkFont::Cambria => "Cambria",
            MarkFont::Verdana => "Verdana",
            MarkFont::Tahoma => "Tahoma",
            MarkFont::Trebuchet => "Trebuchet",
            MarkFont::Garamond => "Garamond",
            MarkFont::Palatino => "Palatino",
            MarkFont::Narrow => "Narrow",
            MarkFont::Handwriting => "Handwriting",
            MarkFont::Display => "Display",
        }
    }
}

/// ZFPlus: a picture placed on the photo: written text, an emoji, a sticker
/// or a GIF's picture, as straight RGBA. The editor shows these very pixels
/// and the picture sent gets them, so what is seen is what is sent.
#[derive(Clone, PartialEq, Eq)]
pub struct StampImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for StampImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "StampImage({}x{})", self.width, self.height)
    }
}

/// ZFPlus: what a text mark says and how, to change it later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkText {
    pub text: String,
    pub font: MarkFont,
    pub color: [u8; 4],
    pub fill: Option<[u8; 4]>,
    /// A border round the text, in its colour.
    pub boxed: bool,
    /// ZFPlus: the word art style its letters are drawn in.
    pub art: WordArt,
    /// ZFPlus: size, bold, italic, underline, strikethrough, and the fill,
    /// outline and effects of its letters.
    pub style: TextStyle,
}

/// ZFPlus: how text is set, as a word processor offers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextStyle {
    /// In points; 28 is the editor's usual size.
    pub size: u16,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub look: TextLook,
    pub align: TextAlign,
    pub list: TextList,
}

/// ZFPlus: how lines of text line up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
    Justify,
}

/// ZFPlus: lines as a list: bullets, numbers, or numbers by level (a line
/// starting with a tab or two spaces per level goes one deeper).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextList {
    #[default]
    None,
    Bullets,
    Numbers,
    Multilevel,
}

impl TextList {
    /// The lines of `text` with their bullets or numbers in front.
    pub fn apply(self, text: &str) -> String {
        if self == TextList::None {
            return text.to_owned();
        }
        let mut counters = [0u32; 6];
        text.lines()
            .map(|line| {
                if line.trim().is_empty() {
                    return String::new();
                }
                let spaces: usize = line
                    .chars()
                    .take_while(|c| c.is_whitespace())
                    .map(|c| if c == '\t' { 2 } else { 1 })
                    .sum();
                let level = (spaces / 2).min(5);
                let words = line.trim_start();
                counters[level] += 1;
                for deeper in counters.iter_mut().skip(level + 1) {
                    *deeper = 0;
                }
                let indent = "    ".repeat(level);
                let mark = match self {
                    TextList::Bullets => ["•", "◦", "▪"][level % 3].to_owned(),
                    TextList::Numbers => format!("{}.", counters[level]),
                    _ => {
                        let parts: Vec<String> = counters[..=level]
                            .iter()
                            .map(|count| count.max(&1).to_string())
                            .collect();
                        format!("{}.", parts.join("."))
                    }
                };
                format!("{indent}{mark} {words}")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            size: TEXT_SIZE,
            bold: false,
            italic: false,
            underline: false,
            strike: false,
            look: TextLook::default(),
            align: TextAlign::Center,
            list: TextList::None,
        }
    }
}

/// ZFPlus: the text size the editor starts with, and the sizes it offers.
pub const TEXT_SIZE: u16 = 28;
pub const TEXT_SIZES: [u16; 14] = [8, 10, 12, 14, 18, 24, 28, 36, 48, 60, 72, 96, 120, 144];

/// ZFPlus: how letters are filled: their own colour, a gradient to a
/// second colour, the rainbow, or not at all (only the outline).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextFill {
    #[default]
    Solid,
    /// Solid in a colour of its own, not the text's.
    Color([u8; 4]),
    Gradient([u8; 4]),
    Rainbow,
    None,
}

/// ZFPlus: Text Fill, Text Outline and Text Effects, as in Office.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextLook {
    pub fill: TextFill,
    pub outline: Option<[u8; 4]>,
    /// The outline's weight, 1 to 10.
    pub outline_width: u8,
    pub shadow: bool,
    pub glow: Option<[u8; 4]>,
    pub reflection: bool,
    pub extrude: bool,
}

/// ZFPlus: word art: how a text's letters are drawn, in its colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WordArt {
    /// Plain letters.
    #[default]
    Plain,
    /// A thick contrasting outline and a shadow.
    Outline,
    /// Light to dark, top to bottom, outlined.
    Gradient,
    /// Letters standing out in depth.
    Extruded,
    /// A glow round white letters.
    Neon,
    /// The colours of the rainbow across, outlined in white.
    Rainbow,
    /// Only the outline.
    Hollow,
    /// A reflection under the words.
    Mirror,
    /// Gold, light to dark.
    Gold,
    /// Silver, light to dark.
    Silver,
}

impl WordArt {
    pub const ALL: [WordArt; 10] = [
        WordArt::Plain,
        WordArt::Outline,
        WordArt::Gradient,
        WordArt::Extruded,
        WordArt::Neon,
        WordArt::Rainbow,
        WordArt::Hollow,
        WordArt::Mirror,
        WordArt::Gold,
        WordArt::Silver,
    ];

    pub fn name(self) -> &'static str {
        match self {
            WordArt::Plain => "Plain",
            WordArt::Outline => "Outline",
            WordArt::Gradient => "Gradient",
            WordArt::Extruded => "3D",
            WordArt::Neon => "Neon",
            WordArt::Rainbow => "Rainbow",
            WordArt::Hollow => "Hollow",
            WordArt::Mirror => "Reflection",
            WordArt::Gold => "Gold",
            WordArt::Silver => "Silver",
        }
    }

    /// The fill, outline and effects this style stands for, for text in
    /// `color`.
    pub fn look(self, color: [u8; 4]) -> TextLook {
        let shade = |share: f32| -> [u8; 4] {
            let blend = |channel: u8| (f32::from(channel) * (1.0 - share)).round() as u8;
            [blend(color[0]), blend(color[1]), blend(color[2]), color[3]]
        };
        let bright =
            0.299 * f32::from(color[0]) + 0.587 * f32::from(color[1]) + 0.114 * f32::from(color[2])
                > 150.0;
        let contrast = if bright {
            [20, 20, 20, 255]
        } else {
            [255, 255, 255, 255]
        };
        let plain = TextLook {
            outline_width: 3,
            ..TextLook::default()
        };
        match self {
            WordArt::Plain => plain,
            WordArt::Outline => TextLook {
                outline: Some(contrast),
                outline_width: 8,
                shadow: true,
                ..plain
            },
            WordArt::Gradient => TextLook {
                fill: TextFill::Gradient(shade(0.6)),
                outline: Some(shade(0.75)),
                outline_width: 4,
                ..plain
            },
            WordArt::Extruded => TextLook {
                outline: Some(shade(0.7)),
                outline_width: 2,
                extrude: true,
                ..plain
            },
            WordArt::Neon => TextLook {
                fill: TextFill::Color([255, 255, 255, 255]),
                outline: Some(color),
                outline_width: 3,
                glow: Some(color),
                ..plain
            },
            WordArt::Rainbow => TextLook {
                fill: TextFill::Rainbow,
                outline: Some([255, 255, 255, 255]),
                outline_width: 6,
                shadow: true,
                ..plain
            },
            WordArt::Hollow => TextLook {
                fill: TextFill::None,
                outline: Some(color),
                outline_width: 4,
                ..plain
            },
            WordArt::Mirror => TextLook {
                reflection: true,
                ..plain
            },
            WordArt::Gold => TextLook {
                fill: TextFill::Gradient([184, 134, 11, 255]),
                outline: Some([120, 82, 6, 255]),
                outline_width: 3,
                shadow: true,
                ..plain
            },
            WordArt::Silver => TextLook {
                fill: TextFill::Gradient([120, 124, 130, 255]),
                outline: Some([80, 84, 90, 255]),
                outline_width: 3,
                shadow: true,
                ..plain
            },
        }
    }
}

/// ZFPlus: a placed picture, and for text, the words it was made from.
#[derive(Clone, Debug)]
pub struct Stamp {
    pub image: std::sync::Arc<StampImage>,
    pub text: Option<MarkText>,
}

impl PartialEq for Stamp {
    fn eq(&self, other: &Self) -> bool {
        (std::sync::Arc::ptr_eq(&self.image, &other.image) || self.image == other.image)
            && self.text == other.text
    }
}

/// ZFPlus: the colours the editor offers, as WhatsApp's: red first.
pub const MARK_COLORS: [[u8; 4]; 6] = [
    [235, 64, 52, 255],
    [255, 204, 0, 255],
    [52, 199, 89, 255],
    [10, 132, 255, 255],
    [255, 255, 255, 255],
    [0, 0, 0, 255],
];

/// ZFPlus: something drawn on a picture before it is sent. Points are in the
/// turned picture's own proportions (0 to 1 across and down), so a mark
/// lands in the same place on the full picture as on the editor's copy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mark {
    pub tool: MarkTool,
    /// A pen's whole path; the two ends of a line, an arrow, or a shape's
    /// bounding box; a stamp's box, top left then bottom right.
    pub points: Vec<[f32; 2]>,
    pub color: [u8; 4],
    /// Line width as a share of the picture's shorter side.
    pub width: f32,
    /// ZFPlus: what a shape is filled with, under its outline.
    pub fill: Option<[u8; 4]>,
    /// ZFPlus: the picture of a text or stamp mark.
    pub stamp: Option<Stamp>,
    /// ZFPlus: how far it is turned clockwise about its box's middle, in
    /// degrees, on the picture as shown.
    pub angle: f32,
    /// ZFPlus: whether a placed picture is mirrored left to right.
    pub flipped: bool,
    /// ZFPlus: what part of a grid it is: 0 none, 1 its ground or an empty
    /// box, 2 the photo itself in the first box, 3 a picture put in a box.
    pub grid: u8,
}

/// ZFPlus: an empty grid box's fill and outline, which tell it from a
/// rectangle someone drew.
pub const GRID_SLOT_FILL: [u8; 4] = [226, 228, 232, 255];
/// ZFPlus: `Mark::grid` for the canvas a grid or free canvas lies on.
pub const CANVAS_GROUND: u8 = 4;
pub const GRID_SLOT_LINE: [u8; 4] = [180, 184, 190, 255];

/// ZFPlus: the editor's grids, for collages and comparisons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridLayout {
    /// ZFPlus: no boxes: the photo on a plain canvas, to move and size freely.
    Free,
    SideBySide,
    Stacked,
    ThreeAcross,
    FourSquare,
    BigAndTwo,
    SixSquare,
    NineSquare,
}

impl GridLayout {
    pub const ALL: [GridLayout; 8] = [
        GridLayout::Free,
        GridLayout::SideBySide,
        GridLayout::Stacked,
        GridLayout::ThreeAcross,
        GridLayout::FourSquare,
        GridLayout::BigAndTwo,
        GridLayout::SixSquare,
        GridLayout::NineSquare,
    ];

    pub fn name(self) -> &'static str {
        match self {
            GridLayout::Free => "Free canvas",
            GridLayout::SideBySide => "2 side by side",
            GridLayout::Stacked => "2 stacked",
            GridLayout::ThreeAcross => "3 across",
            GridLayout::FourSquare => "2 × 2",
            GridLayout::BigAndTwo => "1 large and 2",
            GridLayout::SixSquare => "3 × 2",
            GridLayout::NineSquare => "3 × 3",
        }
    }

    /// Each cell as left, top, right, bottom, from 0 to 1, in reading order.
    pub fn cells(self) -> Vec<[f32; 4]> {
        let even = |columns: usize, rows: usize| {
            let mut cells = Vec::new();
            for row in 0..rows {
                for column in 0..columns {
                    cells.push([
                        column as f32 / columns as f32,
                        row as f32 / rows as f32,
                        (column + 1) as f32 / columns as f32,
                        (row + 1) as f32 / rows as f32,
                    ]);
                }
            }
            cells
        };
        match self {
            GridLayout::Free => even(1, 1),
            GridLayout::SideBySide => even(2, 1),
            GridLayout::Stacked => even(1, 2),
            GridLayout::ThreeAcross => even(3, 1),
            GridLayout::FourSquare => even(2, 2),
            GridLayout::BigAndTwo => vec![
                [0.0, 0.0, 0.6, 1.0],
                [0.6, 0.0, 1.0, 0.5],
                [0.6, 0.5, 1.0, 1.0],
            ],
            GridLayout::SixSquare => even(3, 2),
            GridLayout::NineSquare => even(3, 3),
        }
    }
}

/// ZFPlus: the bit of `PictureEdit::turns` that mirrors the picture left to
/// right after its quarter turns. Carried in the same byte so every path the
/// turns already take carries the mirror too.
pub const PICTURE_MIRRORED: u8 = 4;

/// ZFPlus: `point` turned `degrees` clockwise about `center`, on a screen or
/// in pixels, where both directions use the same unit.
pub fn rotate_about(point: [f32; 2], center: [f32; 2], degrees: f32) -> [f32; 2] {
    if degrees == 0.0 {
        return point;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (x, y) = (point[0] - center[0], point[1] - center[1]);
    [center[0] + x * cos - y * sin, center[1] + x * sin + y * cos]
}

impl Mark {
    /// ZFPlus: whether the mark can be turned and mirrored as an object: all
    /// but the pixelated area, which hides what lies square under it.
    pub fn turnable(&self) -> bool {
        self.tool != MarkTool::Pixelate
    }

    /// ZFPlus: the middle of the mark's box, in the picture's proportions.
    pub fn center(&self) -> [f32; 2] {
        let [left, top, right, bottom] = self.bounds();
        [(left + right) / 2.0, (top + bottom) / 2.0]
    }

    /// ZFPlus: the same mark turned `degrees` more clockwise.
    pub fn rotated(&self, degrees: f32) -> Self {
        if !self.turnable() {
            return self.clone();
        }
        Self {
            angle: (self.angle + degrees).rem_euclid(360.0),
            ..self.clone()
        }
    }

    /// ZFPlus: the same mark mirrored left to right (or top to bottom) about
    /// its own middle, as it shows.
    pub fn mirrored(&self, vertical: bool) -> Self {
        if !self.turnable() {
            return self.clone();
        }
        // Top to bottom is left to right, then half a turn.
        if vertical {
            return self.mirrored(false).rotated(180.0);
        }
        let [cx, _] = self.center();
        let points = if self.stamp.is_some() || self.tool.is_shape() {
            self.points.clone()
        } else {
            self.points
                .iter()
                .map(|&[x, y]| [2.0 * cx - x, y])
                .collect()
        };
        Self {
            points,
            angle: (360.0 - self.angle).rem_euclid(360.0),
            flipped: if self.stamp.is_some() {
                !self.flipped
            } else {
                self.flipped
            },
            ..self.clone()
        }
    }

    /// ZFPlus: the same mark where the whole picture is mirrored left to
    /// right. A placed picture keeps reading the right way round, as it does
    /// when the picture turns; only where it sits moves.
    pub fn picture_mirrored(&self) -> Self {
        if self.stamp.is_some() {
            let [cx, _] = self.center();
            return self.moved([1.0 - 2.0 * cx, 0.0]);
        }
        Self {
            points: self.points.iter().map(|&[x, y]| [1.0 - x, y]).collect(),
            angle: (360.0 - self.angle).rem_euclid(360.0),
            ..self.clone()
        }
    }

    /// The box round the mark, `[left, top, right, bottom]`, in the
    /// picture's own proportions.
    pub fn bounds(&self) -> [f32; 4] {
        let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for &[x, y] in &self.points {
            bounds[0] = bounds[0].min(x);
            bounds[1] = bounds[1].min(y);
            bounds[2] = bounds[2].max(x);
            bounds[3] = bounds[3].max(y);
        }
        if self.points.is_empty() {
            [0.0; 4]
        } else {
            bounds
        }
    }

    /// The same mark moved by `delta`, in the picture's own proportions.
    pub fn moved(&self, delta: [f32; 2]) -> Self {
        Self {
            points: self
                .points
                .iter()
                .map(|&[x, y]| [x + delta[0], y + delta[1]])
                .collect(),
            ..self.clone()
        }
    }

    /// The same mark grown or shrunk by `factor` about its box's top left.
    pub fn scaled(&self, factor: f32) -> Self {
        // ZFPlus: a turned mark grows about its middle, so it stays where it
        // shows; an upright one from its top left, as its corner is dragged.
        let [left, top] = if self.angle == 0.0 {
            let [left, top, _, _] = self.bounds();
            [left, top]
        } else {
            self.center()
        };
        let factor = factor.max(0.05);
        Self {
            points: self
                .points
                .iter()
                .map(|&[x, y]| [left + (x - left) * factor, top + (y - top) * factor])
                .collect(),
            // A line grows with its mark, as a picture's does.
            width: if self.stamp.is_some() {
                self.width
            } else {
                (self.width * factor).clamp(0.001, 0.08)
            },
            ..self.clone()
        }
    }

    /// ZFPlus: an upright mark moved and stretched from the box `from` to
    /// the box `to` (each left, top, right, bottom): what dragging one of
    /// its eight handles does.
    pub fn refit(&self, from: [f32; 4], to: [f32; 4]) -> Self {
        let across = (to[2] - to[0]) / (from[2] - from[0]).max(1e-6);
        let down = (to[3] - to[1]) / (from[3] - from[1]).max(1e-6);
        Self {
            points: self
                .points
                .iter()
                .map(|&[x, y]| [to[0] + (x - from[0]) * across, to[1] + (y - from[1]) * down])
                .collect(),
            width: if self.stamp.is_some() {
                self.width
            } else {
                (self.width * across.abs().min(down.abs())).clamp(0.001, 0.08)
            },
            ..self.clone()
        }
    }

    /// ZFPlus: an upright mark stretched `across` times as wide and `down`
    /// times as tall from its top left, so a picture or text can take any
    /// shape.
    pub fn stretched(&self, across: f32, down: f32) -> Self {
        let [left, top, _, _] = self.bounds();
        let (across, down) = (across.max(0.05), down.max(0.05));
        Self {
            points: self
                .points
                .iter()
                .map(|&[x, y]| [left + (x - left) * across, top + (y - top) * down])
                .collect(),
            width: if self.stamp.is_some() {
                self.width
            } else {
                (self.width * across.min(down)).clamp(0.001, 0.08)
            },
            ..self.clone()
        }
    }

    /// Whether `at` touches the mark, within `reach` (both in points of the
    /// picture as it is shown, `size` being its size there).
    pub fn hits(&self, at: [f32; 2], size: [f32; 2], reach: f32) -> bool {
        // ZFPlus: a turned mark is hit where it shows: the point is turned
        // back about its middle, on the screen where both directions agree.
        let at = if self.angle == 0.0 {
            at
        } else {
            let center = self.center();
            let back = rotate_about(
                [at[0] * size[0], at[1] * size[1]],
                [center[0] * size[0], center[1] * size[1]],
                -self.angle,
            );
            [back[0] / size[0], back[1] / size[1]]
        };
        let screen = |[x, y]: [f32; 2]| [x * size[0], y * size[1]];
        let point = screen(at);
        let [left, top, right, bottom] = self.bounds();
        let (left, top) = (left * size[0], top * size[1]);
        let (right, bottom) = (right * size[0], bottom * size[1]);
        let inside = point[0] >= left - reach
            && point[0] <= right + reach
            && point[1] >= top - reach
            && point[1] <= bottom + reach;
        let reach = reach + self.line_width() * size[0].min(size[1]) / 2.0;
        match self.tool {
            MarkTool::Stamp | MarkTool::Text | MarkTool::Pixelate => inside,
            MarkTool::Rectangle | MarkTool::RoundedRectangle | MarkTool::Ellipse => {
                if self.fill.is_some() {
                    return inside;
                }
                // An outline is hit on its edge, not anywhere inside.
                let near_x = (point[0] - left).abs() <= reach || (point[0] - right).abs() <= reach;
                let near_y = (point[1] - top).abs() <= reach || (point[1] - bottom).abs() <= reach;
                let within_x = point[0] >= left - reach && point[0] <= right + reach;
                let within_y = point[1] >= top - reach && point[1] <= bottom + reach;
                if self.tool == MarkTool::Ellipse {
                    let (cx, cy) = ((left + right) / 2.0, (top + bottom) / 2.0);
                    let (rx, ry) = (
                        ((right - left) / 2.0).max(1.0),
                        ((bottom - top) / 2.0).max(1.0),
                    );
                    let along =
                        (((point[0] - cx) / rx).powi(2) + ((point[1] - cy) / ry).powi(2)).sqrt();
                    return (along - 1.0).abs() * rx.min(ry) <= reach;
                }
                (near_x && within_y) || (near_y && within_x)
            }
            MarkTool::Pen | MarkTool::Highlighter | MarkTool::Line | MarkTool::Arrow => {
                self.points
                    .windows(2)
                    .any(|pair| segment_distance(point, screen(pair[0]), screen(pair[1])) <= reach)
                    || (self.points.len() == 1
                        && segment_distance(point, screen(self.points[0]), screen(self.points[0]))
                            <= reach)
            }
            MarkTool::Crop | MarkTool::Select => false,
        }
    }

    /// The same mark on the picture turned a quarter, the way the picture
    /// itself turns.
    pub fn turned(&self, clockwise: bool) -> Self {
        Self {
            points: self
                .points
                .iter()
                .map(|&[x, y]| {
                    if clockwise {
                        [1.0 - y, x]
                    } else {
                        [y, 1.0 - x]
                    }
                })
                .collect(),
            ..self.clone()
        }
    }

    /// The same mark on the picture turned a quarter, with a placed picture
    /// kept upright: its middle goes round with the picture and its size on
    /// the picture stays. `aspect` is the picture's width over its height
    /// before the turn.
    pub fn turned_upright(&self, clockwise: bool, aspect: f32) -> Self {
        if self.stamp.is_none() {
            return self.turned(clockwise);
        }
        let [left, top, right, bottom] = self.bounds();
        let center = [(left + right) / 2.0, (top + bottom) / 2.0];
        let center = if clockwise {
            [1.0 - center[1], center[0]]
        } else {
            [center[1], 1.0 - center[0]]
        };
        let half = [
            (right - left) / 2.0 * aspect,
            (bottom - top) / 2.0 / aspect.max(f32::EPSILON),
        ];
        Self {
            points: vec![
                [center[0] - half[0], center[1] - half[1]],
                [center[0] + half[0], center[1] + half[1]],
            ],
            ..self.clone()
        }
    }

    /// How wide it is drawn, as a share of the picture's shorter side: a
    /// highlighter is wide enough to cover a line of words.
    pub fn line_width(&self) -> f32 {
        if self.tool == MarkTool::Highlighter {
            self.width * 3.0
        } else {
            self.width
        }
    }

    /// The colour it is drawn in: a highlighter lets what is under it show.
    pub fn line_color(&self) -> [u8; 4] {
        let [r, g, b, a] = self.color;
        if self.tool == MarkTool::Highlighter {
            [r, g, b, (u16::from(a) * HIGHLIGHTER_ALPHA / 255) as u8]
        } else {
            self.color
        }
    }

    /// A pen or highlighter stroke that is almost straight, as a straight
    /// line: nothing in
    /// it strays from the line between its ends by more than a twentieth of
    /// that line's length. Anything else stays as drawn.
    pub fn straightened(self) -> Self {
        let freehand = matches!(self.tool, MarkTool::Pen | MarkTool::Highlighter);
        if !freehand || self.points.len() < 3 {
            return self;
        }
        let (Some(&first), Some(&last)) = (self.points.first(), self.points.last()) else {
            return self;
        };
        let (dx, dy) = (last[0] - first[0], last[1] - first[1]);
        let length = (dx * dx + dy * dy).sqrt();
        if length < 0.03 {
            return self;
        }
        let strays = self.points.iter().any(|&[x, y]| {
            ((x - first[0]) * dy - (y - first[1]) * dx).abs() / length > length / 20.0
        });
        if strays {
            return self;
        }
        Self {
            tool: match self.tool {
                MarkTool::Highlighter => MarkTool::Highlighter,
                _ => MarkTool::Line,
            },
            points: vec![first, last],
            ..self
        }
    }
}

/// The distance from `point` to the segment from `a` to `b`.
fn segment_distance(point: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let t = if length <= f32::EPSILON {
        0.0
    } else {
        (((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / length).clamp(0.0, 1.0)
    };
    let (x, y) = (a[0] + t * dx - point[0], a[1] + t * dy - point[1]);
    (x * x + y * y).sqrt()
}

/// ZFPlus: where a line or a shape ends with Shift held, in the picture's
/// own proportions (`aspect` is its width over its height): a line or an
/// arrow at the nearest eighth of a turn, a rectangle or an ellipse square.
pub fn snapped(tool: MarkTool, start: [f32; 2], end: [f32; 2], aspect: f32) -> [f32; 2] {
    // Measured in points of the picture, where a square is square.
    let (dx, dy) = ((end[0] - start[0]) * aspect, end[1] - start[1]);
    match tool {
        MarkTool::Line | MarkTool::Arrow => {
            let length = (dx * dx + dy * dy).sqrt();
            let step = std::f32::consts::FRAC_PI_4;
            let angle = (dy.atan2(dx) / step).round() * step;
            [
                start[0] + length * angle.cos() / aspect,
                start[1] + length * angle.sin(),
            ]
        }
        MarkTool::Rectangle
        | MarkTool::RoundedRectangle
        | MarkTool::Ellipse
        | MarkTool::Pixelate => {
            let side = dx.abs().max(dy.abs());
            [
                start[0] + side.copysign(dx) / aspect,
                start[1] + side.copysign(dy),
            ]
        }
        _ => end,
    }
}

impl PictureEdit {
    /// A whole, unturned picture from a staged attachment.
    pub fn new(
        target: crate::app::AttachmentId,
        source: PictureSource,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            target,
            source,
            width: width.max(1),
            height: height.max(1),
            crop: PictureCrop::full(width, height),
            turns: 0,
            marks: Vec::new(),
            history: Vec::new(),
            future: Vec::new(),
            tool: MarkTool::default(),
            color: MARK_COLORS[0],
            stroke: MarkStroke::default(),
            fill: None,
            font: MarkFont::default(),
            text_box: false,
            art: WordArt::Plain,
            text_style: TextStyle::default(),
            grid_ground: Some([255, 255, 255, 255]),
            grid_lines: true,
            selected: None,
            writing: None,
        }
    }

    /// ZFPlus: adds a finished mark; it can no longer redo what was undone.
    pub fn drawn(mut self, mark: Mark) -> Self {
        self.change(|marks| marks.push(mark));
        self
    }

    /// ZFPlus: changes the marks so that Undo can take the change back.
    pub fn change(&mut self, change: impl FnOnce(&mut Vec<Mark>)) {
        let before = self.marks.clone();
        change(&mut self.marks);
        if self.marks != before {
            self.history.push(before);
            self.future.clear();
        }
        if self.selected.is_some_and(|at| at >= self.marks.len()) {
            self.selected = None;
        }
    }

    /// ZFPlus: the box, `[left, top, right, bottom]` in the picture's own
    /// proportions, for a picture of `image`'s size centred on `center`,
    /// `scale` picture pixels for each of its pixels.
    fn stamp_box(&self, image: &StampImage, center: [f32; 2], scale: f32) -> Vec<[f32; 2]> {
        let (wide, tall) = self.displayed_size();
        let half = [
            image.width as f32 * scale / wide.max(1) as f32 / 2.0,
            image.height as f32 * scale / tall.max(1) as f32 / 2.0,
        ];
        vec![
            [center[0] - half[0], center[1] - half[1]],
            [center[0] + half[0], center[1] + half[1]],
        ]
    }

    /// ZFPlus: lays a grid over what is shown, for a collage or a side by
    /// side comparison: a white ground, the photo itself (`original`, as
    /// shown) fitted in the first cell, and grey boxes to fill with
    /// pictures. Everything in it stays an object to move, resize or turn.
    pub fn apply_grid(&mut self, layout: GridLayout, original: Option<StampImage>) {
        let (wide, tall) = self.displayed_size();
        let (wide_f, tall_f) = (wide.max(1) as f32, tall.max(1) as f32);
        let crop = self.crop;
        let area = [
            crop.x as f32 / wide_f,
            crop.y as f32 / tall_f,
            (crop.x + crop.width) as f32 / wide_f,
            (crop.y + crop.height) as f32 / tall_f,
        ];
        // The gap, the same on screen across and down.
        let gap_px = crop.width.min(crop.height) as f32 * 0.02;
        let gap = [gap_px / wide_f, gap_px / tall_f];
        // A grid there before gives way, and the pictures put in its boxes
        // move into the new one, in order.
        let mut kept: Vec<std::sync::Arc<StampImage>> = self
            .marks
            .iter()
            .filter(|mark| mark.grid == 3)
            .filter_map(|mark| {
                mark.stamp
                    .as_ref()
                    .map(|stamp| std::sync::Arc::clone(&stamp.image))
            })
            .collect();
        kept.reverse();
        let mut marks = Vec::new();
        // ZFPlus: the grid lies on a canvas of its own, white unless a
        // colour is picked, so the photo never shows behind its boxes: the
        // photo is one of the pictures on it, moved and sized like them.
        {
            marks.push(self.canvas_ground(area));
        }
        let slot_line = if self.grid_lines {
            GRID_SLOT_LINE
        } else {
            GRID_SLOT_FILL
        };
        let original = original.map(std::sync::Arc::new);
        let mut first_empty = None;
        for (index, cell) in layout.cells().iter().enumerate() {
            let left = area[0] + (area[2] - area[0]) * cell[0] + gap[0];
            let top = area[1] + (area[3] - area[1]) * cell[1] + gap[1];
            let right = area[0] + (area[2] - area[0]) * cell[2] - gap[0];
            let bottom = area[1] + (area[3] - area[1]) * cell[3] - gap[1];
            let slot = [left, top, right.max(left + 0.01), bottom.max(top + 0.01)];
            let picture = match (&original, index) {
                (Some(image), 0) => Some((std::sync::Arc::clone(image), 2)),
                _ => kept.pop().map(|image| (image, 3)),
            };
            // On a free canvas the photo starts smaller, in the middle, with
            // the canvas round it to move it on.
            let slot = if layout == GridLayout::Free {
                let (cx, cy) = ((slot[0] + slot[2]) / 2.0, (slot[1] + slot[3]) / 2.0);
                let (hx, hy) = ((slot[2] - slot[0]) * 0.33, (slot[3] - slot[1]) * 0.33);
                [cx - hx, cy - hy, cx + hx, cy + hy]
            } else {
                slot
            };
            match picture {
                Some((image, part)) => {
                    let mut mark = self.fitted_picture(image, slot);
                    mark.grid = part;
                    marks.push(mark);
                }
                None => {
                    first_empty.get_or_insert(marks.len());
                    marks.push(Mark {
                        tool: MarkTool::Rectangle,
                        points: vec![[slot[0], slot[1]], [slot[2], slot[3]]],
                        color: slot_line,
                        width: 0.003,
                        fill: Some(GRID_SLOT_FILL),
                        grid: 1,
                        ..Mark::default()
                    });
                }
            }
        }
        self.change(|existing| {
            existing.retain(|mark| mark.grid == 0);
            existing.extend(marks);
        });
        let base = self
            .marks
            .iter()
            .position(|mark| mark.grid != 0)
            .unwrap_or(0);
        self.tool = MarkTool::Select;
        self.selected = first_empty.map(|at| base + at);
    }

    /// ZFPlus: the canvas a grid or free canvas lies on, filling `area`:
    /// white unless a colour is picked. The photo is not drawn under it.
    fn canvas_ground(&self, area: [f32; 4]) -> Mark {
        let ground = self.grid_ground.unwrap_or([255, 255, 255, 255]);
        Mark {
            tool: MarkTool::Rectangle,
            points: vec![[area[0], area[1]], [area[2], area[3]]],
            color: ground,
            width: 0.002,
            fill: Some(ground),
            grid: CANVAS_GROUND,
            ..Mark::default()
        }
    }

    /// ZFPlus: the canvas's colour, when the picture is a canvas (a grid
    /// or a free canvas) rather than the photo with marks on it.
    pub fn canvas(&self) -> Option<[u8; 4]> {
        self.marks
            .iter()
            .find(|mark| mark.grid == CANVAS_GROUND)
            .map(|mark| mark.fill.unwrap_or([255, 255, 255, 255]))
    }

    /// ZFPlus: the photo becomes a picture to move and size like any other,
    /// on a canvas of what is shown, at first exactly where it was; what it
    /// leaves when made smaller is the canvas, never the photo again.
    pub fn photo_as_object(&mut self, original: StampImage) -> Option<usize> {
        if self.canvas().is_some() {
            return None;
        }
        let (wide, tall) = self.displayed_size();
        let (wide_f, tall_f) = (wide.max(1) as f32, tall.max(1) as f32);
        let crop = self.crop;
        let area = [
            crop.x as f32 / wide_f,
            crop.y as f32 / tall_f,
            (crop.x + crop.width) as f32 / wide_f,
            (crop.y + crop.height) as f32 / tall_f,
        ];
        let ground = self.canvas_ground(area);
        let photo = Mark {
            tool: MarkTool::Stamp,
            points: vec![[0.0, 0.0], [1.0, 1.0]],
            stamp: Some(Stamp {
                image: std::sync::Arc::new(original),
                text: None,
            }),
            grid: 2,
            ..Mark::default()
        };
        self.change(|marks| {
            marks.insert(0, photo);
            marks.insert(0, ground);
        });
        self.selected = Some(1);
        self.selected
    }

    /// ZFPlus: a copy of the mark at `at`, a little aside, picked: what a
    /// Shift drag or a paste makes.
    pub fn duplicate(&mut self, at: usize, offset: [f32; 2]) -> Option<usize> {
        let mut copy = self.marks.get(at)?.moved(offset);
        // A copy is a picture of its own, not part of the grid.
        if copy.grid != 1 && copy.grid != CANVAS_GROUND {
            copy.grid = 0;
        }
        self.change(|marks| marks.push(copy));
        self.selected = Some(self.marks.len() - 1);
        self.selected
    }

    /// ZFPlus: puts a mark copied before on the picture, a little aside.
    pub fn paste_mark(&mut self, mark: &Mark) {
        let mut copy = mark.moved([0.03, 0.03]);
        if copy.grid != 1 && copy.grid != CANVAS_GROUND {
            copy.grid = 0;
        }
        self.commit_writing();
        self.change(|marks| marks.push(copy));
        self.selected = Some(self.marks.len() - 1);
        self.tool = MarkTool::Select;
    }

    /// ZFPlus: trims the picked picture to `to` (left, top, right, bottom in
    /// the picture's proportions, within its box), keeping what is inside.
    pub fn crop_picture(&mut self, at: usize, to: [f32; 4]) {
        let Some(mark) = self.marks.get(at) else {
            return;
        };
        let Some(stamp) = mark.stamp.as_ref().filter(|stamp| stamp.text.is_none()) else {
            return;
        };
        if mark.angle != 0.0 {
            return;
        }
        let [left, top, right, bottom] = mark.bounds();
        let (span_x, span_y) = ((right - left).max(1e-6), (bottom - top).max(1e-6));
        let to = [
            to[0].clamp(left, right),
            to[1].clamp(top, bottom),
            to[2].clamp(left, right),
            to[3].clamp(top, bottom),
        ];
        let image = &stamp.image;
        let (width, height) = (image.width as f32, image.height as f32);
        // The kept part, in the picture's own pixels, mirrored as it shows.
        let (from_x, to_x) = if mark.flipped {
            ((right - to[2]) / span_x, (right - to[0]) / span_x)
        } else {
            ((to[0] - left) / span_x, (to[2] - left) / span_x)
        };
        let x0 = (from_x * width).floor().clamp(0.0, width - 1.0) as u32;
        let x1 = (to_x * width).ceil().clamp(x0 as f32 + 1.0, width) as u32;
        let y0 = ((to[1] - top) / span_y * height)
            .floor()
            .clamp(0.0, height - 1.0) as u32;
        let y1 = ((to[3] - top) / span_y * height)
            .ceil()
            .clamp(y0 as f32 + 1.0, height) as u32;
        let (new_width, new_height) = (x1 - x0, y1 - y0);
        let mut rgba = Vec::with_capacity((new_width * new_height * 4) as usize);
        for row in y0..y1 {
            let start = ((row * image.width + x0) * 4) as usize;
            let end = start + (new_width * 4) as usize;
            match image.rgba.get(start..end) {
                Some(pixels) => rgba.extend_from_slice(pixels),
                None => return,
            }
        }
        let cropped = Mark {
            points: vec![[to[0], to[1]], [to[2], to[3]]],
            stamp: Some(Stamp {
                image: std::sync::Arc::new(StampImage {
                    width: new_width,
                    height: new_height,
                    rgba,
                }),
                text: None,
            }),
            ..mark.clone()
        };
        self.change(|marks| marks[at] = cropped);
    }

    /// ZFPlus: shows the text being typed on the picture as it will be, in
    /// its font, size, colour and word art, at once, as each key or setting
    /// changes. Not a step for Undo: committing it is.
    pub fn live_writing(&mut self) {
        let Some(writing) = self.writing.clone() else {
            return;
        };
        let words = writing.text.trim_end().to_owned();
        if words.trim().is_empty() {
            return;
        }
        let text = MarkText {
            text: words,
            font: self.font,
            color: self.color,
            fill: self.fill,
            boxed: self.text_box,
            art: self.art,
            style: self.text_style,
        };
        let old = writing.replaces.and_then(|at| self.marks.get(at).cloned());
        let mark = self.text_mark(text, writing.center, old.as_ref());
        match writing.replaces {
            Some(at) if at < self.marks.len() => self.marks[at] = mark,
            _ => {
                self.marks.push(mark);
                if let Some(writing) = self.writing.as_mut() {
                    writing.replaces = Some(self.marks.len() - 1);
                }
            }
        }
    }

    /// ZFPlus: takes the grid away, its boxes and what is in them, so the
    /// photo shows as it was.
    pub fn remove_grid(&mut self) {
        if self.marks.iter().any(|mark| mark.grid != 0) {
            self.change(|marks| marks.retain(|mark| mark.grid == 0));
            self.selected = None;
        }
    }

    /// ZFPlus: a picture fitted whole inside `slot` (left, top, right,
    /// bottom in the picture's proportions), centred, as a placed picture.
    fn fitted_picture(&self, image: std::sync::Arc<StampImage>, slot: [f32; 4]) -> Mark {
        let (wide, tall) = self.displayed_size();
        let slot_px = [
            (slot[2] - slot[0]) * wide.max(1) as f32,
            (slot[3] - slot[1]) * tall.max(1) as f32,
        ];
        let scale =
            (slot_px[0] / image.width.max(1) as f32).min(slot_px[1] / image.height.max(1) as f32);
        let center = [(slot[0] + slot[2]) / 2.0, (slot[1] + slot[3]) / 2.0];
        let points = self.stamp_box(&image, center, scale);
        Mark {
            tool: MarkTool::Stamp,
            points,
            stamp: Some(Stamp { image, text: None }),
            ..Mark::default()
        }
    }

    /// ZFPlus: whether the mark at `at` is an empty grid box.
    pub fn is_grid_slot(&self, at: usize) -> bool {
        self.marks.get(at).is_some_and(|mark| {
            mark.grid == 1 && mark.tool == MarkTool::Rectangle && mark.fill == Some(GRID_SLOT_FILL)
        })
    }

    /// ZFPlus: an inserted picture: into the picked empty grid box, fitted
    /// there, or else in the middle to move freely.
    pub fn insert_picture(&mut self, image: StampImage) {
        match self.selected.filter(|at| self.is_grid_slot(*at)) {
            Some(at) => {
                let [left, top, right, bottom] = self.marks[at].bounds();
                let mut mark =
                    self.fitted_picture(std::sync::Arc::new(image), [left, top, right, bottom]);
                mark.grid = 3;
                self.change(|marks| marks[at] = mark);
                self.selected = Some(at);
                self.tool = MarkTool::Select;
            }
            None => {
                let (wide, tall) = self.displayed_size();
                let short = wide.min(tall).max(1) as f32;
                // Half the shorter side, larger than an emoji or a sticker.
                let scale = 0.5 * short / image.width.max(image.height).max(1) as f32;
                let crop = self.crop;
                let center = [
                    (crop.x as f32 + crop.width as f32 / 2.0) / wide.max(1) as f32,
                    (crop.y as f32 + crop.height as f32 / 2.0) / tall.max(1) as f32,
                ];
                let points = self.stamp_box(&image, center, scale);
                let mark = Mark {
                    tool: MarkTool::Stamp,
                    points,
                    stamp: Some(Stamp {
                        image: std::sync::Arc::new(image),
                        text: None,
                    }),
                    ..Mark::default()
                };
                self.change(|marks| marks.push(mark));
                self.selected = Some(self.marks.len() - 1);
                self.tool = MarkTool::Select;
            }
        }
    }

    /// ZFPlus: places an emoji, sticker or GIF picture in the middle of what
    /// is shown, picked, to move or resize.
    pub fn place_stamp(&mut self, image: StampImage) {
        let (wide, tall) = self.displayed_size();
        let short = wide.min(tall).max(1) as f32;
        let scale = STAMP_SHARE * short / image.width.max(image.height).max(1) as f32;
        let crop = self.crop;
        let center = [
            (crop.x as f32 + crop.width as f32 / 2.0) / wide.max(1) as f32,
            (crop.y as f32 + crop.height as f32 / 2.0) / tall.max(1) as f32,
        ];
        let points = self.stamp_box(&image, center, scale);
        let mark = Mark {
            tool: MarkTool::Stamp,
            points,
            stamp: Some(Stamp {
                image: std::sync::Arc::new(image),
                text: None,
            }),
            ..Mark::default()
        };
        self.change(|marks| marks.push(mark));
        self.selected = Some(self.marks.len() - 1);
        self.tool = MarkTool::Select;
    }

    /// ZFPlus: turns the text being typed into a mark, or changes the mark it
    /// was opened from; empty text takes that mark away. The new mark is
    /// picked, to move or resize.
    pub fn commit_writing(&mut self) {
        let Some(writing) = self.writing.take() else {
            return;
        };
        let words = writing.text.trim_end().to_owned();
        let old = writing.replaces.and_then(|at| self.marks.get(at).cloned());
        if words.trim().is_empty() {
            if let Some(at) = writing.replaces {
                self.selected = Some(at);
                self.delete_selected();
            }
            return;
        }
        let text = MarkText {
            text: words,
            font: self.font,
            color: self.color,
            fill: self.fill,
            boxed: self.text_box,
            art: self.art,
            style: self.text_style,
        };
        let mark = self.text_mark(text, writing.center, old.as_ref());
        match writing.replaces {
            Some(at) if at < self.marks.len() => {
                self.change(|marks| marks[at] = mark);
                self.selected = Some(at);
            }
            _ => {
                self.change(|marks| marks.push(mark));
                self.selected = Some(self.marks.len() - 1);
            }
        }
        self.tool = MarkTool::Select;
    }

    /// ZFPlus: a text mark for `text` centred on `center`, at the size of
    /// `old` when it replaces one, else at the size new text gets.
    fn text_mark(&self, text: MarkText, center: [f32; 2], old: Option<&Mark>) -> Mark {
        let image = crate::plus_stamp::render_text(&text);
        let (wide, tall) = self.displayed_size();
        let short = wide.min(tall).max(1) as f32;
        let lines = text.text.lines().count().max(1) as f32;
        let fresh = TEXT_LINE_SHARE * short * lines / image.height.max(1) as f32;
        let fresh = fresh * f32::from(text.style.size.max(1)) / f32::from(TEXT_SIZE);
        // Picture pixels per pixel of the old text's picture keep its size,
        // grown or shrunk as its point size changed.
        let scale = old
            .and_then(|old| {
                let previous = old.stamp.as_ref()?;
                let [left, _, right, _] = old.bounds();
                let was = previous
                    .text
                    .as_ref()
                    .map_or(TEXT_SIZE, |text| text.style.size)
                    .max(1);
                Some(
                    (right - left) * wide as f32 / previous.image.width.max(1) as f32
                        * f32::from(text.style.size.max(1))
                        / f32::from(was),
                )
            })
            .unwrap_or(fresh);
        Mark {
            tool: MarkTool::Text,
            points: self.stamp_box(&image, center, scale),
            color: text.color,
            stamp: Some(Stamp {
                image: std::sync::Arc::new(image),
                text: Some(text),
            }),
            ..Mark::default()
        }
    }

    /// ZFPlus: gives the picked mark the editor's colour, fill, width and,
    /// for text, type style and box, as they are now.
    pub fn restyle_selected(&mut self) {
        let Some(at) = self.selected else {
            return;
        };
        let Some(mark) = self.marks.get(at).cloned() else {
            return;
        };
        let restyled = if let Some(text) = mark.stamp.as_ref().and_then(|stamp| stamp.text.clone())
        {
            let text = MarkText {
                font: self.font,
                color: self.color,
                fill: self.fill,
                boxed: self.text_box,
                art: self.art,
                style: self.text_style,
                ..text
            };
            let [left, top, right, bottom] = mark.bounds();
            let center = [(left + right) / 2.0, (top + bottom) / 2.0];
            self.text_mark(text, center, Some(&mark))
        } else if mark.stamp.is_some() || mark.tool == MarkTool::Pixelate {
            return;
        } else {
            Mark {
                color: self.color,
                width: if mark.tool.has_width() {
                    self.stroke.share()
                } else {
                    mark.width
                },
                fill: if mark.tool.is_shape() {
                    self.fill
                } else {
                    None
                },
                ..mark
            }
        };
        self.change(|marks| marks[at] = restyled);
        self.selected = Some(at);
    }

    /// ZFPlus: picks a mark and sets the editor's colour and the rest from
    /// it, so the controls show what it has.
    pub fn select(&mut self, at: Option<usize>) {
        self.selected = at;
        let Some(mark) = at.and_then(|at| self.marks.get(at)) else {
            return;
        };
        if let Some(text) = mark.stamp.as_ref().and_then(|stamp| stamp.text.as_ref()) {
            self.color = text.color;
            self.fill = text.fill;
            self.font = text.font;
            self.text_box = text.boxed;
            self.art = text.art;
            self.text_style = text.style;
        } else if mark.stamp.is_none() {
            self.color = mark.color;
            if mark.tool.is_shape() {
                self.fill = mark.fill;
            }
            if let Some(stroke) = MarkStroke::ALL
                .into_iter()
                .find(|stroke| (stroke.share() - mark.width).abs() < 1e-4)
            {
                self.stroke = stroke;
            }
        }
    }

    /// ZFPlus: deletes the picked mark.
    pub fn delete_selected(&mut self) {
        if let Some(at) = self.selected.take() {
            self.change(|marks| {
                if at < marks.len() {
                    marks.remove(at);
                }
            });
        }
    }

    /// ZFPlus: takes the newest change back.
    pub fn undo(mut self) -> Self {
        if let Some(before) = self.history.pop() {
            self.future.push(std::mem::replace(&mut self.marks, before));
            self.selected = None;
        }
        self
    }

    /// The editor on a picture edited before, everything on it as it was.
    pub fn reopened(target: crate::app::AttachmentId, origin: PictureOrigin) -> Self {
        Self {
            crop: origin.crop,
            turns: origin.turns,
            marks: origin.marks,
            ..Self::new(target, origin.source, origin.width, origin.height)
        }
    }

    /// What keeping the edit writes, and what editing it again starts from.
    pub fn into_origin(self) -> PictureOrigin {
        PictureOrigin {
            source: self.source,
            width: self.width,
            height: self.height,
            crop: self.crop,
            turns: self.turns,
            marks: self.marks,
        }
    }

    /// ZFPlus: puts back the change Undo last took.
    pub fn redo(mut self) -> Self {
        if let Some(after) = self.future.pop() {
            self.history.push(std::mem::replace(&mut self.marks, after));
            self.selected = None;
        }
        self
    }

    /// The source turned to the side the crop is measured in.
    pub fn displayed_size(&self) -> (u32, u32) {
        if (self.turns % 4).is_multiple_of(2) {
            (self.width, self.height)
        } else {
            (self.height, self.width)
        }
    }

    /// Turns the picture, carrying the selection round with it.
    pub fn turned(self, clockwise: bool) -> Self {
        let (width, height) = self.displayed_size();
        let aspect = width.max(1) as f32 / height.max(1) as f32;
        let crop = if clockwise {
            self.crop.turned_clockwise(height)
        } else {
            self.crop.turned_counter_clockwise(width)
        };
        // ZFPlus: a mirrored picture is mirrored after its turns, so turning
        // what shows clockwise turns the original the other way.
        let mirrored = self.turns & PICTURE_MIRRORED;
        let quarter = self.turns % 4;
        let forward = clockwise == (mirrored == 0);
        Self {
            turns: mirrored
                | if forward {
                    (quarter + 1) % 4
                } else {
                    (quarter + 3) % 4
                },
            crop,
            marks: turned_marks(&self.marks, clockwise, aspect),
            history: self
                .history
                .iter()
                .map(|marks| turned_marks(marks, clockwise, aspect))
                .collect(),
            future: self
                .future
                .iter()
                .map(|marks| turned_marks(marks, clockwise, aspect))
                .collect(),
            writing: None,
            ..self
        }
    }

    /// ZFPlus: mirrors the picture left to right (or top to bottom), with
    /// the crop and what is drawn on it. Undo does not take it back, as it
    /// does not take back a turn; the button does.
    pub fn mirrored(self, vertical: bool) -> Self {
        if vertical {
            // Top to bottom is left to right, then half a turn.
            return self.mirrored(false).turned(true).turned(true);
        }
        let (width, _) = self.displayed_size();
        let crop = PictureCrop {
            x: width.saturating_sub(self.crop.x + self.crop.width),
            ..self.crop
        };
        let mirror =
            |marks: &[Mark]| -> Vec<Mark> { marks.iter().map(Mark::picture_mirrored).collect() };
        Self {
            turns: self.turns ^ PICTURE_MIRRORED,
            crop,
            marks: mirror(&self.marks),
            history: self.history.iter().map(|marks| mirror(marks)).collect(),
            future: self.future.iter().map(|marks| mirror(marks)).collect(),
            writing: None,
            ..self
        }
    }

    /// ZFPlus: turns the picked mark `degrees` clockwise, one step for Undo.
    pub fn rotate_selected(&mut self, degrees: f32) {
        if let Some(at) = self.selected {
            self.change(|marks| {
                if let Some(mark) = marks.get_mut(at) {
                    *mark = mark.rotated(degrees);
                }
            });
            self.selected = Some(at);
        }
    }

    /// ZFPlus: mirrors the picked mark, one step for Undo.
    pub fn mirror_selected(&mut self, vertical: bool) {
        if let Some(at) = self.selected {
            self.change(|marks| {
                if let Some(mark) = marks.get_mut(at) {
                    *mark = mark.mirrored(vertical);
                }
            });
            self.selected = Some(at);
        }
    }

    /// The whole picture again, the way it started: no turn and nothing
    /// cropped away. This is what the editor's Reset does, so it has to undo
    /// the turn as well as the region.
    pub fn reset(self) -> Self {
        Self {
            crop: PictureCrop::full(self.width, self.height),
            turns: 0,
            marks: Vec::new(),
            history: Vec::new(),
            future: Vec::new(),
            selected: None,
            writing: None,
            ..self
        }
    }
}

/// ZFPlus: every mark on a picture turned a quarter, placed pictures upright.
fn turned_marks(marks: &[Mark], clockwise: bool, aspect: f32) -> Vec<Mark> {
    marks
        .iter()
        .map(|mark| mark.turned_upright(clockwise, aspect))
        .collect()
}

/// ZFPlus: what the editor asks of the worker, and what the worker's own
/// threads tell it back.
#[derive(Debug)]
pub enum PictureRequest {
    /// Reads a staged file's size, before the editor opens on it.
    Inspect {
        target: crate::app::AttachmentId,
        path: std::path::PathBuf,
    },
    /// Writes the edited picture beside the media cache.
    Apply {
        target: crate::app::AttachmentId,
        origin: PictureOrigin,
    },
    /// Internal: an answer on its way to the window.
    Answered(PictureAnswer),
}

/// ZFPlus: what the worker answers a [`PictureRequest`] with.
#[derive(Clone, Debug)]
pub enum PictureAnswer {
    Inspected {
        target: crate::app::AttachmentId,
        result: Result<(u32, u32), String>,
    },
    Edited {
        target: crate::app::AttachmentId,
        result: Result<std::path::PathBuf, String>,
    },
}

impl PictureAnswer {
    /// The same answer, its failure said in the window's language.
    pub fn map_error(self, say: impl Fn(&str) -> String) -> Self {
        match self {
            Self::Inspected { target, result } => Self::Inspected {
                target,
                result: result.map_err(|error| say(&error)),
            },
            Self::Edited { target, result } => Self::Edited {
                target,
                result: result.map_err(|error| say(&error)),
            },
        }
    }
}

/// ZFPlus: what the window asks of the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorAction {
    /// Opens it on a staged picture.
    Open(crate::app::AttachmentId),
    /// Keeps the edit: the picture is written as it is shown.
    Apply,
    /// Leaves the picture as it was.
    Cancel,
    /// Reads the stickers and GIFs its panel offers.
    LoadStamps,
}

/// Where a staged picture came from before it was cropped. Keeping it means
/// cropping the same picture again opens on the original with its crop, so a
/// second pass does not stack another lossy generation on the first.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureOrigin {
    pub source: PictureSource,
    pub width: u32,
    pub height: u32,
    pub crop: PictureCrop,
    pub turns: u8,
    /// ZFPlus: what was drawn on it, so editing again can take it back.
    pub marks: Vec<Mark>,
}

#[cfg(test)]
mod tests {
    /// ZFPlus: a grid lays a white ground, the photo in the first cell and
    /// grey boxes; a picture inserted with a box picked fills that box.
    #[test]
    fn a_grid_takes_the_photo_and_pictures_in_its_boxes() {
        use super::{GridLayout, PictureEdit, PictureSource, StampImage};
        let mut edit = PictureEdit::new(
            0,
            PictureSource::File(std::path::PathBuf::from("photo.jpg")),
            800,
            600,
        );
        let photo = StampImage {
            width: 80,
            height: 60,
            rgba: vec![255; 80 * 60 * 4],
        };
        edit.apply_grid(GridLayout::SideBySide, Some(photo.clone()));
        assert_eq!(edit.marks.len(), 3, "ground, photo, one box");
        let slot = edit.selected.expect("the empty box is picked");
        assert!(edit.is_grid_slot(slot));
        let [left, ..] = edit.marks[slot].bounds();
        assert!(left > 0.5, "the box is on the right");
        edit.insert_picture(photo.clone());
        assert!(!edit.is_grid_slot(slot), "the box holds the picture now");
        assert!(edit.marks[slot].stamp.is_some());
        let [left, top, right, bottom] = edit.marks[slot].bounds();
        assert!(left > 0.5 && right <= 1.0 && top >= 0.0 && bottom <= 1.0);
        // With nothing picked, a picture goes in the middle, free.
        edit.select(None);
        edit.insert_picture(photo);
        assert_eq!(edit.marks.len(), 4);
        assert_eq!(GridLayout::NineSquare.cells().len(), 9);
        // Another grid takes the place of the first: the picture put in a
        // box moves over, nothing is doubled, and no grid leaves the photo.
        let free = edit.marks.len();
        edit.apply_grid(
            GridLayout::ThreeAcross,
            Some(StampImage {
                width: 8,
                height: 6,
                rgba: vec![255; 8 * 6 * 4],
            }),
        );
        assert_eq!(edit.marks.iter().filter(|mark| mark.grid == 2).count(), 1);
        assert_eq!(edit.marks.iter().filter(|mark| mark.grid == 3).count(), 1);
        assert_eq!(
            edit.marks.iter().filter(|mark| mark.grid == 0).count(),
            1,
            "the free picture stays"
        );
        assert!(edit.marks.len() <= free + 3);
        edit.remove_grid();
        assert!(edit.marks.iter().all(|mark| mark.grid == 0));
    }

    /// ZFPlus: on the free canvas a picture is sized by any side, trimmed
    /// to what stays, copied aside, and the canvas fits what is on it.
    #[test]
    fn canvas_pictures_size_trim_copy_and_fit() {
        use super::{GridLayout, PictureEdit, PictureSource, StampImage};
        let mut edit = PictureEdit::new(
            0,
            PictureSource::File(std::path::PathBuf::from("photo.jpg")),
            800,
            600,
        );
        let photo = StampImage {
            width: 80,
            height: 60,
            rgba: vec![200; 80 * 60 * 4],
        };
        edit.apply_grid(GridLayout::Free, Some(photo));
        let at = edit
            .marks
            .iter()
            .position(|mark| mark.grid == 2)
            .expect("the photo is a picture on the canvas");
        // Only the right side moves when its handle is dragged.
        let from = edit.marks[at].bounds();
        let to = [
            from[0],
            from[1],
            from[0] + (from[2] - from[0]) / 2.0,
            from[3],
        ];
        let wider = edit.marks[at].refit(from, to);
        let bounds = wider.bounds();
        assert!((bounds[0] - from[0]).abs() < 1e-5 && (bounds[2] - to[2]).abs() < 1e-5);
        assert!((bounds[3] - from[3]).abs() < 1e-5, "its height stays");
        // Trimming keeps the left half of its pixels.
        edit.crop_picture(at, to);
        let image = &edit.marks[at].stamp.as_ref().unwrap().image;
        assert_eq!((image.width, image.height), (40, 60));
        assert_eq!(image.rgba.len(), 40 * 60 * 4);
        // A copy lands beside it, picked, free of the grid.
        let copy = edit.duplicate(at, [0.05, 0.05]).unwrap();
        assert_eq!(edit.marks[copy].grid, 0);
        assert_eq!(edit.selected, Some(copy));
        // The canvas is white, and the photo is never drawn beneath it.
        assert_eq!(edit.canvas(), Some([255, 255, 255, 255]));
        // Without a grid, the photo becomes a picture where it was, on a
        // canvas, once.
        edit.remove_grid();
        assert_eq!(edit.canvas(), None);
        let photo = StampImage {
            width: 8,
            height: 6,
            rgba: vec![9; 8 * 6 * 4],
        };
        let at = edit
            .photo_as_object(photo.clone())
            .expect("the photo is picked");
        assert_eq!(edit.marks[at].bounds(), [0.0, 0.0, 1.0, 1.0]);
        assert!(edit.canvas().is_some());
        assert_eq!(edit.photo_as_object(photo), None);
    }

    /// ZFPlus: a stroke drawn almost straight becomes a straight line; a
    /// curve stays a curve.
    #[test]
    fn a_nearly_straight_stroke_becomes_a_line() {
        let stroke = |points: &[[f32; 2]]| crate::plus_picture::Mark {
            tool: crate::plus_picture::MarkTool::Pen,
            points: points.to_vec(),
            color: [0, 0, 0, 255],
            width: 0.01,
            ..Default::default()
        };
        let wobbly = stroke(&[[0.1, 0.5], [0.3, 0.51], [0.6, 0.495], [0.9, 0.5]]).straightened();
        assert_eq!(wobbly.tool, crate::plus_picture::MarkTool::Line);
        assert_eq!(wobbly.points, [[0.1, 0.5], [0.9, 0.5]]);
        let curve = stroke(&[[0.1, 0.5], [0.5, 0.2], [0.9, 0.5]]).straightened();
        assert_eq!(curve.tool, crate::plus_picture::MarkTool::Pen);
        assert_eq!(curve.points.len(), 3);
    }

    /// ZFPlus: a highlighter is wider than a pen of the same width and lets
    /// the picture show through, and drawn almost straight it straightens
    /// without turning into a line.
    #[test]
    fn a_highlighter_is_wide_and_see_through() {
        use super::{Mark, MarkTool};
        let pen = Mark {
            tool: MarkTool::Pen,
            points: vec![[0.1, 0.5], [0.5, 0.503], [0.9, 0.5]],
            color: [255, 204, 0, 255],
            width: 0.01,
            ..Default::default()
        };
        let marker = Mark {
            tool: MarkTool::Highlighter,
            ..pen.clone()
        };
        assert!(marker.line_width() > pen.line_width() * 2.0);
        assert_eq!(pen.line_color(), pen.color);
        assert_eq!(marker.line_color(), [255, 204, 0, 102]);
        let straight = marker.straightened();
        assert_eq!(straight.tool, MarkTool::Highlighter);
        assert_eq!(straight.points, [[0.1, 0.5], [0.9, 0.5]]);
        // Just off the line's middle, still on the marker's width.
        assert!(straight.hits([0.5, 0.512], [100.0, 100.0], 0.0));
    }

    /// ZFPlus: with Shift, lines keep to eighths of a turn and shapes are
    /// square, measured on the picture as it looks.
    #[test]
    fn shift_straightens_lines_and_squares_shapes() {
        use crate::plus_picture::{MarkTool, snapped};
        let end = snapped(MarkTool::Line, [0.0, 0.0], [0.5, 0.05], 1.0);
        assert!(
            (end[1]).abs() < 1e-5 && (end[0] - 0.5025).abs() < 0.01,
            "{end:?}"
        );
        let diagonal = snapped(MarkTool::Arrow, [0.0, 0.0], [0.4, 0.35], 1.0);
        assert!((diagonal[0] - diagonal[1]).abs() < 1e-5, "{diagonal:?}");
        // On a picture twice as wide as tall, a square spans half as much
        // of the width as of the height.
        let square = snapped(MarkTool::Rectangle, [0.0, 0.0], [0.2, 0.3], 2.0);
        assert!(
            (square[0] - 0.2).abs() < 1e-5 && (square[1] - 0.4).abs() < 1e-5,
            "{square:?}"
        );
    }

    /// ZFPlus: turning the picture carries what was drawn round with it,
    /// and Undo and Redo take marks back and put them back.
    #[test]
    fn marks_turn_with_the_picture_and_undo() {
        use crate::plus_picture::{Mark, MarkTool, PictureEdit, PictureSource};
        let mark = Mark {
            tool: MarkTool::Line,
            points: vec![[0.0, 0.0], [1.0, 0.0]],
            color: [0, 0, 0, 255],
            width: 0.01,
            ..Default::default()
        };
        let edit = PictureEdit::new(
            crate::app::AttachmentId::default(),
            PictureSource::File("/fixture.png".into()),
            4,
            2,
        )
        .drawn(mark.clone());
        // The top edge, turned clockwise, is the right edge.
        let turned = edit.clone().turned(true);
        assert_eq!(turned.marks[0].points, [[1.0, 0.0], [1.0, 1.0]]);
        assert_eq!(turned.turned(false).marks, edit.marks);
        let undone = edit.undo();
        assert!(undone.marks.is_empty() && undone.future.len() == 1);
        let redone = undone.redo();
        assert_eq!(redone.marks, std::slice::from_ref(&mark));
        assert!(redone.clone().reset().marks.is_empty());

        // Moving and deleting undo too, one step each.
        let mut moved = redone;
        moved.change(|marks| marks[0] = marks[0].moved([0.0, 0.5]));
        assert_eq!(moved.marks[0].points, [[0.0, 0.5], [1.0, 0.5]]);
        moved.selected = Some(0);
        moved.delete_selected();
        assert!(moved.marks.is_empty() && moved.selected.is_none());
        let back = moved.undo();
        assert_eq!(back.marks[0].points, [[0.0, 0.5], [1.0, 0.5]]);
        assert_eq!(back.undo().marks, [mark]);
    }

    /// ZFPlus: a placed picture keeps its size on the picture and stays
    /// upright when the picture turns.
    #[test]
    fn a_stamp_stays_upright_when_the_picture_turns() {
        use crate::plus_picture::{Mark, MarkTool, Stamp, StampImage};
        let stamp = Mark {
            tool: MarkTool::Stamp,
            // A square on a picture twice as wide as tall.
            points: vec![[0.1, 0.2], [0.2, 0.4]],
            stamp: Some(Stamp {
                image: std::sync::Arc::new(StampImage {
                    width: 1,
                    height: 1,
                    rgba: vec![0; 4],
                }),
                text: None,
            }),
            ..Default::default()
        };
        let turned = stamp.turned_upright(true, 2.0);
        let [left, top, right, bottom] = turned.bounds();
        // Still a square on the turned picture, half as wide as tall.
        assert!(((right - left) - 0.2).abs() < 1e-5, "{turned:?}");
        assert!(((bottom - top) - 0.1).abs() < 1e-5, "{turned:?}");
        // Its middle went round with the picture.
        assert!((((left + right) / 2.0) - 0.7).abs() < 1e-5);
        assert!((((top + bottom) / 2.0) - 0.15).abs() < 1e-5);
    }

    /// ZFPlus: a turned object is hit where it shows, and mirroring a whole
    /// picture twice, or turning a mirrored one all the way round, brings it
    /// back as it was.
    #[test]
    fn turning_and_mirroring_objects_and_the_picture() {
        use crate::plus_picture::{Mark, MarkTool, PICTURE_MIRRORED, PictureEdit, PictureSource};
        let bar = Mark {
            tool: MarkTool::Rectangle,
            points: vec![[0.1, 0.45], [0.9, 0.55]],
            width: 0.01,
            fill: Some([0, 0, 0, 255]),
            ..Default::default()
        };
        let size = [100.0, 100.0];
        assert!(bar.hits([0.2, 0.5], size, 1.0));
        let upright = bar.rotated(90.0);
        assert!(!upright.hits([0.2, 0.5], size, 1.0), "turned away");
        assert!(upright.hits([0.5, 0.2], size, 1.0), "turned to here");
        assert_eq!(upright.rotated(270.0).angle, 0.0);
        let arrow = Mark {
            tool: MarkTool::Arrow,
            points: vec![[0.2, 0.5], [0.4, 0.5]],
            ..Default::default()
        };
        let mirrored = arrow.mirrored(false).points;
        for (got, want) in mirrored.iter().zip([[0.4, 0.5], [0.2, 0.5]]) {
            assert!((got[0] - want[0]).abs() < 1e-5 && (got[1] - want[1]).abs() < 1e-5);
        }

        let mut edit = PictureEdit::new(
            crate::app::AttachmentId::default(),
            PictureSource::Pasted(std::sync::Arc::new(vec![0; 4 * 200 * 100])),
            200,
            100,
        );
        edit.crop = crate::plus_picture::PictureCrop {
            x: 10,
            y: 0,
            width: 50,
            height: 100,
        };
        edit.marks.push(arrow.clone());
        let mirrored = edit.clone().mirrored(false);
        assert_eq!(mirrored.turns, PICTURE_MIRRORED);
        assert_eq!(mirrored.crop.x, 140);
        assert!((mirrored.marks[0].points[0][0] - 0.8).abs() < 1e-6);
        let back = mirrored.clone().mirrored(false);
        assert_eq!(back.turns, 0);
        assert_eq!(back.crop, edit.crop);
        let mut round = mirrored;
        for _ in 0..4 {
            round = round.turned(true);
        }
        assert_eq!(round.turns, PICTURE_MIRRORED, "four turns, still mirrored");
    }

    /// ZFPlus: a click picks a line near it, a filled shape anywhere inside,
    /// and an outline only on its edge.
    #[test]
    fn a_click_picks_what_it_touches() {
        use crate::plus_picture::{Mark, MarkTool};
        let size = [100.0, 100.0];
        let line = Mark {
            tool: MarkTool::Line,
            points: vec![[0.1, 0.1], [0.9, 0.1]],
            width: 0.01,
            ..Default::default()
        };
        assert!(line.hits([0.5, 0.12], size, 3.0));
        assert!(!line.hits([0.5, 0.3], size, 3.0));
        let outline = Mark {
            tool: MarkTool::Rectangle,
            points: vec![[0.2, 0.2], [0.8, 0.8]],
            width: 0.01,
            ..Default::default()
        };
        assert!(outline.hits([0.2, 0.5], size, 3.0));
        assert!(!outline.hits([0.5, 0.5], size, 3.0));
        let filled = Mark {
            fill: Some([0, 0, 0, 255]),
            ..outline
        };
        assert!(filled.hits([0.5, 0.5], size, 3.0));
    }
}
