use super::{FishImage, MAX_SNAPSHOT_SIDE, RoeError};

pub(super) const FSH_MAGIC: &[u8] = &[0x1A, 0xAA, 0x55, 0x5A];

const ROE_LENGTH: usize = 1548;
const ROE_HEADER: usize = 20;
const APPEARANCE_OFFSET: usize = 0x26C;
const SECTION_HEADER: usize = 16;
const FRAME_HEADER: usize = 30;

pub(super) fn is_roe(bytes: &[u8]) -> bool {
    bytes.len() == ROE_LENGTH && matches!(bytes[..2], [0 | 32, 0])
}

#[derive(Debug)]
pub struct LegacyRoe {
    author: String,
    sterile: bool,
    scale: u8,
}

impl LegacyRoe {
    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn sterile(&self) -> bool {
        self.sterile
    }

    pub fn scale(&self) -> u8 {
        self.scale
    }

    pub(super) fn decode(bytes: &[u8]) -> Result<Self, RoeError> {
        let selectors = bytes[0x3C..0xAC].chunks_exact(2);
        if selectors
            .into_iter()
            .any(|word| i16::from_le_bytes([word[0], word[1]]).unsigned_abs() >= 64)
        {
            return Err(RoeError::InvalidFile);
        }
        let mut author = [0; 16];
        for (out, byte) in author.iter_mut().zip(&bytes[4..ROE_HEADER]) {
            *out = byte.rotate_left(4);
        }
        Ok(Self {
            author: display_text(&author),
            sterile: bytes[0] & 0x20 != 0,
            scale: bytes[APPEARANCE_OFFSET],
        })
    }
}

#[derive(Debug)]
pub struct LegacyFsh {
    name: String,
    scale: u8,
    image: FishImage,
}

impl LegacyFsh {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn scale(&self) -> u8 {
        self.scale
    }

    pub fn image(&self) -> &FishImage {
        &self.image
    }

    pub(super) fn decode(bytes: &[u8]) -> Result<Self, RoeError> {
        let name = display_text(bytes.get(10..42).ok_or(RoeError::InvalidFile)?);
        let payload = section(bytes, 0x83)?;
        if payload.len() != SECTION_HEADER + ROE_LENGTH - ROE_HEADER {
            return Err(RoeError::InvalidFile);
        }
        let scale = payload[SECTION_HEADER + APPEARANCE_OFFSET - ROE_HEADER];
        let frame = section(bytes, 0x8B)?;
        let image = decode_frame(frame).ok_or(RoeError::InvalidFile)?;
        Ok(Self { name, scale, image })
    }
}

fn display_text(field: &[u8]) -> String {
    field
        .iter()
        .copied()
        .take_while(|&byte| byte != 0)
        .map(|byte| match byte {
            0x20..=0x7E => char::from(byte),
            _ => '\u{FFFD}',
        })
        .collect::<String>()
        .trim()
        .into()
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?) as usize)
}

fn section(bytes: &[u8], offset: usize) -> Result<&[u8], RoeError> {
    let offset = u32_at(bytes, offset).ok_or(RoeError::InvalidFile)?;
    let bytes = bytes.get(offset..).ok_or(RoeError::InvalidFile)?;
    let end = u32_at(bytes, 0).and_then(|length| length.checked_add(SECTION_HEADER));
    bytes
        .get(..end.ok_or(RoeError::InvalidFile)?)
        .ok_or(RoeError::InvalidFile)
}

fn decode_frame(frame: &[u8]) -> Option<FishImage> {
    let width = usize::from(u16_at(frame, 26)?);
    let height = usize::from(u16_at(frame, 28)?);
    if !(1..=MAX_SNAPSHOT_SIDE).contains(&width) || !(1..=MAX_SNAPSHOT_SIDE).contains(&height) {
        return None;
    }
    let palette = fish_palette();
    let mut rgba = vec![0; width * height * 4];
    let mut data = frame.get(FRAME_HEADER..)?;
    let mut row = 0;
    let mut has_pixels = false;
    while !data.is_empty() {
        let length = usize::from(u16_at(data, 0)?);
        let position = u16_at(data, 2)? as i16;
        let pixels = data.get(4..4 + length)?;
        data = &data[4 + length..];
        row += usize::from(position >= 0);
        // Some original captures store a final row beyond the displayed frame.
        if row >= height {
            continue;
        }
        let x = usize::from(position.unsigned_abs());
        if x + length > width {
            return None;
        }
        has_pixels |= !pixels.is_empty();
        let start = (row * width + x) * 4;
        for (pixel, &index) in rgba[start..start + length * 4]
            .chunks_exact_mut(4)
            .zip(pixels)
        {
            pixel.copy_from_slice(palette.get(usize::from(index).checked_sub(16)?)?);
        }
    }
    has_pixels.then_some(FishImage {
        size: [width, height],
        rgba,
    })
}

fn fish_palette() -> [[u8; 4]; 240] {
    let mut palette = [[0; 4]; 240];
    let mut index = 0;
    for (saturation, hues) in [1_usize, 6, 12, 15, 15, 16].into_iter().enumerate() {
        for value in 0..=6 - saturation {
            let channel = |step: usize| {
                // HSV colour levels are truncated to VGA's six-bit range.
                let numerator = 21 * (value * hues + saturation * step);
                let level = numerator.saturating_sub(1) / (2 * hues);
                let level = if step == 0 && value == 2 && matches!(saturation, 3 | 4) {
                    // These two ramps in the original palette round their low component up.
                    21
                } else {
                    level
                };
                level as u8 * 4
            };
            for hue in 0..hues {
                let offset = (hue * 6) % hues;
                let [high, low, rising, falling] = [hues, 0, offset, hues - offset].map(channel);
                let [r, g, b] = match (hue * 6) / hues {
                    0 => [high, rising, low],
                    1 => [falling, high, low],
                    2 => [low, high, rising],
                    3 => [low, falling, high],
                    4 => [rising, low, high],
                    _ => [high, low, falling],
                };
                palette[index] = [r, g, b, 255];
                index += 1;
            }
        }
    }
    palette
}
