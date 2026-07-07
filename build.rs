use std::{ error::Error, ops::Range };
use file_ref::FileRef;



fn main() -> Result<(), Box<dyn Error>> {
	generate_list_into()?;
	Ok(())
}



/// Automatically generate the code to implement ListInto and ListIntoString for a given amount of set sizes.
fn generate_list_into() -> Result<(), Box<dyn Error>> {
	const FILE:FileRef = FileRef::new_const("./src/list_into_gen.rs");
	const MIN_FILE_SIZE:u64 = 128;
	const MAX_SET_LEN:usize = 64;

	if !FILE.exists() || FILE.bytes_size() < MIN_FILE_SIZE {
		let mut contents:String = "use crate::{ ListInto, ListIntoString };\n".to_string();
		for set_length in 1..MAX_SET_LEN {
			contents += &format!("impl<Output{}> ListInto<Output> for ({}) {{\n", gen_map(",$n:Into<Output>", 0..set_length), gen_map("$n,", 0..set_length));
			contents += &format!("	fn into_list(self) -> Vec<Output> {{\n");
			contents += &format!("		vec![{}]\n", gen_map("self.$i.into(),", 0..set_length));
			contents += &format!("	}}\n");
			contents += &format!("}}\n");
		}
		for set_length in 1..MAX_SET_LEN {
			contents += &format!("impl<{}> ListIntoString for ({})  {{\n", gen_map("$n:ToString,", 0..set_length), gen_map("$n,", 0..set_length));
			contents += &format!("	fn into_list(self) -> Vec<String> {{\n");
			contents += &format!("		vec![{}]\n", gen_map("self.$i.to_string(),", 0..set_length));
			contents += &format!("	}}\n");
			contents += &format!("}}\n");
		}
		FILE.write(contents)?;
	}
	Ok(())
}



/// Fill and repeat a template for each generic in the given range.
/// Replaces $i and $n in the template by the generic index and name.
fn gen_map(template:&str, gen_indexes:Range<usize>) -> String {
	gen_indexes.map(|index| template.replace("$i", &index.to_string()).replace("$n", &index_to_generic_name(index))).collect::<Vec<String>>().join("")
}

/// Create a generic name by its index.
fn index_to_generic_name(index:usize) -> String {
	const CHARS_SET:Range<u8> = 'A' as u8..'Z' as u8 + 1;

	let mut remainder:usize = index;
	let mut name:Vec<char> = Vec::new();
	loop {
		name.push((CHARS_SET.start + (remainder % CHARS_SET.len()) as u8) as char);
		if remainder >= CHARS_SET.len() {
			remainder = remainder / CHARS_SET.len() - 1;
		} else {
			break;
		}
	}
	name.into_iter().rev().collect()
}