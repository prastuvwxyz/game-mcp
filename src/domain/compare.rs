//! Are two pictures the same to a person? Small steps of colour do not count; points that differ are shown in red.

use super::effect::Drawn;

/// From here on a person sees two colours, of a largest difference of 1. As pixelmatch has it.
const SEEN: f32 = 0.1;

#[derive(Debug, PartialEq)]
pub enum Compared {
    /// Width and height, before and now.
    Size([(u32, u32); 2]),
    /// Percent of the points that differ, and where: the picture, pale, with those points in red.
    Points(f64, Drawn),
}

pub fn compare(before: &Drawn, now: &Drawn) -> Compared {
    let size = |it: &Drawn| (it.width, it.height);
    if size(before) != size(now) {
        return Compared::Size([size(before), size(now)]);
    }
    let (old, _) = before.pixels.as_chunks::<4>();
    let (new, _) = now.pixels.as_chunks::<4>();
    let mut differ = 0_u32;
    let pixels = old
        .iter()
        .zip(new)
        .flat_map(|(old, new)| {
            if old != new && distance(*old, *new) > SEEN {
                differ += 1;
                return [230, 0, 40, 255];
            }
            let pale = |colour: u8| 200 + colour / 5;
            [pale(new[0]), pale(new[1]), pale(new[2]), 255]
        })
        .collect();
    let percent = f64::from(differ) * 100.0 / f64::from((now.width * now.height).max(1));
    let picture = Drawn {
        width: now.width,
        height: now.height,
        pixels,
    };
    Compared::Points(percent, picture)
}

/// How far apart two colours look, 0 to 1: brightness counts most (YIQ).
fn distance(a: [u8; 4], b: [u8; 4]) -> f32 {
    let d = |i: usize| f32::from(a[i]) - f32::from(b[i]);
    let (r, g, b) = (d(0), d(1), d(2));
    let y = 0.299 * r + 0.587 * g + 0.114 * b;
    let i = 0.596 * r - 0.274 * g - 0.322 * b;
    let q = 0.211 * r - 0.523 * g + 0.312 * b;
    ((0.5053 * y * y + 0.299 * i * i + 0.1957 * q * q) / 35_215.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(colours: &[[u8; 3]]) -> Drawn {
        Drawn {
            width: u32::try_from(colours.len()).unwrap(),
            height: 1,
            pixels: colours
                .iter()
                .flat_map(|[r, g, b]| [*r, *g, *b, 255])
                .collect(),
        }
    }

    #[test]
    fn only_what_is_seen_counts() {
        let grass = [90, 160, 60];
        let before = picture(&[grass; 4]);
        let percent = |now: &Drawn| match compare(&before, now) {
            Compared::Points(percent, _) => percent,
            Compared::Size(_) => panic!("the same size"),
        };
        assert_eq!(percent(&before), 0.0);
        assert_eq!(
            percent(&picture(&[[92, 163, 61], grass, grass, grass])),
            0.0
        );
        assert_eq!(
            percent(&picture(&[[200, 60, 60], grass, grass, grass])),
            25.0
        );
        assert_eq!(
            compare(&before, &picture(&[grass; 3])),
            Compared::Size([(4, 1), (3, 1)])
        );
    }
}
