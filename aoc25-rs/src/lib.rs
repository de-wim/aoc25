use std::{env, io};
use std::fs::File;

fn input_filename() -> Option<String> {
    let mut args = env::args().skip(1);
    args.next()
}

pub fn input() -> Result<File, io::Error> {
    let filename = input_filename().ok_or(io::Error::new(io::ErrorKind::NotFound, "Input file not found"))?;
    let file = File::open(filename)?;

    Ok(file)
}