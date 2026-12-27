//! Files and pictures, wherever the game runs (see `duel_core::plat`).

use std::path::Path;

use gpui_kit::{ImageSource, Img};

pub use duel_core::plat::Files;

/// GPUI's `img`. In a browser GPUI can't read a picture's file, so one named
/// by its path is fetched from beside the page.
pub fn img(source: impl Into<ImageSource>) -> Img {
    #[cfg(target_family = "wasm")]
    {
        use gpui_kit::Resource;
        let source = match source.into() {
            ImageSource::Resource(Resource::Path(p)) => {
                ImageSource::Resource(Resource::Uri(duel_core::plat::web::url(&p.to_string_lossy()).into()))
            }
            other => other,
        };
        gpui_kit::img(source)
    }
    #[cfg(not(target_family = "wasm"))]
    gpui_kit::img(source)
}

/// `image::open`.
pub fn open_image(path: &Path) -> image::ImageResult<image::DynamicImage> {
    #[cfg(target_family = "wasm")]
    return image::load_from_memory(&duel_core::plat::fs::read(path).map_err(image::ImageError::IoError)?);
    #[cfg(not(target_family = "wasm"))]
    image::ImageReader::open(path).map_err(image::ImageError::IoError)?.with_guessed_format().map_err(image::ImageError::IoError)?.decode()
}

/// `image::image_dimensions`.
pub fn image_size(path: &Path) -> image::ImageResult<(u32, u32)> {
    #[cfg(target_family = "wasm")]
    {
        let bytes = duel_core::plat::fs::read(path).map_err(image::ImageError::IoError)?;
        image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(image::ImageError::IoError)?.into_dimensions()
    }
    #[cfg(not(target_family = "wasm"))]
    image::ImageReader::open(path).map_err(image::ImageError::IoError)?.with_guessed_format().map_err(image::ImageError::IoError)?.into_dimensions()
}
