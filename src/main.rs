//demonstrating structs,
// finding area of rectangle
use rectangle::Rectangle;

fn main() {
    let rect1 = Rectangle::new(30, 20);
    println!("Rectangle: {:?}\nArea: {}", rect1, rect1.area());

    let rect2 = Rectangle::square(20);
    println!("Rect2: {:?}\nArea: {}", rect2, rect2.area());

    let rect3 = Rectangle::new(40, 30);
    println!("rect3: {:?}\nArea: {}", rect3, rect3.area());

    println!("Can rect3 hold rect1? {}", rect3.can_hold(&rect1));
    println!("Can rect3 hold rect2? {}", rect3.can_hold(&rect2));
    println!("Can rect2 hold rect1? {}", rect2.can_hold(&rect1));
}
