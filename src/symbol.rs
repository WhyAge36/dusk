//! Icons that are SF Symbols on macOS, drawn by the system at the size
//! needed, and the app's own SVG everywhere else (or when the running
//! macOS lacks the symbol).
//!
//! The symbols are never copied into an app: Apple's licence lets apps use
//! them on Apple platforms through the system, not ship their artwork.

use iced::widget::{container, image};
use iced::{Color, Element, Length};

/// How heavy a symbol's strokes are, like a font's weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Weight {
    Light,
    #[default]
    Regular,
    Medium,
}

/// The symbol `name` (as in the SF Symbols app: `"folder"`, `"trash"`),
/// `size` points square, in `color`; `fallback` is an SVG for when there is
/// no such symbol.
pub fn icon<'a, M: 'a>(
    name: &str,
    fallback: &'static [u8],
    size: f32,
    color: Color,
) -> Element<'a, M> {
    icon_weighted(name, Weight::default(), fallback, size, color)
}

/// [`icon`] with a weight of its own.
pub fn icon_weighted<'a, M: 'a>(
    name: &str,
    weight: Weight,
    fallback: &'static [u8],
    size: f32,
    color: Color,
) -> Element<'a, M> {
    match system::symbol(name, weight, size, color) {
        Some(handle) => container(
            image(handle)
                .width(size)
                .height(size)
                .content_fit(iced::ContentFit::Contain),
        )
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .into(),
        None => crate::widget::icon(fallback, size, color).into(),
    }
}

#[cfg(target_os = "macos")]
mod system {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};

    use iced::Color;
    use iced::widget::image::Handle;
    use objc2::AnyThread;
    use objc2_app_kit::{
        NSBitmapImageRep, NSDeviceRGBColorSpace, NSFontWeightLight, NSFontWeightMedium,
        NSFontWeightRegular, NSGraphicsContext, NSImage, NSImageSymbolConfiguration,
    };
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

    use super::Weight;

    /// Pixels drawn per point: sharp on Retina screens.
    const SCALE: f64 = 2.0;
    /// How large the symbol is drawn for an icon `size` points square:
    /// symbols stand a little over their point size.
    const POINT_SIZE: f64 = 0.82;

    #[derive(PartialEq, Eq, Hash)]
    struct Key {
        name: String,
        weight: Weight,
        size: u32,
        color: [u8; 4],
    }

    /// Each symbol is drawn once per size and colour; later views reuse the
    /// image, so it is uploaded to the GPU once too.
    fn drawn() -> &'static Mutex<HashMap<Key, Option<Handle>>> {
        static DRAWN: OnceLock<Mutex<HashMap<Key, Option<Handle>>>> = OnceLock::new();
        DRAWN.get_or_init(Mutex::default)
    }

    pub fn symbol(name: &str, weight: Weight, size: f32, color: Color) -> Option<Handle> {
        let key = Key {
            name: name.to_owned(),
            weight,
            size: (size * 100.0) as u32,
            color: color.into_rgba8(),
        };
        let mut drawn = drawn().lock().ok()?;
        drawn
            .entry(key)
            .or_insert_with(|| draw(name, weight, f64::from(size), color))
            .clone()
    }

    /// The symbol's shape (its alpha), filled with `color`.
    fn draw(name: &str, weight: Weight, size: f64, color: Color) -> Option<Handle> {
        let weight = unsafe {
            match weight {
                Weight::Light => NSFontWeightLight,
                Weight::Regular => NSFontWeightRegular,
                Weight::Medium => NSFontWeightMedium,
            }
        };
        let config = NSImageSymbolConfiguration::configurationWithPointSize_weight(
            size * POINT_SIZE,
            weight,
        );
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(name),
            None,
        )?
        .imageWithSymbolConfiguration(&config)?;
        let points = image.size();
        let width = (points.width * SCALE).ceil() as isize;
        let height = (points.height * SCALE).ceil() as isize;
        if width <= 0 || height <= 0 {
            return None;
        }
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                width,
                height,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )
        }?;
        // The bitmap is `points` large, at SCALE pixels per point.
        rep.setSize(points);
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        image.drawInRect(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(points.width, points.height),
        ));
        context.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();

        let row = rep.bytesPerRow() as usize;
        let data = rep.bitmapData();
        if data.is_null() {
            return None;
        }
        let (width, height) = (width as usize, height as usize);
        let bytes = unsafe { std::slice::from_raw_parts(data, row * height) };
        let [r, g, b, a] = color.into_rgba8();
        let mut rgba = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                let coverage = bytes[y * row + x * 4 + 3];
                rgba.extend_from_slice(&[r, g, b, ((coverage as u16 * a as u16) / 255) as u8]);
            }
        }
        Some(Handle::from_rgba(width as u32, height as u32, rgba))
    }
}

#[cfg(not(target_os = "macos"))]
mod system {
    use iced::Color;
    use iced::widget::image::Handle;

    use super::Weight;

    pub fn symbol(_name: &str, _weight: Weight, _size: f32, _color: Color) -> Option<Handle> {
        None
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn symbols_are_drawn_and_missing_ones_fall_back() {
        let white = Color::WHITE;
        let Some(image::Handle::Rgba {
            width,
            height,
            pixels,
            ..
        }) = system::symbol("folder", Weight::Regular, 16.0, white)
        else {
            panic!("no folder symbol");
        };
        assert!(width >= 20 && height >= 16, "{width}x{height}");
        // Some pixels are the symbol, some are clear.
        let alphas: Vec<u8> = pixels.chunks(4).map(|p| p[3]).collect();
        assert!(alphas.iter().any(|&a| a > 200));
        assert!(alphas.contains(&0));
        assert!(system::symbol("no.such.symbol.here", Weight::Regular, 16.0, white).is_none());
    }
}
