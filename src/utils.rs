use std::ops::{Add, Sub};

pub fn get_input_trimmed(day: u8) -> String {
    let path = if cfg!(feature = "test_run") {
        format!("./input/testinput{}.txt", day)
    } else {
        format!("./input/input{}.txt", day)
    };
    let contents = std::fs::read_to_string(path.clone()).expect(format!("Something went wrong reading the file {}", path).as_str());
    contents.trim().to_string()
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Point {
    x: i32,
    y: i32,
}

#[allow(unused)]
impl Point {
    pub fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    pub fn area(a: &Point, b: &Point) -> usize {
        ((a.x.abs_diff(b.x) + 1) * (a.y.abs_diff(b.y) + 1)) as usize
    }

    pub fn euclidean_dist(a: &Point, b: &Point) -> f64 {
        let x_diff = a.x.abs_diff(b.x).pow(2);
        let y_diff = a.y.abs_diff(b.y).pow(2);
        ((x_diff + y_diff) as f64).sqrt()
    }

    pub fn get_x(&self) -> i32 {
        self.x
    }

    pub fn get_y(&self) -> i32 {
        self.y
    }

    pub fn sub(&self, other: &Point) -> Point {
        Point::new(self.x - other.x, self.y - other.y)
    }

    pub fn add(&self, other: &Point) -> Point {
        Point::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, other: Point) -> Self::Output {
        Point::new(self.x - other.x, self.y - other.y)
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Self::Output {
        Point::new(self.x + other.x, self.y + other.y)
    }
}

#[macro_export] macro_rules! test_println {
    ($($arg:tt)*) => {{
        #[cfg(feature = "test_run")]
        std::println!($($arg)*);
    }};
}
