use crate::geometry::Region;

const MIN_BLOCK_PIXELS: i32 = 12;
const BLOCKS_ACROSS_SHORT_SIDE: i32 = 3;

pub fn block_size_for(area: Region) -> i32 {
    let short_side = f64::from(area.width.min(area.height));
    MIN_BLOCK_PIXELS.max((short_side / f64::from(BLOCKS_ACROSS_SHORT_SIDE)).round() as i32)
}

fn average_block(pixels: &mut [u8], frame_width: usize, block: Region) {
    let rows = block.y as usize..block.bottom() as usize;
    let columns = block.x as usize..block.right() as usize;
    let mut totals = [0u64; 3];
    for y in rows.clone() {
        for x in columns.clone() {
            let offset = (y * frame_width + x) * 4;
            for (channel, total) in totals.iter_mut().enumerate() {
                *total += u64::from(pixels[offset + channel]);
            }
        }
    }
    let count = (block.width as u64 * block.height as u64).max(1);
    let average = totals.map(|total| ((total as f64 / count as f64).round()) as u8);
    for y in rows {
        for x in columns.clone() {
            let offset = (y * frame_width + x) * 4;
            pixels[offset..offset + 3].copy_from_slice(&average);
        }
    }
}

pub fn pixelate(pixels: &mut [u8], frame_width: usize, area: Region) {
    let size = block_size_for(area);
    let mut top = area.y;
    while top < area.bottom() {
        let mut left = area.x;
        while left < area.right() {
            let block = Region {
                x: left,
                y: top,
                width: size.min(area.right() - left),
                height: size.min(area.bottom() - top),
            };
            average_block(pixels, frame_width, block);
            left += size;
        }
        top += size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_areas_use_the_minimum_block() {
        assert_eq!(
            block_size_for(Region {
                x: 0,
                y: 0,
                width: 10,
                height: 30
            }),
            12
        );
        assert_eq!(
            block_size_for(Region {
                x: 0,
                y: 0,
                width: 90,
                height: 300
            }),
            30
        );
    }

    #[test]
    fn a_block_becomes_its_average_colour() {
        let mut pixels = vec![0, 0, 0, 255, 200, 100, 50, 255];
        pixelate(
            &mut pixels,
            2,
            Region {
                x: 0,
                y: 0,
                width: 2,
                height: 1,
            },
        );
        assert_eq!(pixels, vec![100, 50, 25, 255, 100, 50, 25, 255]);
    }
}
