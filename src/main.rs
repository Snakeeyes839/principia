use std::process;
use std::error::Error;
use principia::vector;
//use principia::sigfig;

fn main() {
    if let Err(e) = run() {
        eprintln!("An error occurred on run: {e}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut vector1 = vector::PositionVector::new();
    let mut vector2 = vector::PositionVector::new();

    vector1.set_magnitude_and_angles(15.0, -45.0, 0.0);
	vector2.set_magnitude_and_angles(8.51, 45.0, 0.0);

    println!("vector1: {vector1}");
    println!("vector2: {vector2}");

    Ok (())
}
