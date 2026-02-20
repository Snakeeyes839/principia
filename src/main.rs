use std::process;
use std::error::Error;
//use principia::vector;
use principia::sigfig;

fn main() {
    if let Err(e) = run() {
        eprintln!("An error occurred on run: {e}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let i = 10110.001;
    let j = 1.1111110;
    let k = 501.042;
    let l = 0.899;

    println!("{} sigfigs {}", i.to_string(), sigfig::significant_figures(i));
    println!("{} sigfigs {}", j.to_string(), sigfig::significant_figures(j));
    println!("{} sigfigs {}", k.to_string(), sigfig::significant_figures(k));
    println!("{} sigfigs {}", l.to_string(), sigfig::significant_figures(l));

    //let mut vector1 = PositionVector::new();
    //let mut vector2 = PositionVector::new();
    //let mut vector3 = PositionVector::new();
    
    //vector1.set_magnitude(4.0);
    //vector1.set_angle(53.0);
    
    //vector2.set_magnitude(5.0);
    //vector2.set_angle(130.0);
    
    //println!("{vector1:#?}");
    //println!("{vector2:#?}");

    //vector3.set_magnitude(17.8);
    //vector3.set_angle(-90.0);

    //let mut point = PointOfApplication::new();

    //point.append_vector(vector1);
    //point.append_vector(vector2);
    //point.append_vector(vector3);

    //point.vector_addition();

    //println!("{point:#?}");

    Ok (())
}
