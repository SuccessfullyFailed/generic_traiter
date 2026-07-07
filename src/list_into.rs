pub trait ListInto<Output> {
	fn into_list(self) -> Vec<Output>;
}
impl<Input:Into<Output>, Output> ListInto<Output> for Vec<Input> {
	fn into_list(self) -> Vec<Output> {
		self.into_iter().map(|value| value.into()).collect()
	}
}
impl<Input:Into<Output>, Output, const LIST_SIZE:usize> ListInto<Output> for [Input; LIST_SIZE] {
	fn into_list(self) -> Vec<Output> {
		self.into_iter().map(|value| value.into()).collect()
	}
}
impl<Input:Into<Output>, Output> ListInto<Output> for Option<Input> {
	fn into_list(self) -> Vec<Output> {
		self.into_iter().map(|value| value.into()).collect()
	}
}
impl<Output> ListInto<Output> for () {
	fn into_list(self) -> Vec<Output> {
		Vec::new()
	}
}



pub trait ListIntoString {
	fn into_list(self) -> Vec<String>;
}
impl<Input:ToString> ListIntoString for Vec<Input> {
	fn into_list(self) -> Vec<String> {
		self.into_iter().map(|value| value.to_string()).collect()
	}
}
impl<Input:ToString, const LIST_SIZE:usize> ListIntoString for [Input; LIST_SIZE] {
	fn into_list(self) -> Vec<String> {
		self.into_iter().map(|value| value.to_string()).collect()
	}
}
impl<Input:ToString> ListIntoString for Option<Input> {
	fn into_list(self) -> Vec<String> {
		self.into_iter().map(|value| value.to_string()).collect()
	}
}
impl ListIntoString for () {
	fn into_list(self) -> Vec<String> {
		Vec::new()
	}
}




#[cfg(test)]
mod test {
	use crate::{ ListInto, ListIntoString };



	#[test]
	fn test_generic_into() {
		fn sub_fn<ListSource:ListInto<u64>>(source:ListSource) -> Vec<u64> {
			source.into_list()
		}

		struct CustomInt(u32);
		impl Into<u64> for CustomInt {
			fn into(self) -> u64 {
				self.0 as u64
			}
		}

		assert_eq!(sub_fn(vec![10_u64, 100_u64]), vec![10, 100]);
		assert_eq!(sub_fn([10_u64, 100_u64]), vec![10, 100]);
		assert_eq!(sub_fn((10_u64, 100_u64)), vec![10, 100]);
		assert_eq!(sub_fn((CustomInt(10), CustomInt(100))), vec![10, 100]);
	}

	#[test]
	fn test_into_str() {
		fn sub_fn<ListSource:ListIntoString>(source:ListSource) -> Vec<String> {
			source.into_list()
		}

		assert_eq!(sub_fn(("test_a", "100")), vec!["test_a".to_string(), "100".to_string()]);
	}
}