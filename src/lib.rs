/// SigFigs takes a value and returns the number of significant figures that number contains
///
/// Currently SigFig only accepts floats and will only consider non-zero values after the decimal point significant
/// 
///
pub mod sigfig {	
	pub fn significant_figures(value: f64) -> u32 {
		// Remove the negative sign with abs() and convert to a string
		let value_string = value.abs().to_string();

		// Find the decimal. If the decimal is the last char then return the string length - 1
		let offset = value_string.find(".").unwrap_or(value_string.len());

		let mut before_decimal = &value_string[..offset];
		let mut after_decimal = "";
		let mut sigfigs_before: usize;
		let mut sigfigs_after: usize;

		
		// If the offset is 1, determine if the value before the decimal is nonzero
		// If sigfigs_before is zero then we have no sigfigs before decimal
		if offset <= 1  {
  			sigfigs_before = before_decimal.find("0").unwrap_or(offset);
		} else {
			sigfigs_before = before_decimal.len();
		}

		// Check if there is a value after the decimal, we will first assume all 
		// nonzero values after the decimal is significant until checked further
		if offset < value_string.len(){
			after_decimal = &value_string[offset+1..];
			sigfigs_after = after_decimal.len();					
		} else {
			sigfigs_after = 0;
		}

		// Determine the exact number of sigfigs and return the value
		if sigfigs_before > 0 && sigfigs_after > 0 {
			return (sigfigs_before + sigfigs_after) as u32;

		} else if sigfigs_before > 0 && sigfigs_after == 0 {
			loop {
				if before_decimal.ends_with("0") {
					sigfigs_before = sigfigs_before - 1;
					before_decimal = &before_decimal[..sigfigs_before];
				} else {
					break;
				}
			}
			return sigfigs_before as u32;

		} else if sigfigs_before == 0 && sigfigs_after > 0 {
			loop {
				if after_decimal.starts_with("0") {
					sigfigs_after = sigfigs_after - 1;
					after_decimal = &after_decimal[1..];
				} else {
					break;
				}
			}
			return sigfigs_after as u32;

		} else {
			return 0;
		}
	}

	pub fn reduce_to_least_sigfigs(value: &f64, sigfigs: &u32) -> f64 {
		let is_neg = value.is_sign_negative();
	
		// Remove the negative sign with abs() and convert to a string
		let value_string = value.abs().to_string();

		// Find the decimal. If the decimal is the last char then return the string length - 1
		let offset = value_string.find(".").unwrap_or(value_string.len()) as u32;

		let reduced_value: f64;

		if offset == *sigfigs {
			reduced_value = value.round();
		} else if offset > *sigfigs {
			let pow = (offset-*sigfigs) as i32;
			reduced_value = (value / (10.0_f64).powi(pow)).round() * (10.0_f64).powi(pow);
		} else {
			reduced_value = 9999999.0;
		}

		return reduced_value;
	}

	#[cfg(test)]
	mod tests {
		use super::*;

		#[test]
		fn sigfig_0_0() {
			assert_eq!(significant_figures(0.0), 0);
		}

		#[test]
		fn sigfig_1() {
			assert_eq!(significant_figures(1.), 1);
		}

		#[test]
		fn sigfig_1000_00() {
			assert_eq!(significant_figures(1000.00), 1);
		}

		#[test]
		fn sigfig_1001() {
			assert_eq!(significant_figures(1001.), 4);
		}

		#[test]
		fn sigfig_100100() {
			assert_eq!(significant_figures(100100.), 4);
		}

		#[test]
		fn sigfig_100100_1() {
			assert_eq!(significant_figures(100100.1), 7);
		}

		#[test]
		fn sigfig_neg_666() {
			assert_eq!(significant_figures(-666.), 3);
		}

		#[test]
		fn sigfig_dec_899() {
			assert_eq!(significant_figures(0.899), 3);
		}

		#[test]
		fn sigfig_dec_000899() {
			assert_eq!(significant_figures(0.000899), 3);
		}

		#[test]
		fn sigfig_neg_dec_000899() {
			assert_eq!(significant_figures(-0.000899), 3);
		}

		#[test]
		fn reduce_sigfig_0_0() {
			assert_eq!(reduce_to_least_sigfigs(&0.0, &3), 3.0);
		}		

		#[test]
		fn reduce_sigfig_1() {
			assert_eq!(reduce_to_least_sigfigs(&1., &1), 1.0);
		}

		#[test]
		fn reduce_sigfig_8010_00() {
			assert_eq!(reduce_to_least_sigfigs(&8010.00, &2), 8000.0);
		}

		#[test]
		fn reduce_sigfig_7031() {
			assert_eq!(reduce_to_least_sigfigs(&7031., &4), 7031.);
		}

		#[test]
		fn reduce_sigfig_180100() {
			assert_eq!(reduce_to_least_sigfigs(&180100., &1), 200000.0);
		}

		#[test]
		fn reduce_sigfig_123600_1() {
			assert_eq!(reduce_to_least_sigfigs(&123600.1, &3), 124000.0);
		}

		#[test]
		fn reduce_sigfig_neg_666() {
			assert_eq!(reduce_to_least_sigfigs(&-666., &2), -670.0);
		}
		
		#[test]
		fn reduce_sigfig_dec_000899() {
			assert_eq!(reduce_to_least_sigfigs(&0.000899, &3), 0.000899);
		}

		#[test]
		fn reduce_sigfig_neg_dec_000899() {
			assert_eq!(reduce_to_least_sigfigs(&-0.899, &3), -0.899);
		}

		#[test]
		fn reduce_sigfig_neg_36_000899() {
			assert_eq!(reduce_to_least_sigfigs(&-36.0899, &4), -36.09);
		}

		#[test]
		fn reduce_sigfig_neg_500_009() {
			assert_eq!(reduce_to_least_sigfigs(&-500.009, &1), -500.0);
		}
	}
}

/// The Physical Vectors Module deals with Position Vectors and the Arithmetic that goes with them
pub mod vector {
	use super::sigfig;
	use std::ops::Add;

	const NUM_DECIMALS: i32 = 2;

	fn round_n_decimal_places(a: f64, decimal_places: i32) -> f64 {
		let precision = 10.0_f64.powi(decimal_places);

		f64::trunc((a * precision).round()) / precision
	}

	#[derive(PartialEq, Debug)]
	struct UnitVector {
		i: f64,
		j: f64,
		// k: f64,
	}

	/// A Vector with Magnitude, Angle, and a Unit Vector (i, j, k) components
	#[derive(PartialEq, Debug)]
	pub struct PositionVector {
		magnitude: f64,
		angle: f64,
		unit_vector: UnitVector,
		sig_figs: u32,
	}

	impl Add for PositionVector {
		type Output = PositionVector;

		fn add (self, other: PositionVector) -> PositionVector {
			let i = self.unit_vector.i + other.unit_vector.i;
			let j = self.unit_vector.j + other.unit_vector.j;

			let mut vector = PositionVector::new();

			// This will set the unit vector and calculate the magnitude and angle
			vector.set_unit_vector(i, j);

			vector
		}
	}

	impl PositionVector {
		pub fn new() -> PositionVector {
			PositionVector {
				magnitude: 0.0,
				angle: 0.0,
				unit_vector: UnitVector {i: 0.0, j: 0.0},
				sig_figs: 0,
			}
		}

		fn update_sig_figs(&mut self, value: f64) {
			let num_of_sigfigs = sigfig::significant_figures(value);
			if self.sig_figs == 0 || self.sig_figs > num_of_sigfigs {
				self.sig_figs = num_of_sigfigs;
			}
		}

		pub fn get_magnitude(self) -> f64 {
			sigfig::reduce_to_least_sigfigs(&self.magnitude, &self.sig_figs)
		}

		/// Set the magnitude of the Position Vector and recalculates the Unit Vector
		pub fn set_magnitude(&mut self, magnitude: f64) {
			self.magnitude = magnitude.abs();
			self.update_sig_figs(magnitude);
			self.calc_unit_vector();
		}
	
		/// Set the angle of the Position Vector and recalculates the Unit Vector
		pub fn set_angle(&mut self, angle: f64) {
			self.angle = angle;
			self.update_sig_figs(angle);
			self.calc_unit_vector();
		}
	
		/// Set thes unit vector of the Position Vector and recalculates the magnitude and angle
		pub fn set_unit_vector(&mut self, i: f64, j: f64) {
			self.unit_vector.i = round_n_decimal_places(i, NUM_DECIMALS);
			self.unit_vector.j = round_n_decimal_places(j, NUM_DECIMALS);
			self.update_sig_figs(i);
			self.update_sig_figs(j);
			self.calc_magnitude_and_angle();
		}

		/// Calculates the unit vector based on the magnitude and angle
		fn calc_unit_vector(&mut self) {
			let radians = self.angle.to_radians();

			// truncate to 2 decimal places (eventually implement sig-digs)
			let i_trunc = round_n_decimal_places(self.magnitude * radians.cos(), NUM_DECIMALS);
			let j_trunc = round_n_decimal_places(self.magnitude * radians.sin(), NUM_DECIMALS);

			self.unit_vector.i = i_trunc;
			self.unit_vector.j = j_trunc;
		}
	
		/// Calculates the magnitude and angle based on the unit vector
		fn calc_magnitude_and_angle(&mut self) {

			// The magnitude is the hypotenuse of the i and j vectors
			let magnitude = self.unit_vector.i.hypot(self.unit_vector.j);
			let mag_trunc = round_n_decimal_places(magnitude, NUM_DECIMALS);

			self.magnitude = mag_trunc;

			let radians = (self.unit_vector.j / self.unit_vector.i).atan();
			let mut angle = radians.to_degrees();

			if self.unit_vector.i < 0.0 {
				angle += 180.0;
			}

			self.angle = round_n_decimal_places(angle, NUM_DECIMALS);
		}
	}

	/// A point on which many vectors can be applied to.
	///
	/// Many vectors can be applied to a single point and arithmetic can be used on the applied vectors.0
	#[derive(Debug)]
	pub struct PointOfApplication {
		applied_vector: Vec<PositionVector>,
		resultant_vector: PositionVector,
		scalar_value: f64,
	}

	impl PointOfApplication {
		pub fn new() -> PointOfApplication{
			PointOfApplication {
				applied_vector: vec!(),
				resultant_vector: PositionVector::new(),
				scalar_value: 0.0,
			}
		}

		/// Append a vector to the PositionVector array
		pub fn append_vector(&mut self, v: PositionVector) {
			self.applied_vector.push(v);
		}
	
		/// Simple vector addition of all the vectors applied on the Point
		///
		/// # Example
		///	
		/// ```
		/// use principia::vector::*;
		///
		/// let mut vector1 = PositionVector::new();
		///	let mut vector2 = PositionVector::new();
		/// 
		/// vector1.set_magnitude(10.0);
		/// vector1.set_angle(90.0);
		/// 
		/// // Setting the angle to 0.0 in unnecessary since that is the default angle
		/// vector2.set_magnitude(10.0);
		/// vector2.set_angle(0.0);
		///
		/// let mut point = PointOfApplication::new();
		///
		/// point.append_vector(vector1);
		/// point.append_vector(vector2);
		///
		///	let mut resultant_vector = PositionVector::new();
		///
		/// resultant_vector.set_magnitude(14.14);
		/// resultant_vector.set_angle(45.0);
		///
		/// assert_eq!(
		///		*point.vector_addition().unwrap(), 
		///		resultant_vector);
		/// ```
		pub fn vector_addition<'a>(&'a mut self) -> Option<&'a PositionVector> {
			if self.applied_vector.len() == 0 {
				return None;
			}

			let mut i = 0.0;
			let mut j = 0.0;

			// Communicative, order does not matter. Add the i and j components
			self.applied_vector.iter().for_each(|u_v| {
				i = i + u_v.unit_vector.i;
				j = j + u_v.unit_vector.j;
			});

			self.resultant_vector = PositionVector::new();

			// This will set the unit vector and calculate the magnitude and angle
			self.resultant_vector.set_unit_vector(i, j);
		
			Some(&self.resultant_vector)
		}
	
		/// Simple vector subtraction of all the vectors applied on the Point
		///
		/// # Example
		///	
		/// ```
		/// use principia::vector::*;
		///
		/// let mut vector1 = PositionVector::new();
		///	let mut vector2 = PositionVector::new();
		/// 
		/// vector1.set_magnitude(10.0);
		/// vector1.set_angle(90.0);
		/// 
		/// // Setting the angle to 0.0 in unnecessary since that is the default angle
		/// vector2.set_magnitude(10.0);
		/// vector2.set_angle(0.0);
		///
		/// let mut point = PointOfApplication::new();
		///
		/// point.append_vector(vector1);
		/// point.append_vector(vector2);
		///
		///	let mut resultant_vector = PositionVector::new();
		///
		/// resultant_vector.set_magnitude(14.14);
		/// resultant_vector.set_angle(135.0);
		///
		/// assert_eq!(
		///		*point.vector_subtraction().unwrap(), 
		///		resultant_vector);
		/// ```
		pub fn vector_subtraction<'a>(&'a mut self) -> Option<&'a PositionVector> {
				if self.applied_vector.len() == 0 {
				return None;
			}	

			let mut iter = self.applied_vector.iter();

			let vec_a = iter.next().unwrap();
	
			let mut i = 0.0;
			let mut j = 0.0;

			// Not Communicative, order does not matter. Add the i and j components
			iter.for_each(|u_v| {
				i = i + u_v.unit_vector.i;
				j = j + u_v.unit_vector.j;
			});

			// Subtract the sum of the remaining vectors from the first
			let i = vec_a.unit_vector.i - i;
			let j = vec_a.unit_vector.j - j;

		
			// This will set the unit vector and calculate the magnitude and angle
			self.resultant_vector.set_unit_vector(i, j);

			Some(&self.resultant_vector)
		}
		
		/// Scalar (Dot) Product of two vectors applied on the Point
		///
		/// # Example
		///	
		/// ```
		/// use principia::vector::*;
		///
		/// let mut vector1 = PositionVector::new();
		///	let mut vector2 = PositionVector::new();
		/// 
		/// vector1.set_magnitude(10.0);
		/// vector1.set_angle(90.0);
		/// 
		/// vector2.set_magnitude(10.0);
		/// vector2.set_angle(45.0);
		///
		/// let mut point = PointOfApplication::new();
		///
		/// point.append_vector(vector1);
		/// point.append_vector(vector2);
		///
		///	let scalar_value = 70.71;
		///
		/// assert_eq!(
		///		*point.scalar_product().unwrap(), 
		///		scalar_value);
		/// ```
		pub fn scalar_product<'a>(&'a mut self) -> Option<&'a f64> {
			// Only applied to two vectors
			if self.applied_vector.len() != 2 {
				return None;
			}

			let mag_ab: f64 = self.applied_vector.iter().map(|u_v| u_v.magnitude).product();
			let mut iter = self.applied_vector.iter();

			let angle_a = iter.next()
								.unwrap()
								.angle;

			let angle_b = iter.next()
								.unwrap()
								.angle;

			let radians_diff = (angle_b - angle_a).to_radians();

			// MagnitudeA * MagnitudeB * cos(angle_betweenAB)
			// Alternatively, A (dot) B = AxBx + AyBy + AzBz
			self.scalar_value = round_n_decimal_places(mag_ab * radians_diff.cos(), NUM_DECIMALS);

			return Some(&self.scalar_value);
		
		}

		/// Unimplemented
		pub fn vector_product<'a>(&'a self) -> &'a PositionVector {
			// Not communicative, would need to select an order for Vectors
			// Cx = AyBz - AzBy, Cy = AzBx - AxBz, Cz = AxBy - AyBx
			unimplemented!();
		}
	}


	// Tests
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
					unit_vector: UnitVector{i: 0.0, j: 0.0},
					sig_figs: 0,
				});
		}
		
		#[test]
		fn set_vector_point_magnitude() {
			let mut vector_point = PositionVector::new();

			vector_point.set_magnitude(20.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.0,
					angle: 0.0, 
					unit_vector: UnitVector{i: 20.0, j: 0.0},
					sig_figs: 1,
				});
		}

		#[test]
		fn set_vector_point_negative_magnitude_with_angle_neg_90() {
			let mut vector_point = PositionVector::new();

			vector_point.set_magnitude(-100.0);
			vector_point.set_angle(-90.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 100.0,
					angle: -90.0, 
					unit_vector: UnitVector{i: 0.0, j: -100.0},
					sig_figs: 1,
				});
		}

		#[test]
		fn set_vector_point_angle() {
			let mut vector_point = PositionVector::new();

			vector_point.set_angle(15.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 0.0,
					angle: 15.0, 
					unit_vector: UnitVector{i: 0.0, j: 0.0},
					sig_figs: 2,
				});
		}

		#[test]
		fn set_vector_point_magnitude_and_angle() {
			let mut vector_point = PositionVector::new();

			vector_point.set_magnitude(30.0);
			vector_point.set_angle(-15.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 30.0,
					angle: -15.0, 
					unit_vector: UnitVector{i: 28.98, j: -7.76},
					sig_figs: 1,
				});
		}

		#[test]
		fn set_vector_point_unit_vector() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(-18.0, 24.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 30.0,
					angle: 126.87, 
					unit_vector: UnitVector{i: -18.0, j: 24.0},
					sig_figs: 2,
				});
		}

		#[test]
		fn adding_3_vectors() {
			let vector1 = PositionVector {
				magnitude: 10.5,
				angle: 53.01, 
				unit_vector: UnitVector{i: 6.32, j: 8.39},
				sig_figs: 3,
			};

			let vector2 = PositionVector {
				magnitude: 16.1,
				angle: -33.0, 
				unit_vector: UnitVector{i: 13.5, j: -8.77},
				sig_figs: 2,
			};

			let vector3 = PositionVector {
				magnitude: 4.0,
				angle: 90.0, 
				unit_vector: UnitVector{i: 0.0, j: 4.0},
				sig_figs: 1,
			};

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);
			point.append_vector(vector3);


			assert_eq!(
				*point.vector_addition().unwrap(), 
				PositionVector{
					magnitude: 20.15,
					angle: 10.35, 
					unit_vector: UnitVector{i: 19.82, j: 3.62},
					sig_figs: 4,
				});
		}

		#[test]
		fn add_2_vectors() {
			let vector1 = PositionVector {
				magnitude: 10.5,
				angle: 53.01, 
				unit_vector: UnitVector{i: 6.32, j: 8.39},
				sig_figs: 3,
			};

			let vector2 = PositionVector {
				magnitude: 16.1,
				angle: -33.0, 
				unit_vector: UnitVector{i: 13.5, j: -8.77},
				sig_figs: 2,
			};

			let resulant = vector1 + vector2;

			assert_eq!(
				resulant, 
				PositionVector{
					magnitude: 19.82,
					angle: -1.1, 
					unit_vector: UnitVector{i: 19.82, j: -0.38},
					sig_figs: 4,
				});
		}

		#[test]
		fn subtracting_0_vectors() {
			let mut point = PointOfApplication::new();

			assert_eq!(
				point.vector_subtraction(), 
				None);
		}

		#[test]
		fn subtracting_1_vectors() {
			let vector1 = PositionVector {
				magnitude: 10.5,
				angle: 53.01, 
				unit_vector: UnitVector{i: 6.32, j: 8.39},
				sig_figs: 3,
			};

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);

			assert_eq!(
				*point.vector_subtraction().unwrap(), 
				PositionVector{
					magnitude: 10.5,
					angle: 53.01, 
					unit_vector: UnitVector{i: 6.32, j: 8.39},
					sig_figs: 3,
				});
		}

		#[test]
		fn subtracting_3_vectors() {
			let vector1 = PositionVector {
				magnitude: 10.5,
				angle: 53.01, 
				unit_vector: UnitVector{i: 6.32, j: 8.39},
				sig_figs: 3,
			};

			let vector2 = PositionVector {
				magnitude: 16.1,
				angle: -33.0, 
				unit_vector: UnitVector{i: 13.5, j: -8.77},
				sig_figs: 2,
			};

			let vector3 = PositionVector {
				magnitude: 4.0,
				angle: 90.0, 
				unit_vector: UnitVector{i: 0.0, j: 4.0},
				sig_figs: 1,
			};

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);
			point.append_vector(vector3);

			assert_eq!(
				*point.vector_subtraction().unwrap(), 
				PositionVector{
					magnitude: 14.99,
					angle: 118.62, 
					unit_vector: UnitVector{i: -7.18, j: 13.16},
					sig_figs: 3,
				});
		}

		#[test]
		fn one_scalar_product_returns_none() {
			let vector1 = PositionVector {
				magnitude: 5.0,
				angle: 53.0, 
				unit_vector: UnitVector{i: 2.41, j: 3.19},
				sig_figs: 1,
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
				unit_vector: UnitVector{i: 2.41, j: 3.19},
				sig_figs: 1,
			};

			let vector2 = PositionVector {
				magnitude: 4.0,
				angle: 130.0, 
				unit_vector: UnitVector{i: -3.21, j: 3.83},
				sig_figs: 1,
			};


			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);

			assert_eq!(
				*point.scalar_product().unwrap(), 
				4.50
			);
		}

		#[test]
		fn three_scalar_product_returns_none() {
			let vector1 = PositionVector {
				magnitude: 5.0,
				angle: 53.0, 
				unit_vector: UnitVector{i: 2.41, j: 3.19},
				sig_figs: 1,
			};

			let vector2 = PositionVector {
				magnitude: 4.0,
				angle: 130.0, 
				unit_vector: UnitVector{i: -3.21, j: 3.83},
				sig_figs: 1,
			};

			let vector3 = PositionVector {
				magnitude: 4.0,
				angle: 90.0, 
				unit_vector: UnitVector{i: 0.0, j: 4.0},
				sig_figs: 1,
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
}