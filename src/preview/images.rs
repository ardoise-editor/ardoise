//! The pictures of a Markdown preview: those of files beside the document
//! and those on the web (`https` only), read and decoded in the background.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use iced::widget::{image, svg};

/// The largest picture read, and how many a document shows.
const MAX_BYTES: u64 = 10 * 1024 * 1024;
pub const MAX_PICTURES: usize = 64;
/// The largest side of a picture decoded.
const MAX_SIDE: u32 = 8192;

/// A picture ready to draw.
#[derive(Debug, Clone)]
pub enum Picture {
    Pixels(image::Handle),
    Vector(svg::Handle),
}

/// The pictures of the document shown, by their address as written in it;
/// `None` while one is being read, or when it can't be.
pub type Pictures = HashMap<String, Option<Picture>>;

/// Where a picture is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    File(PathBuf),
    Web(String),
}

/// Where the picture written `address` in the document of the folder `base`
/// is; `None` for what is not shown (another scheme, a relative path of a
/// document that is nowhere).
pub fn source(address: &str, base: Option<&Path>) -> Option<Source> {
    if address.starts_with("https://") {
        return Some(Source::Web(address.to_string()));
    }
    local_path(address, base).map(Source::File)
}

/// The file an address of the document names: a path, from the folder of the
/// document when relative, without its `#anchor` nor `?query`. `None` for an
/// address with a scheme.
pub fn local_path(address: &str, base: Option<&Path>) -> Option<PathBuf> {
    let path = address.split(['#', '?']).next().unwrap_or_default();
    let scheme = path.split_once(':').is_some_and(|(scheme, _)| {
        // `C:\…` is a path, not a scheme.
        scheme.len() > 1
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    });
    if path.is_empty() || scheme || path.starts_with("//") {
        return None;
    }
    let path = PathBuf::from(super::markdown::percent_decode(path));
    if path.is_absolute() {
        Some(path)
    } else {
        Some(base?.join(path))
    }
}

fn decode(bytes: Vec<u8>) -> Option<Picture> {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]);
    let start = start.trim_start_matches('\u{feff}').trim_start();
    if start.starts_with("<svg") || (start.starts_with("<?xml") && start.contains("<svg")) {
        return Some(Picture::Vector(svg::Handle::from_memory(bytes)));
    }
    let mut reader = ::image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = ::image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    reader.limits(limits);
    let pixels = reader.decode().ok()?.into_rgba8();
    let (width, height) = pixels.dimensions();
    Some(Picture::Pixels(image::Handle::from_rgba(
        width,
        height,
        pixels.into_raw(),
    )))
}

fn read_file(path: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return None;
    }
    std::fs::read(path).ok()
}

async fn download(url: &str) -> Option<Vec<u8>> {
    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("ardoise")
        .build()
        .ok()?;
    let mut response = client.get(url).send().await.ok()?.error_for_status().ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() as u64 > MAX_BYTES {
            return None;
        }
    }
    Some(bytes)
}

/// Reads and decodes a picture, off the interface thread.
pub async fn load(source: Source) -> Option<Picture> {
    let bytes = match &source {
        Source::File(_) => None,
        Source::Web(url) => Some(download(url).await?),
    };
    tokio::task::spawn_blocking(move || match source {
        Source::File(path) => decode(read_file(&path)?),
        Source::Web(_) => decode(bytes?),
    })
    .await
    .ok()
    .flatten()
}

/// A picture made small, with its size.
#[derive(Debug, Clone)]
pub struct Thumbnail {
    pub handle: image::Handle,
    pub size: (u32, u32),
}

/// The largest side of a picture made small.
const THUMBNAIL: u32 = 512;

/// Reads a picture of the disk and makes it small, off the interface thread.
pub async fn thumbnail(path: PathBuf) -> Option<Thumbnail> {
    let read = move || {
        let meta = std::fs::metadata(&path).ok()?;
        if !meta.is_file() || meta.len() > 6 * MAX_BYTES {
            return None;
        }
        let file = std::io::BufReader::new(std::fs::File::open(&path).ok()?);
        let mut reader = ::image::ImageReader::new(file).with_guessed_format().ok()?;
        let mut limits = ::image::Limits::default();
        limits.max_image_width = Some(2 * MAX_SIDE);
        limits.max_image_height = Some(2 * MAX_SIDE);
        reader.limits(limits);
        let mut whole = reader.decode().ok()?;
        if whole.width().max(whole.height()) > THUMBNAIL {
            whole = whole.thumbnail(THUMBNAIL, THUMBNAIL);
        }
        let pixels = whole.into_rgba8();
        let size = pixels.dimensions();
        Some(Thumbnail {
            handle: image::Handle::from_rgba(size.0, size.1, pixels.into_raw()),
            size,
        })
    };
    tokio::task::spawn_blocking(read).await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_a_file_beside_the_document_or_an_https_address() {
        let base = Some(Path::new("/docs"));
        assert_eq!(
            source("img/a%20b.png?raw=1", base),
            Some(Source::File("/docs/img/a b.png".into()))
        );
        assert_eq!(
            source("/abs.png", None),
            Some(Source::File("/abs.png".into()))
        );
        assert_eq!(
            source("https://x.org/a.svg", base),
            Some(Source::Web("https://x.org/a.svg".into()))
        );
        for refused in [
            "http://x.org/a.png",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:image/png;base64,AA",
            "//x.org/a.png",
        ] {
            assert_eq!(source(refused, base), None, "{refused}");
        }
        assert_eq!(source("a.png", None), None);
    }

    #[test]
    fn pixels_and_vectors_are_decoded_and_the_rest_is_not() {
        let mut png = Vec::new();
        ::image::RgbaImage::new(3, 2)
            .write_to(
                &mut std::io::Cursor::new(&mut png),
                ::image::ImageFormat::Png,
            )
            .unwrap();
        assert!(matches!(decode(png), Some(Picture::Pixels(_))));
        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_vec();
        assert!(matches!(decode(svg), Some(Picture::Vector(_))));
        assert!(decode(b"not a picture".to_vec()).is_none());
    }
}
