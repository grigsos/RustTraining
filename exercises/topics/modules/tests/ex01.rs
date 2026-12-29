use modules::ex01::*;

#[test]
fn square_functions() {
    assert_eq!(geometry::square::area(3), 9, "3 * 3");
    assert_eq!(geometry::square::perimeter(3), 12, "4 sides of 3");
}

#[test]
fn cube_surface_area() {
    assert_eq!(geometry::cube::surface_area(3), 54, "6 faces of area 9");
}

#[test]
fn cube_volume() {
    assert_eq!(geometry::cube::volume(3), 27, "3 * 3 * 3");
}

#[test]
fn description() {
    assert_eq!(describe(2), "square 4, cube 8", "check spaces and commas");
}
