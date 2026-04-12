use sigfigs;

/// The Physical Vectors Module deals with Position Vectors and the Arithmetic that goes with them
pub mod vector {
	use crate::sigfigs;
	use std::fmt;
	use std::ops::Add;
	use std::ops::Sub;

	const NUM_DECIMALS: i32 = 2;
	
	#[derive(PartialEq, Debug, Clone, Copy)]
	enum ValueCalculated {
		NoCalc,
		MagAngle,
		UnitVec,
	}

	fn round_n_decimal_places(a: f64, decimal_places: i32) -> f64 {
		let precision = 10.0_f64.powi(decimal_places);

		f64::trunc((a * precision).round()) / precision
	}

	#[derive(PartialEq, Debug, Clone, Copy)]
	struct UnitVector {
		i: f64,
		j: f64,
		k: f64,
	}
		
	impl fmt::Display for UnitVector {
		fn fmt (&self, f: &mut fmt::Formatter) -> fmt::Result {
			write!(f, "({}i, {}j, {}k)", self.i, self.j, self.k)
		}
	}

	/// A Vector with Magnitude, Angle, and a Unit Vector (i, j, k) components
	#[derive(PartialEq, Debug, Clone, Copy)]
	pub struct PositionVector {
		magnitude: f64,
		theta: f64, // Angle from (x)i to (y)j to the Vector
		phi: f64,	// Angle from (z)k to the Vector projected on the (x, y) plane
		unit_vector: UnitVector,
		sigfigs: u32,
		val_calc: ValueCalculated,
	}

	impl Add for PositionVector {
		type Output = PositionVector;

		fn add (self, other: PositionVector) -> PositionVector {
			let i = self.unit_vector.i + other.unit_vector.i;
			let j = self.unit_vector.j + other.unit_vector.j;
			let k = self.unit_vector.k + other.unit_vector.k;

			let mut vector = PositionVector::new();

			// This will set the unit vector and calculate the magnitude and angle
			vector.set_unit_vector(i, j, k);

			vector
		}
	}

	impl Sub for PositionVector {
		type Output = PositionVector;

		fn sub (self, other: PositionVector) -> PositionVector {
			let i = self.unit_vector.i - other.unit_vector.i;
			let j = self.unit_vector.j - other.unit_vector.j;
			let k = self.unit_vector.k - other.unit_vector.k;

			let mut vector = PositionVector::new();

			// This will set the unit vector and calculate the magnitude and angle
			vector.set_unit_vector(i, j, k);

			vector
		}
	}

	impl fmt::Display for PositionVector {
		fn fmt (&self, f: &mut fmt::Formatter) -> fmt::Result {

			let mag: f64;
			let theta: f64;
			let phi: f64;
			let unit_vector: UnitVector;

			match self.val_calc {
				ValueCalculated::MagAngle => { mag = sigfigs::reduce(self.magnitude, self.sigfigs);
											   theta = sigfigs::reduce(self.theta, self.sigfigs); 
											   phi = sigfigs::reduce(self.phi, self.sigfigs); 
											   unit_vector = self.unit_vector;
											 },
				ValueCalculated::UnitVec =>  { mag = self.magnitude;
											   theta = self.theta; 
											   phi = self.phi; 
											   unit_vector = UnitVector {
																i: sigfigs::reduce(self.unit_vector.i, self.sigfigs),
																j: sigfigs::reduce(self.unit_vector.j, self.sigfigs),
																k: sigfigs::reduce(self.unit_vector.k, self.sigfigs),
															 };
											 },
				ValueCalculated::NoCalc => {mag = self.magnitude;
											theta = self.theta; 
											phi = self.phi; 
											unit_vector = self.unit_vector;

				}
			}

			write!(f, "Magnitude: {}\nTheta: {}\nPhi: {}\nUnit Vector {}", mag, theta, phi, unit_vector)
		}
	}
	
	impl PositionVector {
		pub fn new() -> PositionVector {
			PositionVector {
				magnitude: 0.0,
				theta: 0.0,
				phi: 0.0,
				unit_vector: UnitVector {i: 0.0, j: 0.0, k: 0.0},
				sigfigs: 0,
				val_calc: ValueCalculated::NoCalc,
			}
		}

		pub fn dot(&self, other: &PositionVector) -> f64 {
			let scalar = self.unit_vector.i * other.unit_vector.i + 
						 self.unit_vector.j * other.unit_vector.j + 
						 self.unit_vector.k * other.unit_vector.k;
						 
			let sigfigs = if self.sigfigs < other.sigfigs {
				self.sigfigs
			} else {
				other.sigfigs
			};

			sigfigs::reduce(scalar, sigfigs)
		}

		pub fn cross(&self, other: &PositionVector) -> PositionVector {
			let sigfigs = if self.sigfigs < other.sigfigs {
				self.sigfigs
			} else {
				other.sigfigs
			};

			// Not communicative, would need to select an order for Vectors
			// Cx = AyBz - AzBy, Cy = AzBx - AxBz, Cz = AxBy - AyBx
			let i = (self.unit_vector.j * other.unit_vector.k) - (self.unit_vector.k * other.unit_vector.j);
			let j = (self.unit_vector.k * other.unit_vector.i) - (self.unit_vector.i * other.unit_vector.k);
			let k = (self.unit_vector.i * other.unit_vector.j) - (self.unit_vector.j * other.unit_vector.i);

			let i = sigfigs::reduce(i, sigfigs);
			let j = sigfigs::reduce(j, sigfigs);
			let k = sigfigs::reduce(k, sigfigs);
			
			let mut v = PositionVector::new();
			v.set_unit_vector(i, j, k);

			// Make sure the vectors sigfigs remain the same as least sigfigs in the vector used to calculate it
			// set_unit_vector will set it based on the values in the parameters, but '10.0' for example will have
			// 1 sigfig when it's possible that the vector should be considered to have 2 sigfigs.
			v.sigfigs = sigfigs;
			v
		}

		// Reset sigfigs, this is necessary for instance where the vector is updated with values of higher sigfigs
		// but the lesser sigfig value is not updated
		fn reset_sigfigs(&mut self) {
			self.sigfigs = 0;
		}

		fn update_sigfigs(&mut self, value: f64) {
			let num_of_sigfigs = sigfigs::get_sigfigs(value);

			if num_of_sigfigs == 0 {
				return;
			}

			if self.sigfigs == 0 ||  self.sigfigs > num_of_sigfigs {
				self.sigfigs = num_of_sigfigs;
			}
		}

		pub fn get_magnitude(self) -> f64 {
			sigfigs::reduce(self.magnitude, self.sigfigs)
		}

		pub fn get_unit_vector(self) -> (f64, f64, f64) {
			let x = sigfigs::reduce(self.unit_vector.i, self.sigfigs);
			let y = sigfigs::reduce(self.unit_vector.j, self.sigfigs);
			let z = sigfigs::reduce(self.unit_vector.k, self.sigfigs);

			(x, y, z)
		}

		/// Set the magnitude of the Position Vector and recalculates the Unit Vector
		pub fn set_magnitude(&mut self, magnitude: f64) {
			self.magnitude = magnitude.abs();
			self.update_sigfigs(magnitude);
			self.calc_unit_vector();
		}
	
		/// Set the angle of the Position Vector and recalculates the Unit Vector
		pub fn set_angles(&mut self, theta: f64, phi: f64) {
			self.theta = theta;
			self.phi = phi;
			self.reset_sigfigs();
			self.update_sigfigs(theta);
			self.update_sigfigs(phi);
			self.calc_unit_vector();
		}

		/// Set the magnitude and angel of the Position Vector and recalculates the Unit Vector
		pub fn set_magnitude_and_angles(&mut self, magnitude: f64, theta: f64, phi: f64) {
			self.magnitude = magnitude.abs();
			self.theta = theta;
			self.phi = phi;
			self.reset_sigfigs();
			self.update_sigfigs(magnitude);
			self.update_sigfigs(theta);
			self.update_sigfigs(phi);
			self.calc_unit_vector();
		}
	
		/// Set thes unit vector of the Position Vector and recalculates the magnitude and angle
		pub fn set_unit_vector(&mut self, i: f64, j: f64, k: f64) {
			self.unit_vector.i = round_n_decimal_places(i, NUM_DECIMALS);
			self.unit_vector.j = round_n_decimal_places(j, NUM_DECIMALS);
			self.unit_vector.k = round_n_decimal_places(k, NUM_DECIMALS);
			self.reset_sigfigs();
			self.update_sigfigs(i);
			self.update_sigfigs(j);
			self.update_sigfigs(k);
			self.calc_magnitude_and_angles();
		}

		/// Calculates the unit vector based on the magnitude and angle
		fn calc_unit_vector(&mut self) {
			let theta_radians = self.theta.to_radians();
			let phi_radians = self.phi.to_radians();

			let h = self.magnitude * phi_radians.cos(); // The vector projected on the (x, y) plane

			// truncate to 2 decimal places (eventually implement sig-digs)
			let i_trunc = round_n_decimal_places(h * theta_radians.cos(), NUM_DECIMALS);
			let j_trunc = round_n_decimal_places(h * theta_radians.sin(), NUM_DECIMALS);
			let k_trunc = round_n_decimal_places(self.magnitude * phi_radians.sin(), NUM_DECIMALS);

			self.unit_vector.i = i_trunc;
			self.unit_vector.j = j_trunc;
			self.unit_vector.k = k_trunc;
			self.val_calc = ValueCalculated::UnitVec;
		}
	
		/// Calculates the magnitude and angle based on the unit vector
		fn calc_magnitude_and_angles(&mut self) {
			// The magnitude is the hypotenuse of the i and j vectors
			let h = self.unit_vector.i.hypot(self.unit_vector.j); // The vector projected on the (x, z) plane

			let magnitude = h.hypot(self.unit_vector.k);

			let mut theta;
			 
			theta = (self.unit_vector.j / self.unit_vector.i).atan()
															 .to_degrees();

			let mut phi = (self.unit_vector.k / magnitude).asin()
														  .to_degrees();

			// In the scenario where the vector components have values of 0 the trig functions may return a NaN result
			if theta.is_nan() {
				theta = 0.0;
			}

			if phi.is_nan() {
				phi = 0.0;
			}

			if self.unit_vector.i < 0.0 {
				theta += 180.0;
			}
			
			self.magnitude = round_n_decimal_places(magnitude, NUM_DECIMALS);
			self.theta = round_n_decimal_places(theta, NUM_DECIMALS);
			self.phi = round_n_decimal_places(phi, NUM_DECIMALS);
			self.val_calc = ValueCalculated::MagAngle;
		}
	}

	/// A point on which many vectors can be applied to.
	///
	/// Many vectors can be applied to a single point and arithmetic can be used on the applied vectors.
	#[derive(Debug)]
	pub struct PointOfApplication {
		applied_vector: Vec<PositionVector>,
		resultant_vector: PositionVector,
		scalar_value: f64,
		product_vector: PositionVector,
	}

	impl PointOfApplication {
		pub fn new() -> PointOfApplication{
			PointOfApplication {
				applied_vector: vec!(),
				resultant_vector: PositionVector::new(),
				scalar_value: 0.0,
				product_vector: PositionVector::new(),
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
		/// vector1.set_angles(90.0, 0.0);
		/// 
		/// // Setting the angle to 0.0 in unnecessary since that is the default angle
		/// vector2.set_magnitude(10.0);
		/// vector2.set_angles(0.0, 0.0);
		///
		/// let mut point = PointOfApplication::new();
		///
		/// point.append_vector(vector1);
		/// point.append_vector(vector2);
		///
		///	let mut resultant_vector = PositionVector::new();
		///
		/// resultant_vector.set_unit_vector(10.0, 10.0, 0.0);
		///
		/// assert_eq!(
		///		*point.vector_addition().unwrap(), 
		///		resultant_vector);
		/// ```
		pub fn vector_addition<'a>(&'a mut self) -> Option<&'a PositionVector> {

			let iter = self.applied_vector.iter();

			// Communicative, order does not matter. Add the i and j components
			self.resultant_vector = iter.fold(PositionVector::new(), |acc, v| acc + *v);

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
		/// vector1.set_angles(90.0, 0.0);
		/// 
		/// // Setting the angle to 0.0 in unnecessary since that is the default angle
		/// vector2.set_magnitude(10.0);
		/// vector2.set_angles(0.0, 0.0);
		///
		/// let mut point = PointOfApplication::new();
		///
		/// point.append_vector(vector1);
		/// point.append_vector(vector2);
		///
		///	let mut resultant_vector = PositionVector::new();
		///
		/// resultant_vector.set_unit_vector(-10.0, 10.0, 0.0);
		///
		/// assert_eq!(
		///		*point.vector_subtraction().unwrap(), 
		///		resultant_vector);
		/// ```
		pub fn vector_subtraction<'a>(&'a mut self) -> Option<&'a PositionVector> {
			
			let mut iter = self.applied_vector.iter();

			let vec_a = match iter.next() {
				Some(vec) => *vec,
				None => return None,
			};

			// Not Communicative, order does not matter. 
			// The first element is going to be subtracted from
			self.resultant_vector = iter.fold(vec_a, |acc, v| acc - *v);
		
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
		/// vector1.set_angles(90.0, 0.0);
		/// 
		/// vector2.set_magnitude(10.0);
		/// vector2.set_angles(45.0, 0.0);
		///
		/// let mut point = PointOfApplication::new();
		///
		/// point.append_vector(vector1);
		/// point.append_vector(vector2);
		///
		/// assert_eq!(
		///		*point.dot_product().unwrap(), 
		///		70.0);
		/// ```
		pub fn dot_product<'a>(&'a mut self) -> Option<&'a f64> {
			// Only applied to two vectors
			if self.applied_vector.len() != 2 {
				return None;
			}

			self.scalar_value = self.applied_vector[0].dot(&self.applied_vector[1]);

			Some(&self.scalar_value)
		}

		/// Vector (Cross) Product of two vectors applied on the Point
		///
		/// # Example
		///	
		/// ```
		/// use principia::vector::*;
		///
		/// let mut vector1 = PositionVector::new();
		///	let mut vector2 = PositionVector::new();
		/// 
		/// vector1.set_magnitude(15.0);
		/// vector1.set_angles(-45.0, 0.0);
		/// 
		/// vector2.set_magnitude(8.51);
		/// vector2.set_angles(45.0, 0.0);
		///
		/// let mut point = PointOfApplication::new();
		///
		/// point.append_vector(vector1);
		/// point.append_vector(vector2);
		///
		/// let mut resultant_vector = PositionVector::new();
		///	resultant_vector.set_unit_vector(0.0, 0.0, 130.0);

		/// assert_eq!(
		///		*point.vector_product().unwrap(), 
		///		resultant_vector);
		/// ```
		pub fn vector_product<'a>(&'a mut self) -> Option<&'a PositionVector> {
			// Only applied to two vectors
			if self.applied_vector.len() != 2 {
				return None;
			}

			self.product_vector = self.applied_vector[0].cross(&self.applied_vector[1]);

			Some(&self.product_vector)
		}
	}

	// Tests
	#[cfg(test)]
	mod tests {
		use super::*;

		#[test]
		fn format_test() {
			let mut vector_point = PositionVector::new();

			vector_point.set_magnitude_and_angles(30.0, -15.0, 0.0);

			assert_eq!(
				format!("{vector_point}"), 
				"Magnitude: 30\nTheta: -15\nPhi: 0\nUnit Vector (30i, -8j, 0k)");
		}

		#[test]
		fn new_vector_point() {
			let vector_point = PositionVector::new();

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 0.0,
					theta: 0.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 0.0, j: 0.0, k: 0.0},
					sigfigs: 0,
					val_calc: ValueCalculated::NoCalc,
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
					theta: 0.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 20.0, j: 0.0, k: 0.0},
					sigfigs: 1,
					val_calc: ValueCalculated::UnitVec,
				});
		}

		#[test]
		fn set_vector_point_negative_magnitude_with_angle_neg_90() {
			let mut vector_point = PositionVector::new();

			vector_point.set_magnitude(-100.0);
			vector_point.set_angles(-90.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 100.0,
					theta: -90.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 0.0, j: -100.0, k: 0.0},
					sigfigs: 1,
					val_calc: ValueCalculated::UnitVec,
				});
		}

		#[test]
		fn set_vector_point_angle() {
			let mut vector_point = PositionVector::new();

			vector_point.set_angles(15.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 0.0,
					theta: 15.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 0.0, j: 0.0, k: 0.0},
					sigfigs: 2,
					val_calc: ValueCalculated::UnitVec,
				});
		}

		#[test]
		fn vector_in_quadrant1() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(16.35, 7.65, 9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: 25.07, 
					phi: 28.96, 
					unit_vector: UnitVector{i: 16.35, j: 7.65, k: 9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_quadrant2() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(-16.35, 7.65, 9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: 154.93, 
					phi: 28.96, 
					unit_vector: UnitVector{i: -16.35, j: 7.65, k: 9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_quadrant3() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(16.35, -7.65, 9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: -25.07, 
					phi: 28.96, 
					unit_vector: UnitVector{i: 16.35, j: -7.65, k: 9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_quadrant4() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(-16.35, -7.65, 9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: 205.07, 
					phi: 28.96, 
					unit_vector: UnitVector{i: -16.35, j: -7.65, k: 9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_quadrant5() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(16.35, 7.65, -9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: 25.07, 
					phi: -28.96, 
					unit_vector: UnitVector{i: 16.35, j: 7.65, k: -9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_quadrant6() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(-16.35, 7.65, -9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: 154.93, 
					phi: -28.96, 
					unit_vector: UnitVector{i: -16.35, j: 7.65, k: -9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_quadrant7() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(16.35, -7.65, -9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: -25.07, 
					phi: -28.96, 
					unit_vector: UnitVector{i: 16.35, j: -7.65, k: -9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_quadrant8() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(-16.35, -7.65, -9.99);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 20.63,
					theta: 205.07, 
					phi: -28.96, 
					unit_vector: UnitVector{i: -16.35, j: -7.65, k: -9.99},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_pos_x() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(5.0, 0.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 5.0,
					theta: 0.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 5.0, j: 0.0, k: 0.0},
					sigfigs: 1,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_neg_x() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(-5.0, 0.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 5.0,
					theta: 180.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: -5.0, j: 0.0, k: 0.0},
					sigfigs: 1,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_pos_y() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(0.0, 5.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 5.0,
					theta: 90.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 0.0, j: 5.0, k: 0.0},
					sigfigs: 1,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_neg_y() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(0.0, -5.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 5.0,
					theta: -90.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 0.0, j: -5.0, k: 0.0},
					sigfigs: 1,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_pos_z() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(0.0, 0.0, 5.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 5.0,
					theta: 0.0, 
					phi: 90.0, 
					unit_vector: UnitVector{i: 0.0, j: 0.0, k: 5.0},
					sigfigs: 1,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn vector_in_neg_z() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(0.0, 0.0, -5.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 5.0,
					theta: 0.0, 
					phi: -90.0, 
					unit_vector: UnitVector{i: 0.0, j: 0.0, k: -5.0},
					sigfigs: 1,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn set_vector_point_magnitude_and_angle() {
			let mut vector_point = PositionVector::new();

			vector_point.set_magnitude_and_angles(30.0, -15.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 30.0,
					theta: -15.0, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 28.98, j: -7.76, k: 0.0},
					sigfigs: 1,
					val_calc: ValueCalculated::UnitVec,
				});
		}

		#[test]
		fn set_vector_point_unit_vector() {
			let mut vector_point = PositionVector::new();

			vector_point.set_unit_vector(-18.0, 24.0, 0.0);

			assert_eq!(
				vector_point, 
				PositionVector{
					magnitude: 30.0,
					theta: 126.87,
					phi: 0.0,  
					unit_vector: UnitVector{i: -18.0, j: 24.0, k: 0.0},
					sigfigs: 2,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn add_3_vectors() {
			let mut vector1 = PositionVector::new();
			let mut vector2 = PositionVector::new();
			let mut vector3 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(10.5, 53.01, 0.0);
			vector2.set_magnitude_and_angles(16.1, -33.0, 0.0);
			vector3.set_magnitude_and_angles(4.0, 90.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);
			point.append_vector(vector3);


			assert_eq!(
				*point.vector_addition().unwrap(), 
				PositionVector{
					magnitude: 20.15,
					theta: 10.35, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 19.82, j: 3.62, k: 0.0},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn add_2_vectors() {
			let mut vector1 = PositionVector::new();
			let mut vector2 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(10.5, 53.01, 0.0);
			vector2.set_magnitude_and_angles(16.1, -33.0, 0.0);

			let resulant = vector1 + vector2;

			assert_eq!(
				resulant, 
				PositionVector{
					magnitude: 19.82,
					theta: -1.1, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 19.82, j: -0.38, k: 0.0},
					sigfigs: 4,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn add_1_vectors() {
			let mut vector1 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(10.5, 53.01, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);

			assert_eq!(
				*point.vector_addition().unwrap(), 
				PositionVector{
					magnitude: 10.5,
					theta: 53.01, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 6.32, j: 8.39, k: 0.0},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn add_0_vectors() {
			let mut point = PointOfApplication::new();

			assert_eq!(
				*point.vector_addition().unwrap(), 
				PositionVector::new()
			);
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
			let mut vector1 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(10.5, 53.01, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);

			assert_eq!(
				*point.vector_subtraction().unwrap(), 
				PositionVector{
					magnitude: 10.5,
					theta: 53.01, 
					phi: 0.0, 
					unit_vector: UnitVector{i: 6.32, j: 8.39, k: 0.0},
					sigfigs: 3,
					val_calc: ValueCalculated::UnitVec,
				});
		}

		#[test]
		fn subtracting_3_vectors() {
			let mut vector1 = PositionVector::new();
			let mut vector2 = PositionVector::new();
			let mut vector3 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(10.5, 53.01, 0.0);
			vector2.set_magnitude_and_angles(16.1, -33.0, 0.0);
			vector3.set_magnitude_and_angles(4.0, 90.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);
			point.append_vector(vector3);

			assert_eq!(
				*point.vector_subtraction().unwrap(), 
				PositionVector{
					magnitude: 14.99,
					theta: 118.62, 
					phi: 0.0, 
					unit_vector: UnitVector{i: -7.18, j: 13.16, k: 0.0},
					sigfigs: 3,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn one_dot_product_returns_none() {
			let mut vector1 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(5.0, 53.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);

			assert_eq!(
				point.dot_product(), 
				None
			);
		}

		#[test]
		fn two_dot_product() {
			let mut vector1 = PositionVector::new();
			let mut vector2 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(5.0, 53.0, 0.0);
			vector2.set_magnitude_and_angles(4.0, 130.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);

			assert_eq!(
				*point.dot_product().unwrap(), 
				4.0
			);
		}

		#[test]
		fn three_dot_product_returns_none() {
			let mut vector1 = PositionVector::new();
			let mut vector2 = PositionVector::new();
			let mut vector3 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(5.0, 53.0, 0.0);
			vector2.set_magnitude_and_angles(4.0, 130.0, 0.0);
			vector3.set_magnitude_and_angles(4.0, 9.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);
			point.append_vector(vector3);

			assert_eq!(
				point.dot_product(), 
				None
			);
		}

		#[test]
		fn one_cross_product_returns_none() {
			let mut vector1 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(5.0, 53.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);

			assert_eq!(
				point.vector_product(), 
				None
			);
		}

		#[test]
		fn two_cross_product() {
			let mut vector1 = PositionVector::new();
			let mut vector2 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(5.1, 53.0, 0.0);
			vector2.set_magnitude_and_angles(4.1, 130.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);

			assert_eq!(
				*point.vector_product().unwrap(), 
				PositionVector{
					magnitude: 20.0,
					theta: 0.0, 
					phi: 90.0, 
					unit_vector: UnitVector{i: 0.0, j: 0.0, k: 20.0},
					sigfigs: 2,
					val_calc: ValueCalculated::MagAngle,
				});
		}

		#[test]
		fn three_cross_product_returns_none() {
			let mut vector1 = PositionVector::new();
			let mut vector2 = PositionVector::new();
			let mut vector3 = PositionVector::new();
			
			vector1.set_magnitude_and_angles(5.0, 53.0, 0.0);
			vector2.set_magnitude_and_angles(4.0, 130.0, 0.0);
			vector3.set_magnitude_and_angles(4.0, 9.0, 0.0);

			let mut point = PointOfApplication::new();

			point.append_vector(vector1);
			point.append_vector(vector2);
			point.append_vector(vector3);

			assert_eq!(
				point.vector_product(), 
				None
			);
		}
	}
}