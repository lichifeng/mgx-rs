use crate::Error;
use crate::Parser;
use crate::Record;
use crate::mapcolors::{MAP_COLORS, PLAYER_COLORS};
use anyhow::{Result, anyhow, bail};
use image::Rgb;
use imageproc::drawing::draw_filled_circle_mut;

/// Generate minimap from map data. Save it to `savename.png`
pub fn draw_map<T: AsRef<[u8]>>(
    rec: &Record,
    parser: &Parser<T>,
    savename: impl AsRef<std::path::Path>,
) -> crate::Result<()> {
    let img = render_map(rec, parser).map_err(Error::from)?;
    img.save(savename).map_err(Error::from)?;
    Ok(())
}

/// Render the minimap and return PNG-encoded bytes.
///
/// Same image as [`draw_map`], but without touching the filesystem — useful for
/// in-memory pipelines and for WebAssembly builds.
pub fn draw_map_png<T: AsRef<[u8]>>(rec: &Record, parser: &Parser<T>) -> crate::Result<Vec<u8>> {
    let img = render_map(rec, parser).map_err(Error::from)?;

    let mut cursor = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img).write_to(&mut cursor, image::ImageFormat::Png).map_err(Error::from)?;
    Ok(cursor.into_inner())
}

/// Build the minimap image from the parsed map data.
fn render_map<T: AsRef<[u8]>>(rec: &Record, parser: &Parser<T>) -> Result<image::RgbImage> {
    let offset = rec.debug.mappos.ok_or_else(|| anyhow!("No offset"))?;

    let src_width = rec.mapx.ok_or_else(|| anyhow!("No mapx"))? as u32;
    let src_height = rec.mapy.ok_or_else(|| anyhow!("No mapy"))? as u32;
    if src_width == 0 || src_height == 0 {
        bail!("Invalid map size: {}x{}", src_width, src_height);
    }

    // Map data may be missing when parsing stopped early; never index past the header buffer.
    let rawdata = parser.header_data().get(offset..).ok_or_else(|| anyhow!("Map data offset is out of range"))?;
    let first = *rawdata.first().ok_or_else(|| anyhow!("Map data is empty"))?;

    let mut img = image::RgbImage::new(src_width, src_height);

    let is_legacy = first != 0xff;
    let (terrain_offset, elevation_offset, struct_len) = if is_legacy { (0, 1, 2) } else { (1, 2, 4) };

    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let cur_offset = ((y * src_width + x) * struct_len) as usize;
        let rightbottom_offset = (((y + 1) * src_width + x + 1) * struct_len) as usize;
        let mut elevation = 1;

        let truncated = || anyhow!("Truncated map data at player slot offset");
        if x < src_width - 1 && y < src_height - 1 {
            let current = *rawdata.get(cur_offset + elevation_offset).ok_or_else(truncated)?;
            let rightbottom = *rawdata.get(rightbottom_offset + elevation_offset).ok_or_else(truncated)?;
            if current > rightbottom {
                elevation = 0;
            } else if current < rightbottom {
                elevation = 2;
            }
        }

        let terrain = usize::from(*rawdata.get(cur_offset + terrain_offset).ok_or_else(truncated)?);
        let colors = MAP_COLORS.get(terrain).ok_or_else(|| anyhow!("Unknown terrain id: {}", terrain))?;
        *pixel = Rgb(colors[elevation]);
    }

    for player in &rec.players {
        if !player.isvalid() {
            continue;
        }

        if let (Some(x), Some(y), Some(color_id)) = (player.initx, player.inity, player.colorid) {
            if !(0.0..src_width as f32).contains(&x) || !(0.0..src_height as f32).contains(&y) {
                continue;
            }
            let color =
                PLAYER_COLORS.get(color_id as usize).ok_or_else(|| anyhow!("Unknown player color id: {}", color_id))?;
            let rgb = image::Rgb([color[0] as u8, color[1] as u8, color[2] as u8]);

            // Draw players as dots
            let radius_small = 4;
            draw_filled_circle_mut(&mut img, (x as i32, y as i32), radius_small, rgb);
        }
    }

    Ok(img)
}
