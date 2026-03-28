#[derive(Debug, PartialEq)]
pub struct Rectangle {
    height: u32,
    width: u32,
}

impl Rectangle {
    pub fn new(height: u32, width: u32) -> Self {
        Self { height, width }
    }

    pub fn square(size: u32) -> Self {
        Self {
            height: size,
            width: size,
        }
    }

    pub fn area(&self) -> u32 {
        self.height * self.width
    }

    pub fn perimeter(&self) -> u32 {
        2 * (self.height + self.width)
    }

    pub fn can_hold(&self, other: &Rectangle) -> bool {
        if self.width > other.width && self.height > other.height {
            true
        } else {
            false
        }
    }
}

#[test]
fn rectangle_new_returns_rectangle() {
    let result = Rectangle::new(20, 10);
    let expected = Rectangle {
        height: 20,
        width: 10,
    };
    assert_eq!(result, expected)
}

#[test]
fn area_10_10_return_20() {
    let rect = Rectangle::new(10, 10);
    let result = rect.area();
    let expected = 100;
    assert_eq!(result, expected, "expected: {expected}, got: {result}");
}

#[test]
fn perimeter_40_10_return_100() {
    let rect = Rectangle::new(40, 10);
    let result = rect.perimeter();
    let want = 100;
    assert_eq!(result, want, "expected: {want}, got: {result}");
}

#[test]
fn rect1_can_hold_rect2_returns_true() {
    let rect1 = Rectangle::new(20, 20);
    let rect2 = Rectangle::new(10, 10);
    let result = rect1.can_hold(&rect2);
    assert_eq!(result, true, "want: true, got: {result}");
}

#[test]
fn square_4_returns_rectangle_4_4() {
    let result = Rectangle::square(4);
    let expected = Rectangle {
        height: 4,
        width: 4,
    };
    assert_eq!(result, expected);
}
