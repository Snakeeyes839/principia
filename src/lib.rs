/// SigFigs takes a value and returns the number of significant figures that number contains
///
/// Currently SigFig only accepts floats and will only consider non-zero values after the decimal point significant
/// 
///
pub mod sigfig {
	use std::str::FromStr;

	struct ValueComponents {
		value_str: String,
		decimal_offset: usize,
		left_of_decimal_str: String,
		right_of_decimal_str: String,
	}

	impl ValueComponents {
		fn new() -> ValueComponents {	
			ValueComponents {
				value_str: String::new(),
				decimal_offset: 0,
				left_of_decimal_str: String::new(),
				right_of_decimal_str: String::new(),
			}
		}
	}

	fn breakdown_value_to_components(value: f64) -> ValueComponents {
		let mut components = ValueComponents::new();

		// Turn the value to a string and find the decimal
		components.value_str = value.abs().to_string();
		components.decimal_offset = components.value_str.find(".").unwrap_or_else(|| components.value_str.len());
		
		// Breakdown String into before and after decimal
		components.left_of_decimal_str = components.value_str[..components.decimal_offset].to_string();

		if components.decimal_offset < components.value_str.len(){
			components.right_of_decimal_str = components.value_str[components.decimal_offset+1..].to_string();
		}

		// If the left of the decimal place has 1 digit, check if it is 0.
		// If its 0 set the before decimal string to an empty string, and
		// the offset to 0, else do nothing
		if components.decimal_offset <= 1  {
  			if let Some(_) = components.left_of_decimal_str.find("0") {
				  components.left_of_decimal_str = String::new();
				  components.decimal_offset = 0;
			}
		}

		components
	}

	fn sigfigs_left_of_decimal(string: String) -> usize {
		let new_string = reduce_left_of_decimal(string);
		new_string.len()
	}

	fn sigfigs_right_of_decimal(string: String) -> usize {
		let new_string = reduce_right_of_decimal(string);
		new_string.len()
	}

	fn reduce_left_of_decimal(mut string: String) -> String {
		loop {
			if string.ends_with("0") {
				string = string[..string.len()-1].to_string();
			} else {
				return string;
			}
		}
	}

	fn reduce_right_of_decimal(mut string: String) -> String {
		loop {
			if string.starts_with("0") {
				string = string[1..].to_string();
			} else {
				return string;
			}
		}
	}

	/// Get the number of significant figures of the value
	pub fn get_sigfigs(value: f64) -> u32 {
		let components = breakdown_value_to_components(value);
		let left_sigfigs: usize;
		let right_sigfigs: usize;

		let total_sigfigs: usize;

		// breakdown_value_to_components() should have a string of size 0 if
		// there are no significant digits to the left or right of the decimal, any if there
		// are nonzero values to the left or right we will set sigfigs to the len() and reduce
		// the value as necessary below
		left_sigfigs  = components.left_of_decimal_str.len();
		right_sigfigs = components.right_of_decimal_str.len();			
		
		if left_sigfigs > 0 && right_sigfigs > 0 {
			// A  left and right value means all numbers between are significant
			total_sigfigs = left_sigfigs + right_sigfigs;

		} else if left_sigfigs > 0 && right_sigfigs == 0 {
			//  left values only means we reduce the right most zeroes and count the digits remaining
			let left_str  = components.left_of_decimal_str;
			total_sigfigs = sigfigs_left_of_decimal(left_str);

		} else if left_sigfigs == 0 && right_sigfigs > 0 {
			//  right values only means we reduce the left most zeroes and count the digits remaining
			let right_str = components.right_of_decimal_str;
			total_sigfigs = sigfigs_right_of_decimal(right_str);

		} else {
			total_sigfigs = 0;
		}

		total_sigfigs as u32
	}

	/// Reduce a value down to the number of significant figures specified
	pub fn reduce(value: &f64, sigfigs: &u32) -> f64 {	
		let components = breakdown_value_to_components(*value);

		let is_neg = value.is_sign_negative();

		let reduced_value: f64;
		let offset = components.decimal_offset as u32;

		if *value == 0.0 {
			return 0.0;
		}
		
		if offset == *sigfigs {
			// With the number of sigfigs specified we only need to round the value
			reduced_value = value.round();
		} else if offset > *sigfigs {
			// The integer value of the given value is larger than the sigfigs,
			// reduce it, round it, and increase back to the proper size 
			let pow = (offset - *sigfigs) as i32;
			reduced_value = (value / (10.0_f64).powi(pow)).round() * (10.0_f64).powi(pow);
		} else {
			// The decimal place needs to be considered, but it gets tricky with left most zeros
			// If the value is larger than sigfigs we need to adjust the value, round, and set
			// it back to the proper size. otherwise we can just round the value
			// TODO: Clean this code to be clearer, better written, and easier to read
			if components.left_of_decimal_str.len() == 0 {
				let pow: i32;
				let rrv: f64; // rounded, reduced value

				let reduced_right_value_str = &reduce_right_of_decimal(components.right_of_decimal_str.to_string());

				if reduced_right_value_str.len() > *sigfigs as usize {
					pow = reduced_right_value_str.len() as i32 - *sigfigs as i32;
					rrv = (f64::from_str(reduced_right_value_str).unwrap() / (10.0_f64).powi(pow)).round() * (10.0_f64).powi(pow);

				} else {
					rrv = f64::from_str(reduced_right_value_str).unwrap().round();
				}
				
				// This sets the reduced value to have the proper value in the decimal place
				reduced_value = rrv / (10.0_f64).powi(components.right_of_decimal_str.len() as i32);
			} else {
				let pow = (*sigfigs - offset) as i32;
				reduced_value = (value * (10.0_f64).powi(pow)).round() / (10.0_f64).powi(pow);
			}
		}
		if is_neg && reduced_value.is_sign_positive() {
			return reduced_value * -1.0;
		}

		reduced_value
	}

	#[cfg(test)]
	mod tests {
		use super::*;

		#[test]
		fn sigfig_0_0() {
			assert_eq!(get_sigfigs(0.0), 0);
		}

		#[test]
		fn sigfig_1() {
			assert_eq!(get_sigfigs(1.), 1);
		}

		#[test]
		fn sigfig_1000_00() {
			assert_eq!(get_sigfigs(1000.00), 1);
		}

		#[test]
		fn sigfig_1001() {
			assert_eq!(get_sigfigs(1001.), 4);
		}

		#[test]
		fn sigfig_100100() {
			assert_eq!(get_sigfigs(100100.), 4);
		}

		#[test]
		fn sigfig_100100_1() {
			assert_eq!(get_sigfigs(100100.1), 7);
		}

		#[test]
		fn sigfig_neg_666() {
			assert_eq!(get_sigfigs(-666.), 3);
		}

		#[test]
		fn sigfig_dec_899() {
			assert_eq!(get_sigfigs(0.899), 3);
		}

		#[test]
		fn sigfig_dec_000899() {
			assert_eq!(get_sigfigs(0.000899), 3);
		}

		#[test]
		fn sigfig_neg_dec_000899() {
			assert_eq!(get_sigfigs(-0.000899), 3);
		}

		#[test]
		fn reduce_sigfig_0_0() {
			assert_eq!(reduce(&0.0, &3), 0.0);
		}		

		#[test]
		fn reduce_sigfig_1() {
			assert_eq!(reduce(&1., &2), 1.0);
		}

		#[test]
		fn reduce_sigfig_8010_00() {
			assert_eq!(reduce(&8010.00, &2), 8000.0);
		}

		#[test]
		fn reduce_sigfig_7031() {
			assert_eq!(reduce(&7031., &4), 7031.);
		}

		#[test]
		fn reduce_sigfig_180100() {
			assert_eq!(reduce(&180100., &1), 200000.0);
		}

		#[test]
		fn reduce_sigfig_123600_1() {
			assert_eq!(reduce(&123600.1, &3), 124000.0);
		}

		#[test]
		fn reduce_sigfig_neg_666() {
			assert_eq!(reduce(&-666., &2), -670.0);
		}
		
		#[test]
		fn reduce_sigfig_dec_000899() {
			assert_eq!(reduce(&0.000899, &3), 0.000899);
		}

		#[test]
		fn reduce_sigfig_neg_dec_899() {
			assert_eq!(reduce(&-0.899, &1), -0.9);
		}

		#[test]
		fn reduce_sigfig_neg_36_000899() {
			assert_eq!(reduce(&-36.0899, &4), -36.09);
		}

		#[test]
		fn reduce_sigfig_neg_500_009() {
			assert_eq!(reduce(&-500.009, &1), -500.0);
		}
	}
}

/// The Physical Vectors Module deals with Position Vectors and the Arithmetic that goes with them
pub mod vector {
	use super::sigfig;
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
				ValueCalculated::MagAngle => { mag = sigfig::reduce(&self.magnitude, &self.sigfigs);
											   theta = sigfig::reduce(&self.theta, &self.sigfigs); 
											   phi = sigfig::reduce(&self.phi, &self.sigfigs); 
											   unit_vector = self.unit_vector;
											 },
				ValueCalculated::UnitVec =>  { mag = self.magnitude;
											   theta = self.theta; 
											   phi = self.phi; 
											   unit_vector = UnitVector {
																i: sigfig::reduce(&self.unit_vector.i, &self.sigfigs),
																j: sigfig::reduce(&self.unit_vector.j, &self.sigfigs),
																k: sigfig::reduce(&self.unit_vector.k, &self.sigfigs),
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

			sigfig::reduce(&scalar, &sigfigs)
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

			let i = sigfig::reduce(&i, &sigfigs);
			let j = sigfig::reduce(&j, &sigfigs);
			let k = sigfig::reduce(&k, &sigfigs);
			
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
			let num_of_sigfigs = sigfig::get_sigfigs(value);

			if num_of_sigfigs == 0 {
				return;
			}

			if self.sigfigs == 0 ||  self.sigfigs > num_of_sigfigs {
				self.sigfigs = num_of_sigfigs;
			}
		}

		pub fn get_magnitude(self) -> f64 {
			sigfig::reduce(&self.magnitude, &self.sigfigs)
		}

		pub fn get_unit_vector(self) -> (f64, f64, f64) {
			let x = sigfig::reduce(&self.unit_vector.i, &self.sigfigs);
			let y = sigfig::reduce(&self.unit_vector.j, &self.sigfigs);
			let z = sigfig::reduce(&self.unit_vector.k, &self.sigfigs);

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