pub fn line(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x0, mut y0) = a;
    let (x1, y1) = b;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut points = Vec::new();

    loop {
        points.push((x0, y0));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    points
}

pub fn rect(a: (i32, i32), b: (i32, i32), filled: bool) -> Vec<(i32, i32)> {
    let x0 = a.0.min(b.0);
    let x1 = a.0.max(b.0);
    let y0 = a.1.min(b.1);
    let y1 = a.1.max(b.1);
    let mut points = Vec::new();

    for y in y0..=y1 {
        for x in x0..=x1 {
            if filled || x == x0 || x == x1 || y == y0 || y == y1 {
                points.push((x, y));
            }
        }
    }
    points
}

pub fn circle(center: (i32, i32), radius: i32, filled: bool) -> Vec<(i32, i32)> {
    let (cx, cy) = center;
    let r = radius.max(0);
    let mut points = Vec::new();

    if filled {
        for dy in -r..=r {
            let dx = (((r * r - dy * dy) as f64).sqrt()).round() as i32;
            for x in -dx..=dx {
                points.push((cx + x, cy + dy));
            }
        }
    } else {
        let mut x = r;
        let mut y = 0;
        let mut err = 1 - r;

        while x >= y {
            for (sx, sy) in [
                (x, y),
                (y, x),
                (-y, x),
                (-x, y),
                (-x, -y),
                (-y, -x),
                (y, -x),
                (x, -y),
            ] {
                points.push((cx + sx, cy + sy));
            }
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_covers_both_ends() {
        let points = line((1, 2), (7, 5));
        assert_eq!(points.first(), Some(&(1, 2)));
        assert_eq!(points.last(), Some(&(7, 5)));
        assert_eq!(points.len(), 7);
        for pair in points.windows(2) {
            assert!((pair[0].0 - pair[1].0).abs() <= 1);
            assert!((pair[0].1 - pair[1].1).abs() <= 1);
        }
    }

    #[test]
    fn hollow_rect_keeps_inside_empty() {
        let points = rect((0, 0), (4, 3), false);
        assert_eq!(points.len(), 14);
        assert!(points.contains(&(4, 3)));
        assert!(!points.contains(&(2, 1)));
    }

    #[test]
    fn filled_rect_covers_area() {
        assert_eq!(rect((2, 2), (0, 0), true).len(), 9);
    }

    #[test]
    fn filled_circle_contains_center() {
        let points = circle((10, 10), 4, true);
        assert!(points.contains(&(10, 10)));
        assert!(points.contains(&(10, 6)));
        assert!(
            points
                .iter()
                .all(|(x, y)| x.abs_diff(10).max(y.abs_diff(10)) <= 4)
        );
    }

    #[test]
    fn outline_circle_has_no_centre() {
        let points = circle((10, 10), 5, false);
        assert!(!points.contains(&(10, 10)));
        assert!(points.contains(&(10, 5)));
        assert!(points.contains(&(15, 10)));
    }
}
