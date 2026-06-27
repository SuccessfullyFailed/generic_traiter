use std::{ error::Error, ops::Range };
use file_ref::FileRef;



fn main() -> Result<(), Box<dyn Error>> {
	generate_list_into()?;
	Ok(())
}


fn generate_list_into() -> Result<(), Box<dyn Error>> {
	const FILE:FileRef = FileRef::new_const("./src/list_into_gen.rs");
	const MIN_SIZE:u64 = 128;
	const MAX_SET_LEN:usize = 256;

	if !FILE.exists() || FILE.bytes_size() < MIN_SIZE {
		let mut contents:String = "use crate::ListInto;\n".to_string();
		for set_length in 1..MAX_SET_LEN {
			contents += "impl<Output";
			for index in 0..set_length {
				contents += &",";
				contents += &index_to_generic_name(index);
				contents += ":Into<Output>";
			}
			contents += "> ListInto<Output> for (";
			for index in 0..set_length {
				contents += &index_to_generic_name(index);
				contents += &",";
			}
			contents += ") {\n\tfn into_list(self) -> Vec<Output> {\n\t\tvec![";
			for index in 0..set_length {
				if index != 0 {
					contents += &",";
				}
				contents += &format!("self.{index}.into()");
			}
			contents += "]\n\t}\n}\n";
		}
		FILE.write(contents)?;
	}
	Ok(())
}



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