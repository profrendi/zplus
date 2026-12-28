//! ZFPlus: writes what the photo editor (`ui::plus_editor`) made: the
//! picture turned, mirrored, drawn on and cropped, at its full size.
//! ZapFast's own editor writes its pictures in `picture_edit`.

use std::path::{Path, PathBuf};

use crate::model::{PictureCrop, PictureSource};
use crate::plus_picture::{Mark, MarkTool, PictureAnswer, PictureOrigin, PictureRequest};

/// Quality of an opaque picture written back. The send path passes a JPEG
/// through untouched, so this is the only lossy step for one.
const QUALITY: u8 = 92;

/// A picture ready to be staged again: its bytes and the extension naming
/// its encoding.
#[derive(Debug)]
pub struct Edited {
    pub bytes: Vec<u8>,
    pub extension: &'static str,
}

/// Does what the editor asked, off the worker's own thread.
pub fn handle(
    request: PictureRequest,
    dir: PathBuf,
    answer: impl FnOnce(PictureAnswer) + Send + 'static,
) {
    tokio::task::spawn_blocking(move || {
        if let Some(done) = answered(request, &dir) {
            answer(done);
        }
    });
}

/// The same on this thread, for the demo, which has no worker.
pub fn answered(request: PictureRequest, dir: &Path) -> Option<PictureAnswer> {
    Some(match request {
        PictureRequest::Inspect { target, path } => PictureAnswer::Inspected {
            target,
            result: std::fs::read(&path)
                .map_err(|error| error.to_string())
                .and_then(|bytes| inspect(&bytes)),
        },
        PictureRequest::Apply { target, origin } => PictureAnswer::Edited {
            target,
            result: write(&origin, dir),
        },
        PictureRequest::Answered(_) => return None,
    })
}

/// A picture's own size, read from its header alone.
fn inspect(bytes: &[u8]) -> Result<(u32, u32), String> {
    let picture = image::load_from_memory(bytes)
        .map_err(|error| format!("This picture could not be read: {error}"))?;
    Ok((picture.width(), picture.height()))
}

/// The picture turned by whole quarter turns clockwise, drawn on, then
/// cropped. The crop is measured in the turned picture, as the editor
/// showed it.
pub fn edit(bytes: &[u8], crop: PictureCrop, turns: u8, marks: &[Mark]) -> Result<Edited, String> {
    let picture = image::load_from_memory(bytes)
        .map_err(|error| format!("This picture could not be read: {error}"))?
        .to_rgba8();
    turned_and_cropped(picture, crop, turns, marks)
}

/// The same for a pasted picture, which has no file to read back.
pub fn edit_pasted(
    rgba: &[u8],
    width: u32,
    height: u32,
    crop: PictureCrop,
    turns: u8,
    marks: &[Mark],
) -> Result<Edited, String> {
    let picture = image::RgbaImage::from_raw(width.max(1), height.max(1), rgba.to_vec())
        .ok_or_else(|| "This picture could not be read".to_owned())?;
    turned_and_cropped(picture, crop, turns, marks)
}

/// Edits a staged picture and writes the result in `dir`, named after its
/// content.
pub fn write(origin: &PictureOrigin, dir: &Path) -> Result<PathBuf, String> {
    let (crop, turns, marks) = (origin.crop, origin.turns, &origin.marks);
    let picture = match &origin.source {
        PictureSource::File(path) => std::fs::read(path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| edit(&bytes, crop, turns, marks)),
        PictureSource::Pasted(rgba) => {
            edit_pasted(rgba, origin.width, origin.height, crop, turns, marks)
        }
    }?;
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let name = super::sticker_store::content_hash(&picture.bytes);
    let path = dir.join(format!("{name}.{}", picture.extension));
    std::fs::write(&path, &picture.bytes).map_err(|error| error.to_string())?;
    Ok(path)
}

/// Turns the picture, draws the marks on it, keeps the region, and writes
/// it out.
fn turned_and_cropped(
    picture: image::RgbaImage,
    crop: PictureCrop,
    turns: u8,
    marks: &[Mark],
) -> Result<Edited, String> {
    let mut picture = match turns % 4 {
        1 => image::imageops::rotate90(&picture),
        2 => image::imageops::rotate180(&picture),
        3 => image::imageops::rotate270(&picture),
        _ => picture,
    };
    // ZFPlus: mirrored after the turns, as the editor showed it.
    if turns & crate::plus_picture::PICTURE_MIRRORED != 0 {
        image::imageops::flip_horizontal_in_place(&mut picture);
    }
    // ZFPlus: a canvas (a grid or free canvas) takes the photo's place;
    // the photo is one of the pictures drawn on it.
    if let Some(ground) = marks
        .iter()
        .find(|mark| mark.grid == crate::plus_picture::CANVAS_GROUND)
        .map(|mark| mark.fill.unwrap_or([255, 255, 255, 255]))
    {
        for pixel in picture.pixels_mut() {
            *pixel = image::Rgba(ground);
        }
    }
    draw_marks(&mut picture, marks);
    let (width, height) = picture.dimensions();
    let crop = crop.clamped(width, height);
    let kept =
        image::imageops::crop_imm(&picture, crop.x, crop.y, crop.width, crop.height).to_image();
    encode(&kept)
}

/// ZFPlus: draws the marks on the turned picture, oldest first, at its full
/// size: pen, lines and arrows with round ends, rectangles and ellipses as
/// outlines, and pixelated areas as squares of their own average colour.
pub fn draw_marks(picture: &mut image::RgbaImage, marks: &[Mark]) {
    use resvg::tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke};
    if marks.is_empty() {
        return;
    }
    let (width, height) = picture.dimensions();
    let short = width.min(height).max(1) as f32;
    let at = |[x, y]: [f32; 2]| (x * width as f32, y * height as f32);
    // Drawn marks share one premultiplied copy until a pixelated area, which
    // works on the picture itself, or the end, writes it back.
    let mut canvas: Option<Pixmap> = None;
    for mark in marks {
        let (Some(&first), Some(&last)) = (mark.points.first(), mark.points.last()) else {
            continue;
        };
        if mark.tool == MarkTool::Pixelate {
            if let Some(pixmap) = canvas.take() {
                from_pixmap(picture, &pixmap);
            }
            pixelate(picture, at(first), at(last));
            continue;
        }
        if canvas.is_none() {
            canvas = to_pixmap(picture);
        }
        let Some(pixmap) = canvas.as_mut() else {
            return;
        };
        // ZFPlus: a turned mark turns about its box's middle, in pixels.
        let turn = {
            let (cx, cy) = at(mark.center());
            resvg::tiny_skia::Transform::from_rotate_at(mark.angle, cx, cy)
        };
        // ZFPlus: text, emoji, stickers and GIF pictures, scaled into their box.
        if let Some(stamp) = &mark.stamp {
            let (x0, y0) = at(first);
            let (x1, y1) = at(last);
            let image = &stamp.image;
            if let Some(source) =
                crate::plus_stamp::pixmap_of_raw(image.width, image.height, &image.rgba)
            {
                let scale_x = (x1 - x0).abs() / image.width.max(1) as f32;
                let scale_y = (y1 - y0).abs() / image.height.max(1) as f32;
                pixmap.draw_pixmap(
                    0,
                    0,
                    source.as_ref(),
                    &resvg::tiny_skia::PixmapPaint {
                        quality: resvg::tiny_skia::FilterQuality::Bicubic,
                        ..Default::default()
                    },
                    // Mirrored, it is drawn from its right edge leftward.
                    if mark.flipped {
                        resvg::tiny_skia::Transform::from_row(
                            -scale_x,
                            0.0,
                            0.0,
                            scale_y,
                            x0.max(x1),
                            y0.min(y1),
                        )
                    } else {
                        resvg::tiny_skia::Transform::from_row(
                            scale_x,
                            0.0,
                            0.0,
                            scale_y,
                            x0.min(x1),
                            y0.min(y1),
                        )
                    }
                    .post_concat(turn),
                    None,
                );
            }
            continue;
        }
        let mut paint = Paint::default();
        let [r, g, b, a] = mark.line_color();
        paint.set_color_rgba8(r, g, b, a);
        paint.anti_alias = true;
        let stroke = Stroke {
            width: (mark.line_width() * short).max(1.0),
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        let (x0, y0) = at(first);
        let (x1, y1) = at(last);
        let mut path = PathBuilder::new();
        match mark.tool {
            // One path, so a stroke that crosses itself is no darker there.
            MarkTool::Pen | MarkTool::Highlighter => {
                path.move_to(x0, y0);
                for &point in &mark.points[1..] {
                    let (x, y) = at(point);
                    path.line_to(x, y);
                }
                if mark.points.len() == 1 {
                    // A dot: a line too short to see, with round ends.
                    path.line_to(x0 + 0.01, y0);
                }
            }
            MarkTool::Line => {
                path.move_to(x0, y0);
                path.line_to(x1, y1);
            }
            MarkTool::Arrow => {
                path.move_to(x0, y0);
                path.line_to(x1, y1);
                let length = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
                if length > 0.0 {
                    let head = (stroke.width * 4.0).max(short * 0.03).min(length * 0.6);
                    let angle = (y1 - y0).atan2(x1 - x0);
                    for side in [-1.0f32, 1.0] {
                        let wing = angle + std::f32::consts::PI - side * 0.5;
                        path.move_to(x1, y1);
                        path.line_to(x1 + head * wing.cos(), y1 + head * wing.sin());
                    }
                }
            }
            MarkTool::Rectangle | MarkTool::RoundedRectangle | MarkTool::Ellipse => {
                let Some(rect) = Rect::from_ltrb(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1))
                else {
                    continue;
                };
                let shape = match mark.tool {
                    MarkTool::Rectangle => Some(PathBuilder::from_rect(rect)),
                    MarkTool::RoundedRectangle => crate::plus_stamp::rounded_rect(
                        Some(rect),
                        rounding(rect.width(), rect.height()),
                    ),
                    _ => PathBuilder::from_oval(rect),
                };
                let Some(shape) = shape else {
                    continue;
                };
                // ZFPlus: the fill goes under the outline.
                if let Some(fill) = mark.fill {
                    let mut inside = Paint::default();
                    inside.set_color_rgba8(fill[0], fill[1], fill[2], fill[3]);
                    inside.anti_alias = true;
                    pixmap.fill_path(
                        &shape,
                        &inside,
                        resvg::tiny_skia::FillRule::Winding,
                        turn,
                        None,
                    );
                }
                pixmap.stroke_path(&shape, &paint, &stroke, turn, None);
                continue;
            }
            MarkTool::Crop
            | MarkTool::Pixelate
            | MarkTool::Select
            | MarkTool::Text
            | MarkTool::Stamp => continue,
        }
        if let Some(path) = path.finish() {
            pixmap.stroke_path(&path, &paint, &stroke, turn, None);
        }
    }
    if let Some(pixmap) = canvas {
        from_pixmap(picture, &pixmap);
    }
}

/// ZFPlus: a pen or highlighter stroke alone, for the editor to show: where
/// its box starts on a picture of `size`, the box's own size, and its
/// premultiplied pixels. Drawn as it will be written, so a see-through stroke
/// that crosses itself is one even colour on screen too.
pub fn stroke_image(mark: &Mark, size: [f32; 2]) -> Option<([f32; 2], [usize; 2], Vec<u8>)> {
    let short = size[0].min(size[1]).max(1.0);
    let width = (mark.line_width() * short).max(1.0);
    let [left, top, right, bottom] = mark.bounds();
    let room = width / 2.0 + 1.0;
    let from = [
        (left * size[0] - room).floor(),
        (top * size[1] - room).floor(),
    ];
    let wide = (right * size[0] + room).ceil() - from[0];
    let tall = (bottom * size[1] + room).ceil() - from[1];
    let mut pixmap = resvg::tiny_skia::Pixmap::new(wide as u32, tall as u32)?;
    let point = |[x, y]: [f32; 2]| (x * size[0] - from[0], y * size[1] - from[1]);
    let mut path = resvg::tiny_skia::PathBuilder::new();
    let (x, y) = point(*mark.points.first()?);
    path.move_to(x, y);
    for &next in &mark.points[1..] {
        let (x, y) = point(next);
        path.line_to(x, y);
    }
    if mark.points.len() == 1 {
        path.line_to(x + 0.01, y);
    }
    let mut paint = resvg::tiny_skia::Paint::default();
    let [r, g, b, a] = mark.line_color();
    paint.set_color_rgba8(r, g, b, a);
    paint.anti_alias = true;
    pixmap.stroke_path(
        &path.finish()?,
        &paint,
        &resvg::tiny_skia::Stroke {
            width,
            line_cap: resvg::tiny_skia::LineCap::Round,
            line_join: resvg::tiny_skia::LineJoin::Round,
            ..Default::default()
        },
        resvg::tiny_skia::Transform::identity(),
        None,
    );
    Some((from, [wide as usize, tall as usize], pixmap.take()))
}

/// ZFPlus: how round a rounded rectangle's corners are: a sixth of its
/// shorter side, as the editor draws it.
pub fn rounding(width: f32, height: f32) -> f32 {
    width.abs().min(height.abs()) / 6.0
}

/// The picture as tiny-skia's premultiplied pixels.
fn to_pixmap(picture: &image::RgbaImage) -> Option<resvg::tiny_skia::Pixmap> {
    let (width, height) = picture.dimensions();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width.max(1), height.max(1))?;
    for (to, from) in pixmap
        .data_mut()
        .chunks_exact_mut(4)
        .zip(picture.as_raw().chunks_exact(4))
    {
        let alpha = u16::from(from[3]);
        for channel in 0..3 {
            to[channel] = (u16::from(from[channel]) * alpha / 255) as u8;
        }
        to[3] = from[3];
    }
    Some(pixmap)
}

/// Writes tiny-skia's premultiplied pixels back as straight ones.
fn from_pixmap(picture: &mut image::RgbaImage, pixmap: &resvg::tiny_skia::Pixmap) {
    for (to, from) in picture
        .as_mut()
        .chunks_exact_mut(4)
        .zip(pixmap.data().chunks_exact(4))
    {
        let alpha = from[3];
        for channel in 0..3 {
            to[channel] = if alpha == 0 {
                0
            } else {
                (u16::from(from[channel]) * 255 / u16::from(alpha)).min(255) as u8
            };
        }
        to[3] = alpha;
    }
}

/// ZFPlus: covers the box between two corners with squares of their own
/// average colour, large enough that nothing under them can be read.
fn pixelate(picture: &mut image::RgbaImage, a: (f32, f32), b: (f32, f32)) {
    let (width, height) = picture.dimensions();
    let block = (width.min(height) / 40).max(8);
    let clamp = |value: f32, most: u32| (value.max(0.0) as u32).min(most);
    let (left, right) = (clamp(a.0.min(b.0), width), clamp(a.0.max(b.0), width));
    let (top, bottom) = (clamp(a.1.min(b.1), height), clamp(a.1.max(b.1), height));
    let mut y = top;
    while y < bottom {
        let mut x = left;
        let tall = block.min(bottom - y);
        while x < right {
            let wide = block.min(right - x);
            let mut sum = [0u64; 4];
            for row in y..y + tall {
                for column in x..x + wide {
                    let pixel = picture.get_pixel(column, row).0;
                    for (total, value) in sum.iter_mut().zip(pixel) {
                        *total += u64::from(value);
                    }
                }
            }
            let count = u64::from(wide * tall).max(1);
            let average = image::Rgba(sum.map(|total| (total / count) as u8));
            for row in y..y + tall {
                for column in x..x + wide {
                    picture.put_pixel(column, row, average);
                }
            }
            x += wide;
        }
        y += tall;
    }
}

/// Writes the picture as a PNG when any of it is see-through, so the crop
/// keeps its transparency, and as a JPEG otherwise.
fn encode(picture: &image::RgbaImage) -> Result<Edited, String> {
    use image::ImageEncoder;
    let (width, height) = picture.dimensions();
    let mut bytes = Vec::new();
    if picture.pixels().any(|pixel| pixel[3] < u8::MAX) {
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(
                picture.as_raw(),
                width,
                height,
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|error| format!("Could not write the picture: {error}"))?;
        return Ok(Edited {
            bytes,
            extension: "png",
        });
    }
    let opaque = image::DynamicImage::ImageRgba8(picture.clone()).to_rgb8();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, QUALITY)
        .write_image(
            opaque.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|error| format!("Could not write the picture: {error}"))?;
    Ok(Edited {
        bytes,
        extension: "jpg",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn white(width: u32, height: u32) -> image::RgbaImage {
        image::RgbaImage::from_pixel(width, height, image::Rgba([255, 255, 255, 255]))
    }

    fn mark(tool: MarkTool, points: &[[f32; 2]]) -> Mark {
        Mark {
            tool,
            points: points.to_vec(),
            color: [255, 0, 0, 255],
            width: 0.05,
            ..Default::default()
        }
    }

    /// ZFPlus: a mark turned a quarter lies across where it lay, and a
    /// mirrored picture is written mirrored.
    #[test]
    fn turned_marks_and_a_mirrored_picture_are_written_as_shown() {
        let mut picture = image::RgbaImage::from_pixel(100, 100, image::Rgba([255, 255, 255, 255]));
        let bar = Mark {
            fill: Some([0, 0, 0, 255]),
            ..mark(MarkTool::Rectangle, &[[0.1, 0.45], [0.9, 0.55]])
        }
        .rotated(90.0);
        draw_marks(&mut picture, &[bar]);
        assert_eq!(picture.get_pixel(50, 20).0, [0, 0, 0, 255], "upright now");
        assert_eq!(picture.get_pixel(20, 50).0, [255, 255, 255, 255]);

        let mut half = image::RgbaImage::from_pixel(4, 2, image::Rgba([255, 255, 255, 255]));
        half.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        let crop = PictureCrop::full(4, 2);
        let edited = edit_pasted(
            half.as_raw(),
            4,
            2,
            crop,
            crate::plus_picture::PICTURE_MIRRORED,
            &[],
        )
        .unwrap();
        let written = image::load_from_memory(&edited.bytes).unwrap().to_rgba8();
        assert!(written.get_pixel(3, 0).0[1] < 60, "red moved to the right");
        assert!(written.get_pixel(0, 0).0[1] > 200);
    }

    /// ZFPlus: a filled shape is filled under its outline, a rounded
    /// rectangle leaves its corners alone, and a placed picture lands in its
    /// box at the picture's size.
    #[test]
    fn fills_rounded_corners_and_stamps_land_on_the_picture() {
        let mut picture = image::RgbaImage::from_pixel(200, 100, image::Rgba([255, 255, 255, 255]));
        let filled = Mark {
            fill: Some([0, 0, 255, 255]),
            ..mark(MarkTool::RoundedRectangle, &[[0.1, 0.1], [0.5, 0.9]])
        };
        let blue = std::sync::Arc::new(crate::plus_picture::StampImage {
            width: 2,
            height: 2,
            rgba: [0u8, 255, 0, 255].repeat(4),
        });
        let stamp = Mark {
            tool: MarkTool::Stamp,
            points: vec![[0.7, 0.2], [0.9, 0.6]],
            stamp: Some(crate::plus_picture::Stamp {
                image: blue,
                text: None,
            }),
            ..Default::default()
        };
        draw_marks(&mut picture, &[filled, stamp]);
        assert_eq!(
            picture.get_pixel(60, 50).0,
            [0, 0, 255, 255],
            "filled inside"
        );
        assert_eq!(
            picture.get_pixel(21, 11).0,
            [255, 255, 255, 255],
            "the rounded corner stays clear"
        );
        assert_eq!(picture.get_pixel(160, 40).0, [0, 255, 0, 255], "the stamp");
        assert_eq!(picture.get_pixel(130, 40).0, [255, 255, 255, 255]);
    }

    /// ZFPlus: a line lands where it was drawn, in its colour, at the full
    /// picture's size, and leaves the rest alone.
    #[test]
    fn a_drawn_line_lands_on_the_full_picture() {
        let mut picture = white(200, 100);
        draw_marks(
            &mut picture,
            &[mark(MarkTool::Line, &[[0.1, 0.5], [0.9, 0.5]])],
        );
        assert_eq!(picture.get_pixel(100, 50).0, [255, 0, 0, 255]);
        assert_eq!(picture.get_pixel(100, 5).0, [255, 255, 255, 255]);
        assert_eq!(picture.get_pixel(5, 50).0, [255, 255, 255, 255]);
    }

    /// ZFPlus: words under a highlighter stay readable, and a stroke that
    /// goes back over itself is one even colour.
    #[test]
    fn a_highlighter_leaves_what_is_under_it_readable() {
        let mut picture = white(200, 100);
        picture.put_pixel(60, 50, image::Rgba([0, 0, 0, 255]));
        draw_marks(
            &mut picture,
            &[mark(
                MarkTool::Highlighter,
                &[[0.1, 0.5], [0.9, 0.5], [0.5, 0.5]],
            )],
        );
        let once = picture.get_pixel(40, 50).0;
        assert_eq!(once[0], 255);
        assert!((140..170).contains(&once[1]), "see-through: {once:?}");
        assert_eq!(picture.get_pixel(150, 50).0, once, "not darker twice over");
        assert!(picture.get_pixel(60, 50).0[0] < 120, "the dark dot shows");
    }

    /// ZFPlus: a highlighter shown in the editor is drawn by the same code
    /// as the one written, in its own box.
    #[test]
    fn the_shown_highlighter_is_the_written_one() {
        let marker = mark(MarkTool::Highlighter, &[[0.2, 0.5], [0.8, 0.5]]);
        let (at, [width, height], rgba) = stroke_image(&marker, [200.0, 100.0]).expect("draws");
        // Half the line's width around its ends, which are round.
        let half = marker.line_width() * 100.0 / 2.0;
        assert!(at[0] <= 40.0 - half && at[0] > 40.0 - half - 3.0);
        assert!(at[1] <= 50.0 - half);
        let middle = ((height / 2) * width + width / 2) * 4;
        assert_eq!(&rgba[middle..middle + 4], &[102, 0, 0, 102]);
    }

    /// ZFPlus: an arrow has its head at the end it was drawn to, and a
    /// rectangle and an ellipse are outlines, empty inside.
    #[test]
    fn arrows_point_and_shapes_are_outlines() {
        let mut picture = white(200, 200);
        draw_marks(
            &mut picture,
            &[mark(MarkTool::Arrow, &[[0.1, 0.5], [0.9, 0.5]])],
        );
        // The head's wings reach above and below the line near its end.
        let near_end = (150..180).any(|x| picture.get_pixel(x, 88).0 == [255, 0, 0, 255]);
        let near_start = (20..50).any(|x| picture.get_pixel(x, 88).0 == [255, 0, 0, 255]);
        assert!(near_end && !near_start);
        for tool in [MarkTool::Rectangle, MarkTool::Ellipse] {
            let mut picture = white(200, 200);
            draw_marks(&mut picture, &[mark(tool, &[[0.2, 0.2], [0.8, 0.8]])]);
            assert_eq!(
                picture.get_pixel(100, 100).0,
                [255, 255, 255, 255],
                "{tool:?}"
            );
            assert_eq!(picture.get_pixel(100, 40).0, [255, 0, 0, 255], "{tool:?}");
        }
    }

    /// ZFPlus: a pixelated area turns into squares of one colour each, so a
    /// line of text under it cannot be read, and nothing outside changes.
    #[test]
    fn pixelating_hides_detail_inside_the_area_only() {
        let mut picture = white(320, 320);
        for x in 0..320 {
            picture.put_pixel(x, 100, image::Rgba([0, 0, 0, 255]));
        }
        draw_marks(
            &mut picture,
            &[mark(MarkTool::Pixelate, &[[0.0, 0.25], [0.5, 0.5]])],
        );
        // Inside: the black line is spread over its square.
        let inside = picture.get_pixel(10, 100).0;
        assert_ne!(inside, [0, 0, 0, 255]);
        assert_eq!(picture.get_pixel(10, 100), picture.get_pixel(10, 97));
        // Outside the area the line is untouched.
        assert_eq!(picture.get_pixel(300, 100).0, [0, 0, 0, 255]);
    }

    /// ZFPlus: marks are drawn on the turned picture, before the crop.
    #[test]
    fn marks_are_drawn_before_the_crop() {
        let bytes = edit(
            &{
                let mut out = std::io::Cursor::new(Vec::new());
                white(100, 100)
                    .write_to(&mut out, image::ImageFormat::Png)
                    .unwrap();
                out.into_inner()
            },
            PictureCrop {
                x: 50,
                y: 0,
                width: 50,
                height: 100,
            },
            0,
            &[mark(MarkTool::Line, &[[0.0, 0.5], [1.0, 0.5]])],
        )
        .expect("edits");
        let picture = image::load_from_memory(&bytes.bytes).unwrap().to_rgba8();
        assert_eq!(picture.dimensions(), (50, 100));
        let red = picture.get_pixel(25, 50).0;
        assert!(red[0] > 200 && red[1] < 60 && red[2] < 60, "{red:?}");
    }

    /// What is kept lands under its own bytes' name, from a file or from
    /// pasted pixels, and a picture that is gone says so.
    #[test]
    fn a_kept_edit_is_written_under_its_own_bytes() {
        let root = tempfile::tempdir().expect("makes the directory");
        let dir = root.path().join("edited");
        let source = root.path().join("source.png");
        white(80, 60).save(&source).expect("writes the source");
        let origin = |source, width, height| PictureOrigin {
            source,
            width,
            height,
            crop: PictureCrop {
                x: 10,
                y: 5,
                width: 20,
                height: 12,
            },
            turns: 0,
            marks: vec![mark(MarkTool::Line, &[[0.0, 0.2], [1.0, 0.2]])],
        };
        let file = origin(PictureSource::File(source), 80, 60);
        let written = write(&file, &dir).expect("writes the edit");
        assert_eq!(image::image_dimensions(&written).unwrap(), (20, 12));
        assert_eq!(write(&file, &dir).unwrap(), written, "and again the same");
        let pixels = std::sync::Arc::new([0u8, 0, 255, 255].repeat(80 * 60));
        let pasted = write(&origin(PictureSource::Pasted(pixels), 80, 60), &dir).unwrap();
        assert_eq!(image::image_dimensions(&pasted).unwrap(), (20, 12));
        let gone = origin(PictureSource::File(root.path().join("gone.png")), 4, 4);
        assert!(!write(&gone, &dir).expect_err("refuses").is_empty());
    }
}
