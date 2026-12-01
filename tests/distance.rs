use app::actions::distance::haversine;

#[laravel::test]
fn identical_points_are_zero_meters_apart() {
    assert_eq!(haversine(48.2082, 16.3738, 48.2082, 16.3738), 0.0);
}

#[laravel::test]
fn one_degree_of_latitude_is_about_111_km() {
    let distance = haversine(0.0, 0.0, 1.0, 0.0);

    assert!((distance - 111_195.0).abs() < 100.0, "{distance}");
}

#[laravel::test]
fn distance_is_symmetric() {
    let there = haversine(48.2082, 16.3738, 48.1986, 16.3417);
    let back = haversine(48.1986, 16.3417, 48.2082, 16.3738);

    assert!((there - back).abs() < 1e-6);
}

#[laravel::test]
fn transatlantic_distance_is_reasonable() {
    // Vienna to New York is roughly 6,800 km...
    let distance = haversine(48.2082, 16.3738, 40.7128, -74.0060);

    assert!((6_700_000.0..6_900_000.0).contains(&distance), "{distance}");
}

#[laravel::test]
fn crossing_the_equator_and_antimeridian_works() {
    assert!((haversine(-0.5, 0.0, 0.5, 0.0) - 111_195.0).abs() < 100.0);
    assert!((haversine(0.0, 179.5, 0.0, -179.5) - 111_195.0).abs() < 100.0);
}
