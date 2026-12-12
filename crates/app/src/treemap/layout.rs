//! Squarified treemap layout: weights in, rectangles that tile a `width` x `height` area out.

/// One tile's place, in the same units as the area given to [`squarify`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Lays `weights` out biggest-first in `width` x `height`, with tiles as square as the order
/// allows (Bruls, Huizing and van Wijk's squarified treemap). Zero weights are skipped.
pub(super) fn squarify(weights: &[u64], width: f64, height: f64) -> Vec<Rect> {
    let mut rects = vec![
        Rect {
            x: 0.,
            y: 0.,
            w: 0.,
            h: 0.,
        };
        weights.len()
    ];
    let total: f64 = weights.iter().map(|&w| w as f64).sum();
    if total <= 0. || width <= 0. || height <= 0. {
        return rects;
    }
    let scale = width * height / total;
    let mut order: Vec<usize> = (0..weights.len()).filter(|&i| weights[i] > 0).collect();
    order.sort_by(|&a, &b| weights[b].cmp(&weights[a]).then_with(|| a.cmp(&b)));
    let areas: Vec<f64> = order.iter().map(|&i| weights[i] as f64 * scale).collect();

    let (mut x, mut y, mut w, mut h) = (0., 0., width, height);
    let mut start = 0;
    while start < areas.len() {
        let side = w.min(h);
        let mut end = start + 1;
        let mut worst = row_worst(&areas[start..end], side);
        while end < areas.len() {
            let next = row_worst(&areas[start..=end], side);
            if next > worst {
                break;
            }
            worst = next;
            end += 1;
        }
        let row = &areas[start..end];
        let sum: f64 = row.iter().sum();
        if w >= h {
            let row_w = (sum / h).min(w);
            let mut top = y;
            for (offset, area) in row.iter().enumerate() {
                let tile_h = if row_w > 0. { area / row_w } else { 0. };
                let ix = order[start + offset];
                rects[ix] = Rect {
                    x,
                    y: top,
                    w: row_w,
                    h: tile_h,
                };
                top += tile_h;
            }
            x += row_w;
            w -= row_w;
        } else {
            let row_h = (sum / w).min(h);
            let mut left = x;
            for (offset, area) in row.iter().enumerate() {
                let tile_w = if row_h > 0. { area / row_h } else { 0. };
                let ix = order[start + offset];
                rects[ix] = Rect {
                    x: left,
                    y,
                    w: tile_w,
                    h: row_h,
                };
                left += tile_w;
            }
            y += row_h;
            h -= row_h;
        }
        start = end;
    }
    rects
}

fn row_worst(row: &[f64], side: f64) -> f64 {
    let sum: f64 = row.iter().sum();
    let max = row.iter().copied().fold(0., f64::max);
    let min = row.iter().copied().fold(f64::INFINITY, f64::min);
    if sum <= 0. || min <= 0. || side <= 0. {
        return f64::INFINITY;
    }
    (side * side * max / (sum * sum)).max(sum * sum / (side * side * min))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(rect: &Rect) -> f64 {
        rect.w * rect.h
    }

    #[test]
    fn tiles_fill_the_area_without_overlapping() {
        let weights = [50, 25, 15, 6, 3, 1];
        let rects = squarify(&weights, 160., 100.);
        let total: f64 = rects.iter().map(area).sum();
        assert!((total - 16_000.).abs() < 0.001, "{total}");
        for (ix, a) in rects.iter().enumerate() {
            assert!(a.w >= 0. && a.h >= 0., "{a:?}");
            for b in &rects[ix + 1..] {
                let overlap = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
                let down = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
                assert!(overlap <= 0.001 || down <= 0.001, "{a:?} overlaps {b:?}");
            }
        }
    }

    #[test]
    fn the_biggest_weight_gets_the_biggest_tile() {
        let rects = squarify(&[1, 4, 2], 100., 100.);
        let mut by_weight = rects
            .iter()
            .enumerate()
            .map(|(ix, r)| ([1, 4, 2][ix], area(r)))
            .collect::<Vec<_>>();
        by_weight.sort_by_key(|(weight, _)| *weight);
        assert!(by_weight.windows(2).all(|w| w[0].1 <= w[1].1));
    }

    #[test]
    fn zero_weights_get_no_tile() {
        let rects = squarify(&[0, 10, 0], 100., 100.);
        assert_eq!(rects[0].w, 0.);
        assert_eq!(rects[2].w, 0.);
        assert!(area(&rects[1]) > 0.);
    }
}
