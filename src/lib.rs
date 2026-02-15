use std::f64::consts;

const NUM_DECIMALS: i32 = 2;

fn round_n_decimal_places(a: f64, decimal_places: i32) -> f64 {
	let precision = 10.0_f64.powi(decimal_places);

	f64::trunc((a * precision).round()) / precision
}

#[derive(PartialEq, Debug)]
struct UnitVector {
	i: f64,
	j: f64,
}

#[derive(PartialEq, Debug)]
pub struct PositionVector {
	magnitude: f64,
	angle: f64,
	unit_vector: UnitVector,
}

impl PositionVector {
	pub fn new() -> PositionVector {
		PositionVector {
			magnitude: 0.0,
			angle: 0.0,
			unit_vector: UnitVector {i: 0.0, j: 0.0},
		}
	}

	pub fn set_magnitude(&mut self, magnitude: f64) {
		self.magnitude = magnitude.abs();
		self.calc_unit_vector();
	}

	pub fn set_angle(&mut self, angle: f64) {
		self.angle = angle;
		self.calc_unit_vector();
	}

	pub fn set_unit_vector(&mut self, i: f64, j: f64) {
		self.unit_vector.i = round_n_decimal_places(i, NUM_DECIMALS);
		self.unit_vector.j = round_n_decimal_places(j, NUM_DECIMALS);
		self.calc_magnitude_and_angle();
	}

	fn calc_unit_vector(&mut self) {
		let radians = self.angle * (consts::PI / 180.0);

		// truncate to 2 decimal places (eventually implement sig-digs)
		let i_trunc = round_n_decimal_places(self.magnitude * radians.cos(), NUM_DECIMALS);
		let j_trunc = round_n_decimal_places(self.magnitude * radians.sin(), NUM_DECIMALS);

		self.unit_vector.i = i_trunc;
		self.unit_vector.j = j_trunc;
	}

	fn calc_magnitude_and_angle(&mut self) {

		// The magnitude is the hypotenuse of the i and j vectors
		let magnitude = self.unit_vector.i.hypot(self.unit_vector.j);
		let mag_trunc = round_n_decimal_places(magnitude, NUM_DECIMALS);

		self.magnitude = mag_trunc;

		let radians = (self.unit_vector.j / self.unit_vector.i).atan();
		let angle = radians * (180.0 / consts::PI);

		self.angle = round_n_decimal_places(angle, NUM_DECIMALS);
	}
}



// Point from which multiple vectors can be applied
#[derive(Debug)]
pub struct PointOfApplication {
	applied_vector: Vec<PositionVector>,
	resultant: PositionVector,
}

impl PointOfApplication {
	pub fn new() -> PointOfApplication{
		PointOfApplication {
			applied_vector: vec!(),
			resultant: PositionVector::new(),
		}
	}

	pub fn append_vector(&mut self, v: PositionVector) {
		self.applied_vector.push(v);
	}

	pub fn vector_addition<'a>(&'a mut self) -> &'a PositionVector {
		let i = self.applied_vector.iter().map(|u_v| u_v.unit_vector.i).sum();
		let j = self.applied_vector.iter().map(|u_v| u_v.unit_vector.j).sum();

		self.resultant = PositionVector::new();
		self.resultant.set_unit_vector(i, j);
		
		&self.resultant
	}

	pub fn vector_subtraction<'a>(&'a self) -> &'a PositionVector {
		// Not communicative, would need to select an order for Vectors
		unimplemented!();
	}

	pub fn scalar_product(&self) -> Option<f64> {
		// Only can be applied to two vectors
		if self.applied_vector.len() == 2 {
			let magAB: f64 = self.applied_vector.iter().map(|u_v| u_v.magnitude).product();
			let mut iter = self.applied_vector.iter();

			let angle_a = iter.next()
							  .unwrap()
							  .angle;

			let angle_b = iter.next()
							  .unwrap()
							  .angle;

			let angle_diff = (angle_b - angle_a) * (consts::PI / 180.0);

			return Some(round_n_decimal_places(magAB * angle_diff.cos(), NUM_DECIMALS))
		}
		None
		// MagnitudeA * MagnitudeB * cos(angle_betweenAB)
	}

	pub fn vector_product<'a>(&'a self) -> &'a PositionVector {
		// Not communicative, would need to select an order for Vectors
		// Cx = AyBz - AzBy, Cy = AzBx - AxBz, Cz = AxBy - AyBx
		unimplemented!();
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn new_vector_point() {
		let vector_point = PositionVector::new();

		assert_eq!(
			vector_point, 
			PositionVector{
				magnitude: 0.0,
				angle: 0.0, 
				unit_vector: UnitVector{i: 0.0, j: 0.0}
			});
	}
		
	#[test]
	fn set_vector_point_magnitude() {
		let mut vector_point = PositionVector {
			magnitude: 0.0,
			angle: 0.0, 
			unit_vector: UnitVector{i: 0.0, j: 0.0}
		};

		vector_point.set_magnitude(20.0);

		assert_eq!(
			vector_point, 
			PositionVector{
				magnitude: 20.0,
				angle: 0.0, 
				unit_vector: UnitVector{i: 20.0, j: 0.0}
			});
	}

	#[test]
	fn set_vector_point_negative_magnitude_with_angle_neg_90() {
		let mut vector_point = PositionVector {
			magnitude: 0.0,
			angle: -90.0, 
			unit_vector: UnitVector{i: 0.0, j: 0.0}
		};

		vector_point.set_magnitude(-100.0);

		assert_eq!(
			vector_point, 
			PositionVector{
				magnitude: 100.0,
				angle: -90.0, 
				unit_vector: UnitVector{i: 0.0, j: -100.0}
			});
	}

	#[test]
	fn set_vector_point_angle() {
		let mut vector_point = PositionVector {
			magnitude: 0.0,
			angle: 0.0, 
			unit_vector: UnitVector{i: 0.0, j: 0.0}
		};

		vector_point.set_angle(15.0);

		assert_eq!(
			vector_point, 
			PositionVector{
				magnitude: 0.0,
				angle: 15.0, 
				unit_vector: UnitVector{i: 0.0, j: 0.0}
			});
	}

	#[test]
	fn set_vector_point_magnitude_and_angle() {
		let mut vector_point = PositionVector {
			magnitude: 0.0,
			angle: 0.0, 
			unit_vector: UnitVector{i: 0.0, j: 0.0}
		};

		vector_point.set_magnitude(30.0);
		vector_point.set_angle(-15.0);

		assert_eq!(
			vector_point, 
			PositionVector{
				magnitude: 30.0,
				angle: -15.0, 
				unit_vector: UnitVector{i: 28.98, j: -7.76}
			});
	}

	#[test]
	fn set_vector_point_unit_vector() {
		let mut vector_point = PositionVector {
			magnitude: 0.0,
			angle: 0.0, 
			unit_vector: UnitVector{i: 0.0, j: 0.0}
		};

		vector_point.set_unit_vector(-18.0, 24.0);

		assert_eq!(
			vector_point, 
			PositionVector{
				magnitude: 30.0,
				angle: -53.13, 
				unit_vector: UnitVector{i: -18.0, j: 24.0}
			});
	}

	#[test]
	fn adding_3_vectors() {
		let vector1 = PositionVector {
			magnitude: 10.5,
			angle: 53.0, 
			unit_vector: UnitVector{i: 6.32, j: 8.39}
		};

		let vector2 = PositionVector {
			magnitude: 16.1,
			angle: -33.0, 
			unit_vector: UnitVector{i: 13.5, j: -8.77}
		};

		let vector3 = PositionVector {
			magnitude: 4.0,
			angle: 90.0, 
			unit_vector: UnitVector{i: 0.0, j: 4.0}
		};

		let mut point = PointOfApplication::new();

		point.append_vector(vector1);
		point.append_vector(vector2);
		point.append_vector(vector3);


		assert_eq!(
			*point.vector_addition(), 
			PositionVector{
				magnitude: 20.15,
				angle: 10.35, 
				unit_vector: UnitVector{i: 19.82, j: 3.62}
			});
	}

	#[test]
	fn one_scalar_product() {
		let vector1 = PositionVector {
			magnitude: 5.0,
			angle: 53.0, 
			unit_vector: UnitVector{i: 2.41, j: 3.19}
		};

		let mut point = PointOfApplication::new();

		point.append_vector(vector1);

		assert_eq!(
			point.scalar_product(), 
			None
		);
	}

	#[test]
	fn two_scalar_product() {
		let vector1 = PositionVector {
			magnitude: 5.0,
			angle: 53.0, 
			unit_vector: UnitVector{i: 2.41, j: 3.19}
		};

		let vector2 = PositionVector {
			magnitude: 4.0,
			angle: 130.0, 
			unit_vector: UnitVector{i: -3.21, j: 3.83}
		};


		let mut point = PointOfApplication::new();

		point.append_vector(vector1);
		point.append_vector(vector2);

		assert_eq!(
			point.scalar_product(), 
			Some(4.50)
		);
	}

	#[test]
	fn three_scalar_product() {
		let vector1 = PositionVector {
			magnitude: 5.0,
			angle: 53.0, 
			unit_vector: UnitVector{i: 2.41, j: 3.19}
		};

		let vector2 = PositionVector {
			magnitude: 4.0,
			angle: 130.0, 
			unit_vector: UnitVector{i: -3.21, j: 3.83}
		};

		let vector3 = PositionVector {
			magnitude: 4.0,
			angle: 90.0, 
			unit_vector: UnitVector{i: 0.0, j: 4.0}
		};


		let mut point = PointOfApplication::new();

		point.append_vector(vector1);
		point.append_vector(vector2);
		point.append_vector(vector3);

		assert_eq!(
			point.scalar_product(), 
			None
		);
	}
}