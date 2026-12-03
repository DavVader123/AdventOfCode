pub fn get_input_trimmed(day: u8) -> String {
    let path = if cfg!(feature = "test_run") {
        format!("./input/testinput{}.txt", day)
    } else {
        format!("./input/input{}.txt", day)
    };
    let contents = std::fs::read_to_string(path.clone()).expect(format!("Something went wrong reading the file {}", path).as_str());
    contents.trim().to_string()
}

pub fn get_input(day: u8) -> String {
    let path = if cfg!(feature = "test_run") {
        format!("./input/testinput{}.txt", day)
    } else {
        format!("./input/input{}.txt", day)
    };
    let contents = std::fs::read_to_string(path.clone()).expect(format!("Something went wrong reading the file {}", path).as_str());
    contents.to_string()
}

#[derive(Debug, Clone)]
pub struct Point {
    x: usize,
    y: usize,
}

impl Point {
    pub fn new(x: usize, y: usize) -> Point {
        Point { x, y }
    }
    pub fn area(a: &Point, b: &Point) -> usize {
        (a.x.abs_diff(b.x) + 1) * (a.y.abs_diff(b.y) + 1)
    }

    pub fn get_x(&self) -> usize {
        self.x
    }
    pub fn get_y(&self) -> usize {
        self.y
    }
}

#[macro_export] macro_rules! test_println {
    ($($arg:tt)*) => {{
        #[cfg(feature = "test_run")]
        std::println!($($arg)*);
    }};
}
